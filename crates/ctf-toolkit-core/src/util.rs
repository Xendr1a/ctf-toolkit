//! Python 语义兼容的小工具：字符串/数字/路径/URL 解析。
//!
//! 运行器与 HTTP 接口要求与旧 Python 实现逐字节/逐字段等价，这里集中放那些
//! 标准库行为与 Rust 默认实现不同的细节。
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

/// Python `str.isspace()` 的字符集（比 Unicode White_Space 多 0x1c..0x1f）。
pub fn is_py_space(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

pub fn py_strip(s: &str) -> &str {
    s.trim_matches(is_py_space)
}

pub fn py_strip_newlines(s: &str) -> &str {
    s.trim_matches('\n')
}

/// Python `str.splitlines()`：识别 \n \r \r\n \v \f \x1c \x1d \x1e \x85 \u2028 \u2029。
pub fn py_splitlines(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        let is_break = matches!(
            c,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if is_break {
            if c == '\r' && it.peek() == Some(&'\n') {
                it.next();
            }
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Python 真值判断（None/False/0/0.0/""/[]/{} 为假）。
pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i != 0
            } else if let Some(u) = n.as_u64() {
                u != 0
            } else {
                n.as_f64().map(|f| f != 0.0).unwrap_or(false)
            }
        }
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Python `str(v)`（v 为真值；falsy 请先用 `py_str_or_empty`）。
pub fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Null => "None".to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                let f = n.as_f64().unwrap_or(0.0);
                if f.fract() == 0.0 && f.abs() < 1e16 {
                    format!("{:.1}", f)
                } else {
                    f.to_string()
                }
            }
        }
        Value::Array(_) | Value::Object(_) => {
            // 仅作兜底（前端不会传嵌套结构）
            serde_json::to_string_pretty(v).unwrap_or_default()
        }
    }
}

/// Python `str(v or "")`：falsy 值映射为空串。
pub fn py_str_or_empty(v: &Value) -> String {
    if py_truthy(v) {
        py_str(v)
    } else {
        String::new()
    }
}

/// Python `int(s)`（十进制，允许首尾空白、可选正负号、数字间下划线）。
/// 溢出时饱和到 i64 边界，非法返回 None。
pub fn parse_py_int(s: &str) -> Option<i64> {
    let t = py_strip(s);
    if t.is_empty() {
        return None;
    }
    let chars: Vec<char> = t.chars().collect();
    let mut idx = 0;
    let mut neg = false;
    if chars[0] == '+' || chars[0] == '-' {
        neg = chars[0] == '-';
        idx = 1;
    }
    if idx >= chars.len() {
        return None;
    }
    let mut digits = String::new();
    let mut prev_digit = false;
    while idx < chars.len() {
        let c = chars[idx];
        if let Some(d) = c.to_digit(10) {
            digits.push(char::from_digit(d, 10).unwrap());
            prev_digit = true;
        } else if c == '_' && prev_digit && idx + 1 < chars.len() && chars[idx + 1].is_ascii_digit()
        {
            prev_digit = false;
        } else {
            return None;
        }
        idx += 1;
    }
    if digits.is_empty() {
        return None;
    }
    let mut acc: i128 = 0;
    for ch in digits.chars() {
        let d = ch.to_digit(10).unwrap() as i128;
        acc = acc.saturating_mul(10).saturating_add(d);
        if acc > (i64::MAX as i128) + 1 {
            acc = (i64::MAX as i128) + 1;
            break;
        }
    }
    if neg {
        if acc > (i64::MAX as i128) + 1 {
            Some(i64::MIN)
        } else {
            Some((-acc) as i64)
        }
    } else {
        Some(acc.min(i64::MAX as i128) as i64)
    }
}

/// Python `round(x, 1)`（十进制四舍六入五成双，返回浮点）。
pub fn round1(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{:.1}", x).parse::<f64>().unwrap_or(x)
}

pub fn now_epoch() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// 取环境变量字符串；非 UTF-8 用 lossy。
pub fn env_string(env: &HashMap<String, String>, key: &str) -> Option<String> {
    env.get(key).cloned()
}

/// Python `os.path.expanduser(path)`（只处理 ~ 与 ~/，~user 查 passwd）。
pub fn expanduser(path: &str, home: &str) -> String {
    if !path.starts_with('~') {
        return path.to_string();
    }
    if path == "~" {
        return home.to_string();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        if home.ends_with('/') {
            return format!("{}{}", home, rest);
        }
        return format!("{}/{}", home, rest);
    }
    // ~user
    let slash = path.find('/').unwrap_or(path.len());
    let user = &path[1..slash];
    let rest = &path[slash..];
    if user.is_empty() {
        return path.to_string();
    }
    if let Ok(cuser) = CString::new(user) {
        unsafe {
            let pw = libc::getpwnam(cuser.as_ptr());
            if !pw.is_null() {
                let dir = CStr::from_ptr((*pw).pw_dir).to_string_lossy().into_owned();
                return format!("{}{}", dir, rest);
            }
        }
    }
    path.to_string()
}

/// 词法绝对路径规范化（Python `os.path.abspath` / `posixpath.normpath`），不解析符号链接。
pub fn abspath_lexical(path: &Path, cwd: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    normalize_lexical(&joined)
}

pub fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out: Vec<std::ffi::OsString> = Vec::new();
    let mut is_abs = false;
    let mut prefix: Option<std::ffi::OsString> = None;
    for comp in path.components() {
        match comp {
            Component::RootDir => {
                is_abs = true;
                out.clear();
            }
            Component::Prefix(p) => {
                prefix = Some(p.as_os_str().to_os_string());
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if let Some(last) = out.last() {
                    if last != ".." {
                        out.pop();
                        continue;
                    }
                }
                if !is_abs {
                    out.push(std::ffi::OsString::from(".."));
                }
            }
            Component::Normal(s) => out.push(s.to_os_string()),
        }
    }
    let mut p = PathBuf::new();
    if let Some(pre) = prefix {
        p.push(pre);
    }
    if is_abs {
        p.push("/");
    }
    for c in out {
        p.push(c);
    }
    if p.as_os_str().is_empty() {
        if is_abs {
            return PathBuf::from("/");
        }
        return PathBuf::from(".");
    }
    p
}

/// 类似 Python `Path.resolve(strict=False)`：逐段解析已存在的符号链接，不存在的尾部词法规范化。
/// 符号链接环返回 ELOOP。
pub fn resolve_path(path: &Path) -> io::Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    // 把原始路径拆成组件队列（先规范化 '.' / 重复斜杠，遇到 '..' 按当前已解析位置回退）。
    let mut queue: Vec<std::ffi::OsString> = Vec::new();
    for comp in abs.components() {
        match comp {
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => queue.push(std::ffi::OsString::from("..")),
            Component::Normal(s) => queue.push(s.to_os_string()),
            Component::Prefix(_) => {}
        }
    }
    queue.reverse(); // 从队尾 pop 取下一个
    let mut current = PathBuf::from("/");
    let mut links = 0usize;
    while let Some(part) = queue.pop() {
        if part == "." {
            continue;
        }
        if part == ".." {
            current.pop();
            if current.as_os_str().is_empty() {
                current.push("/");
            }
            continue;
        }
        let candidate = if current == Path::new("/") {
            PathBuf::from("/").join(&part)
        } else {
            current.join(&part)
        };
        match fs::symlink_metadata(&candidate) {
            Ok(meta) if meta.file_type().is_symlink() => {
                links += 1;
                if links > 40 {
                    return Err(io::Error::from_raw_os_error(libc::ELOOP));
                }
                let target = fs::read_link(&candidate)?;
                let mut tcomps: Vec<std::ffi::OsString> = Vec::new();
                if target.is_absolute() {
                    current = PathBuf::from("/");
                }
                for c in target.components() {
                    match c {
                        Component::RootDir => {}
                        Component::CurDir => {}
                        Component::ParentDir => tcomps.push(std::ffi::OsString::from("..")),
                        Component::Normal(s) => tcomps.push(s.to_os_string()),
                        Component::Prefix(_) => {}
                    }
                }
                // 目标组件先处理，再接原队列剩余
                for c in tcomps.into_iter().rev() {
                    queue.push(c);
                }
            }
            Ok(_) => current = candidate,
            Err(e) if e.kind() == io::ErrorKind::NotFound => current = candidate,
            Err(_) => current = candidate,
        }
    }
    if current.as_os_str().is_empty() {
        current.push("/");
    }
    Ok(current)
}

/// Python OSError 的 `[Errno N] message: 'path'` 格式（尽量贴近 str(e)）。
pub fn py_os_error(e: &io::Error, path: Option<&Path>) -> String {
    let errno = e.raw_os_error().unwrap_or(0);
    let msg = unsafe {
        let ptr = libc::strerror(errno);
        if ptr.is_null() {
            e.to_string()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    };
    let msg = if msg.is_empty() { e.to_string() } else { msg };
    match path {
        Some(p) => format!("[Errno {}] {}: '{}'", errno, msg, p.display()),
        None => format!("[Errno {}] {}", errno, msg),
    }
}

/// Python `shutil.which`（POSIX 语义，基于给定环境）。
pub fn which(name: &str, env: &HashMap<String, String>) -> Option<String> {
    let is_exec = |p: &Path| -> bool {
        match fs::metadata(p) {
            Ok(m) => m.is_file() && (m.permissions().mode() & 0o111 != 0),
            Err(_) => false,
        }
    };
    if name.contains('/') {
        let p = Path::new(name);
        if is_exec(p) {
            return Some(name.to_string());
        }
        return None;
    }
    let path_var = env
        .get("PATH")
        .cloned()
        .unwrap_or_else(|| "/bin:/usr/bin".to_string());
    for dir in path_var.split(':') {
        let candidate = if dir.is_empty() {
            PathBuf::from(name)
        } else if dir.ends_with('/') {
            PathBuf::from(format!("{}{}", dir, name))
        } else {
            PathBuf::from(format!("{}/{}", dir, name))
        };
        if is_exec(&candidate) {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

/// Python `urlparse(url).netloc`（urlsplit 同规则）。
pub fn url_netloc(url: &str) -> String {
    let url = url.trim_matches(|c: char| (c as u32) <= 0x20);
    // 去掉制表/换行（WHATWG 兼容处理，Python urllib 也会移除）
    let cleaned: String = url
        .chars()
        .filter(|c| *c != '\t' && *c != '\r' && *c != '\n')
        .collect();
    let mut rest = cleaned.as_str();
    // scheme 检测：字母开头，后接字母数字 + - .
    if let Some(colon) = rest.find(':') {
        let scheme = &rest[..colon];
        if !scheme.is_empty()
            && scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        {
            rest = &rest[colon + 1..];
        }
    }
    if let Some(after) = rest.strip_prefix("//") {
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        after[..end].to_string()
    } else {
        String::new()
    }
}

#[derive(Debug)]
pub struct InvalidUrl;

/// Python `urlsplit(url).hostname`（分隔规则见 _splitnetloc / _hostinfo）。
/// 畸形 IPv6 括号时返回 Err（Python 抛 ValueError）。
pub fn url_hostname(url: &str) -> Result<Option<String>, InvalidUrl> {
    let url_clean: String = url
        .trim_matches(|c: char| (c as u32) <= 0x20)
        .chars()
        .filter(|c| *c != '\t' && *c != '\r' && *c != '\n')
        .collect();
    let mut rest = url_clean.as_str();
    if let Some(colon) = rest.find(':') {
        let scheme = &rest[..colon];
        if !scheme.is_empty()
            && scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        {
            // 冒号后必须是 // 或非数字端口？urlsplit 只要 scheme 合法就会切
            rest = &rest[colon + 1..];
        }
    }
    let netloc = if let Some(after) = rest.strip_prefix("//") {
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        &after[..end]
    } else {
        ""
    };
    if netloc.is_empty() {
        return Ok(None);
    }
    // 括号配对检查（Python urlsplit 对畸形 IPv6 抛 ValueError）
    let hostinfo = match netloc.rfind('@') {
        Some(i) => &netloc[i + 1..],
        None => netloc,
    };
    let host = if hostinfo.starts_with('[') {
        match hostinfo.find(']') {
            Some(end) => {
                let trailing = &hostinfo[end + 1..];
                if !trailing.is_empty() && !trailing.starts_with(':') {
                    return Err(InvalidUrl);
                }
                &hostinfo[1..end]
            }
            None => return Err(InvalidUrl),
        }
    } else {
        match hostinfo.find(':') {
            Some(i) => &hostinfo[..i],
            None => hostinfo,
        }
    };
    if host.is_empty() {
        return Ok(None);
    }
    // scoped IPv6：% 之后保持大小写
    let (h, zone) = match host.find('%') {
        Some(i) => (&host[..i], &host[i..]),
        None => (host, ""),
    };
    Ok(Some(format!("{}{}", h.to_lowercase(), zone)))
}

/// 12 位小写 hex run id（读 /dev/urandom；失败退化为时间/pid 混合）。
pub fn random_hex12() -> String {
    let mut bytes = [0u8; 6];
    let ok = fs::File::open("/dev/urandom")
        .and_then(|mut f| {
            use std::io::Read;
            f.read_exact(&mut bytes)
        })
        .is_ok();
    if !ok {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seed = (nanos as u64) ^ ((std::process::id() as u64) << 17);
        bytes = seed.to_le_bytes()[..6].try_into().unwrap();
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// 12 位小写 hex 白名单。
pub fn is_run_id(s: &str) -> bool {
    s.len() == 12
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// 本地时间 `%Y%m%d_%H%M%S`。
pub fn local_timestamp() -> String {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return "00000000_000000".to_string();
        }
        format!(
            "{:04}{:02}{:02}_{:02}{:02}{:02}",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        )
    }
}

/// Unix 秒 + 纳秒（Python st_mtime_ns 等价）。
pub fn mtime_ns(meta: &fs::Metadata) -> i128 {
    (meta.mtime() as i128) * 1_000_000_000 + (meta.mtime_nsec() as i128)
}

/// 文件权限 bits。
pub fn file_mode(meta: &fs::Metadata) -> u32 {
    meta.permissions().mode()
}

/// Python `json.dumps(s, ensure_ascii=False)` 对简单字符串的等价（serde_json 即可）。
pub fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}
