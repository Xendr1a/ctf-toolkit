//! 题目脚手架：模板渲染 + docker compose 冒烟 CLI（与 challenge.py 逐字节对齐）。
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::Value;

use crate::paths::find_root;
use crate::util::{
    abspath_lexical, expanduser, parse_py_int, py_os_error, py_strip, random_hex12, which,
};

pub struct CliError(pub String);

const TOP_USAGE: &str = "用法:\n  toolkit new-challenge <name> --cat pwn|web|crypto|misc|reverse [--dest DIR]\n  toolkit test-challenge <dir> [--timeout 300]\n";

const NEW_USAGE: &str = "usage: toolkit new-challenge [-h] --cat {pwn,web,crypto,misc,reverse}\n                             [--dest DEST]\n                             name\n";
const NEW_HELP: &str = "usage: toolkit new-challenge [-h] --cat {pwn,web,crypto,misc,reverse}\n                             [--dest DEST]\n                             name\n\n生成可本地起、可上传 GZCTF 的题目工程\n\npositional arguments:\n  name                  题目名（目录名/镜像名，字母数字_-）\n\noptions:\n  -h, --help            show this help message and exit\n  --cat {pwn,web,crypto,misc,reverse}\n                        题目分类\n  --dest DEST           生成目录（默认 ./<name>）\n";

const TEST_USAGE: &str = "usage: toolkit test-challenge [-h] [--timeout TIMEOUT] dir\n";
const TEST_HELP: &str = "usage: toolkit test-challenge [-h] [--timeout TIMEOUT] dir\n\ncompose up → 探活端口 → 无条件 teardown\n\npositional arguments:\n  dir                题目工程目录（含 docker-compose.yml / challenge.json）\n\noptions:\n  -h, --help         show this help message and exit\n  --timeout TIMEOUT  构建+启动+探活总超时秒数（默认 300）\n";

const CATEGORY_ORDER: &[&str] = &["pwn", "web", "crypto", "misc", "reverse"];

struct CategoryInfo {
    title: &'static str,
    port: u32,
    access: &'static str,
    attachments: Vec<&'static str>,
    attach_human: &'static str,
}

fn category_info(cat: &str) -> Option<CategoryInfo> {
    match cat {
        "pwn" => Some(CategoryInfo {
            title: "Pwn",
            port: 31337,
            access: "nc 127.0.0.1 {port}",
            attachments: vec![],
            attach_human: "无（动态容器，直接连服务）",
        }),
        "web" => Some(CategoryInfo {
            title: "Web",
            port: 8080,
            access: "curl -i http://127.0.0.1:{port}/",
            attachments: vec![],
            attach_human: "无（动态容器，直接访问）",
        }),
        "crypto" => Some(CategoryInfo {
            title: "Crypto",
            port: 31337,
            access: "nc 127.0.0.1 {port}",
            attachments: vec![],
            attach_human: "无（动态容器，直接连服务）",
        }),
        "misc" => Some(CategoryInfo {
            title: "Misc",
            port: 31337,
            access: "nc 127.0.0.1 {port}",
            attachments: vec![],
            attach_human: "无（动态容器，直接连服务）",
        }),
        "reverse" => Some(CategoryInfo {
            title: "Reverse",
            port: 8080,
            access: "curl -O http://127.0.0.1:{port}/chall",
            attachments: vec!["dist/chall"],
            attach_human: "`dist/chall`（先在本机跑 `make`）",
        }),
        _ => None,
    }
}

fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

fn values_for(name: &str, cat: &str) -> HashMap<String, String> {
    let info = category_info(cat).expect("分类已校验");
    let desc = format!(
        "{}：{} 题目骨架（先替换 src/ 里的逻辑，再发布）。",
        name, info.title
    );
    let image = format!("ctf-{}:latest", name.to_lowercase().replace('_', "-"));
    let attachments_json = serde_json::to_string(&info.attachments).unwrap_or_else(|_| "[]".into());
    let attachment_name = info
        .attachments
        .first()
        .and_then(|p| Path::new(p).file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let access_hint = info.access.replace("{port}", &info.port.to_string());
    let mut m = HashMap::new();
    m.insert("NAME".to_string(), name.to_string());
    m.insert("NAME_JSON".to_string(), json_string(name));
    m.insert("CATEGORY".to_string(), cat.to_string());
    m.insert("CATEGORY_TITLE".to_string(), info.title.to_string());
    m.insert("CATEGORY_TITLE_JSON".to_string(), json_string(info.title));
    m.insert("PORT".to_string(), info.port.to_string());
    m.insert("IMAGE".to_string(), image.clone());
    m.insert("IMAGE_JSON".to_string(), json_string(&image));
    m.insert("CONTENT_JSON".to_string(), json_string(&desc));
    m.insert("ATTACHMENTS_JSON".to_string(), attachments_json);
    m.insert(
        "ATTACHMENTS_HUMAN".to_string(),
        info.attach_human.to_string(),
    );
    m.insert(
        "ATTACHMENT_NAME_JSON".to_string(),
        json_string(&attachment_name),
    );
    m.insert("ACCESS_HINT".to_string(), access_hint);
    m
}

fn render_template(
    text: &str,
    values: &HashMap<String, String>,
    where_path: &Path,
) -> Result<String, CliError> {
    let re = Regex::new(r"\{\{([A-Z0-9_]+)\}\}").unwrap();
    let mut out = String::with_capacity(text.len() + 64);
    let mut last = 0usize;
    for caps in re.captures_iter(text) {
        let whole = caps.get(0).unwrap();
        out.push_str(&text[last..whole.start()]);
        let key = caps.get(1).unwrap().as_str();
        match values.get(key) {
            Some(v) => out.push_str(v),
            None => {
                let mut msg = format!("{}: 未知模板占位符 ", where_path.display());
                msg.push_str("{{");
                msg.push_str(key);
                msg.push_str("}}");
                return Err(CliError(msg));
            }
        }
        last = whole.end();
    }
    out.push_str(&text[last..]);
    Ok(out)
}

fn collect_files(base: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for ent in entries {
        let p = ent.path();
        let meta = fs::metadata(&p)?;
        if meta.is_dir() {
            collect_files(base, &p, out)?;
        } else if meta.is_file() {
            if let Ok(rel) = p.strip_prefix(base) {
                out.push(rel.to_path_buf());
            }
        }
    }
    Ok(())
}

fn path_cmp(a: &Path, b: &Path) -> std::cmp::Ordering {
    let mut ai = a.components();
    let mut bi = b.components();
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) => {
                let xs = x.as_os_str().to_string_lossy();
                let ys = y.as_os_str().to_string_lossy();
                let c = xs.cmp(&ys);
                if c != std::cmp::Ordering::Equal {
                    return c;
                }
            }
        }
    }
}

enum TreeErr {
    Cli(CliError),
    Gen(String),
}

fn write_tree(
    base: &Path,
    dst: &Path,
    values: &HashMap<String, String>,
    created: &mut Vec<String>,
) -> Result<(), TreeErr> {
    if !base.is_dir() {
        return Err(TreeErr::Cli(CliError(format!(
            "模板缺失: {}",
            base.display()
        ))));
    }
    let mut files: Vec<PathBuf> = Vec::new();
    collect_files(base, base, &mut files)
        .map_err(|e| TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(base)))))?;
    files.sort_by(|a, b| path_cmp(a, b));
    for rel in files {
        let src = base.join(&rel);
        let out_path = dst.join(&rel);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(parent))))
            })?;
        }
        let bytes = fs::read(&src)
            .map_err(|e| TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(&src)))))?;
        match std::str::from_utf8(&bytes) {
            Ok(text) => {
                let rendered = render_template(text, values, &src).map_err(TreeErr::Cli)?;
                fs::write(&out_path, rendered.as_bytes()).map_err(|e| {
                    TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(&out_path))))
                })?;
            }
            Err(_) => {
                fs::write(&out_path, &bytes).map_err(|e| {
                    TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(&out_path))))
                })?;
            }
        }
        let meta = fs::metadata(&src)
            .map_err(|e| TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(&src)))))?;
        fs::set_permissions(&out_path, meta.permissions())
            .map_err(|e| TreeErr::Gen(format!("生成失败: {}", py_os_error(&e, Some(&out_path)))))?;
        created.push(rel.to_string_lossy().into_owned());
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 48 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
}

fn new_challenge_inner(
    name: &str,
    cat: &str,
    dest: Option<&str>,
    root: &Path,
    cwd: &Path,
    env: &HashMap<String, String>,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    if !valid_name(name) {
        return Err(CliError(
            "题目名只能用字母/数字/下划线/连字符，字母或数字开头（≤48 字符）".to_string(),
        ));
    }
    let info = category_info(cat).ok_or_else(|| {
        CliError(format!(
            "未知分类: {}（可选: {}）",
            cat,
            CATEGORY_ORDER.join(", ")
        ))
    })?;

    let home = env.get("HOME").cloned().unwrap_or_default();
    let target = match dest {
        Some(d) if !d.is_empty() => {
            let expanded = expanduser(d, &home);
            let p = PathBuf::from(expanded);
            if p.is_absolute() {
                abspath_lexical(&p, cwd)
            } else {
                abspath_lexical(&cwd.join(p), cwd)
            }
        }
        _ => abspath_lexical(&cwd.join(name), cwd),
    };
    if target.exists() {
        return Err(CliError(format!(
            "目标已存在，不覆盖: {}",
            target.display()
        )));
    }
    let parent = target
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("/"));
    fs::create_dir_all(&parent).map_err(|e| {
        CliError(format!(
            "无法创建目标目录 {}: {}",
            parent.display(),
            py_os_error(&e, Some(&parent))
        ))
    })?;
    // tempfile.mkdtemp(prefix=f".{target.name}.")
    let target_name = target
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut tmp: Option<PathBuf> = None;
    let mut last_err: Option<std::io::Error> = None;
    for _ in 0..1000 {
        let suffix = random_hex12()[..8].to_string();
        let candidate = parent.join(format!(".{}.{}", target_name, suffix));
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        match builder.create(&candidate) {
            Ok(()) => {
                tmp = Some(candidate);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                last_err = Some(e);
                continue;
            }
            Err(e) => {
                last_err = Some(e);
                break;
            }
        }
    }
    let tmp = match tmp {
        Some(t) => t,
        None => {
            let e = last_err.unwrap_or_else(|| std::io::Error::other("mkdtemp failed"));
            return Err(CliError(format!(
                "无法创建目标目录 {}: {}",
                parent.display(),
                py_os_error(&e, Some(&parent))
            )));
        }
    };

    let values = values_for(name, cat);
    let templates = root.join("templates").join("challenges");
    let mut files: Vec<String> = Vec::new();
    let mut res: Result<(), CliError> = Ok(());
    for sub in ["common", cat] {
        match write_tree(&templates.join(sub), &tmp, &values, &mut files) {
            Ok(()) => {}
            Err(TreeErr::Cli(e)) => {
                res = Err(e);
                break;
            }
            Err(TreeErr::Gen(msg)) => {
                res = Err(CliError(msg));
                break;
            }
        }
    }
    if res.is_ok() {
        let cj = tmp.join("challenge.json");
        match fs::read_to_string(&cj) {
            Ok(text) => {
                if let Err(e) = serde_json::from_str::<Value>(&text) {
                    res = Err(CliError(format!("生成失败: {}", e)));
                }
            }
            Err(e) => {
                res = Err(CliError(format!(
                    "生成失败: {}",
                    py_os_error(&e, Some(&cj))
                )));
            }
        }
    }
    if let Err(e) = res {
        let _ = fs::remove_dir_all(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, &target) {
        let _ = fs::remove_dir_all(&tmp);
        return Err(CliError(format!(
            "生成失败: {}",
            py_os_error(&e, Some(&target))
        )));
    }

    let _ = writeln!(out, "已生成 {} 题目 {}", info.title, name);
    let _ = writeln!(out, "  目录: {}", target.display());
    for rel in &files {
        let _ = writeln!(out, "  {}", rel);
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "下一步:");
    let _ = writeln!(out, "  cd {}", target.display());
    let _ = writeln!(
        out,
        "  cp flag.txt.example flag.txt   # 改成真 flag；flag.txt 已被 .gitignore 忽略"
    );
    let _ = writeln!(out, "  toolkit test-challenge .");
    Ok(())
}

enum ComposeOutcome {
    Rc(i32),
    Timeout,
    SpawnErr(std::io::Error),
}

fn exit_code(st: std::process::ExitStatus) -> i32 {
    match st.code() {
        Some(c) => c,
        None => -st.signal().unwrap_or(0),
    }
}

fn run_command(
    argv: &[String],
    cwd: &Path,
    env: &HashMap<String, String>,
    timeout: Duration,
    quiet: bool,
) -> ComposeOutcome {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).current_dir(cwd).env_clear().envs(env);
    if quiet {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return ComposeOutcome::SpawnErr(e),
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return ComposeOutcome::Rc(exit_code(st)),
            Ok(None) => {}
            Err(e) => return ComposeOutcome::SpawnErr(e),
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return ComposeOutcome::Timeout;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn compose_prefix(env: &HashMap<String, String>, cwd: &Path) -> Option<Vec<String>> {
    if let Some(docker) = which("docker", env) {
        let _ = docker;
        let argv = vec![
            "docker".to_string(),
            "compose".to_string(),
            "version".to_string(),
        ];
        if let ComposeOutcome::Rc(0) = run_command(&argv, cwd, env, Duration::from_secs(15), true) {
            return Some(vec!["docker".to_string(), "compose".to_string()]);
        }
    }
    if let Some(exe) = which("docker-compose", env) {
        let argv = vec![exe.clone(), "version".to_string()];
        if let ComposeOutcome::Rc(0) = run_command(&argv, cwd, env, Duration::from_secs(15), true) {
            return Some(vec![exe]);
        }
    }
    None
}

fn free_port() -> Result<u16, CliError> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|e| CliError(format!("无法分配空闲端口: {}", py_os_error(&e, None))))?;
    let port = listener
        .local_addr()
        .map_err(|e| CliError(format!("无法分配空闲端口: {}", py_os_error(&e, None))))?
        .port();
    Ok(port)
}

fn wait_port(port: u16, deadline: Instant) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    while Instant::now() < deadline {
        if TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

fn expose_port(project: &Path) -> Result<i64, CliError> {
    let path = project.join("challenge.json");
    let text = fs::read_to_string(&path).map_err(|e| {
        CliError(format!(
            "读不到 {}: {}",
            path.display(),
            py_os_error(&e, Some(&path))
        ))
    })?;
    let data: Value = serde_json::from_str(&text)
        .map_err(|e| CliError(format!("{} 不是合法 JSON: {}", path.display(), e)))?;
    let mut port_val = data.get("exposePort").cloned();
    if port_val.as_ref().map(|v| v.is_null()).unwrap_or(true) {
        if let Some(container) = data.get("container").and_then(Value::as_object) {
            port_val = container.get("exposePort").cloned();
        }
    }
    let valid_port: Option<i64> = match port_val {
        Some(Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if let Some(u) = n.as_u64() {
                if u <= i64::MAX as u64 {
                    Some(u as i64)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    };
    match valid_port {
        Some(p) if (1..=65535).contains(&p) => Ok(p),
        _ => Err(CliError(format!(
            "{} 缺少合法的 exposePort（容器内端口）",
            path.display()
        ))),
    }
}

fn local_flag(project: &Path, env: &HashMap<String, String>) -> (String, &'static str) {
    let f = project.join("flag.txt");
    if f.is_file() {
        if let Ok(bytes) = fs::read(&f) {
            let text = String::from_utf8_lossy(&bytes);
            let val = py_strip(&text);
            if !val.is_empty() {
                return (val.to_string(), "flag.txt");
            }
        }
    }
    if let Some(v) = env.get("FLAG") {
        let val = py_strip(v);
        if !val.is_empty() {
            return (val.to_string(), "环境变量 FLAG");
        }
    }
    ("flag{test_local_only}".to_string(), "自测占位")
}

fn project_name(project: &Path) -> String {
    let basename = project
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let raw = format!("ctf-test-{}-{}", basename, std::process::id()).to_lowercase();
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        let ok = ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-';
        if ok {
            out.push(ch);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let truncated: String = out.chars().take(60).collect();
    let slug = truncated.trim_matches(|c| c == '-' || c == '_');
    if slug.is_empty() {
        "ctf-test".to_string()
    } else {
        slug.to_string()
    }
}

fn test_challenge_inner(
    folder: &str,
    timeout: i64,
    cwd: &Path,
    env: &HashMap<String, String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, CliError> {
    let home = env.get("HOME").cloned().unwrap_or_default();
    let expanded = expanduser(folder, &home);
    let p0 = PathBuf::from(expanded);
    let project = if p0.is_absolute() {
        abspath_lexical(&p0, cwd)
    } else {
        abspath_lexical(&cwd.join(p0), cwd)
    };
    if !project.is_dir() {
        return Err(CliError(format!("目录不存在: {}", project.display())));
    }
    if !project.join("docker-compose.yml").is_file() {
        return Err(CliError(format!(
            "不是题目工程（缺 docker-compose.yml）: {}",
            project.display()
        )));
    }
    let port = expose_port(&project)?;
    let prefix = match compose_prefix(env, &project) {
        Some(p) => p,
        None => {
            let _ = writeln!(err, "错误: 未找到 Docker Compose。");
            let _ = writeln!(
                err,
                "  需要 `docker compose`（v2 插件）或 `docker-compose`（v1）其一。"
            );
            let _ = writeln!(
                err,
                "  Arch: sudo pacman -S docker-compose；其他发行版见 Docker 文档。"
            );
            return Ok(3);
        }
    };
    let host_port = free_port()?;
    let (flag, flag_src) = local_flag(&project, env);
    let mut env2 = env.clone();
    env2.insert("FLAG".to_string(), flag);
    env2.insert("HOST_PORT".to_string(), host_port.to_string());
    let pname = project_name(&project);
    let mut base: Vec<String> = prefix.clone();
    base.push("-p".to_string());
    base.push(pname);
    base.push("-f".to_string());
    base.push("docker-compose.yml".to_string());

    let wait_secs = timeout.max(1) as u64;
    let deadline = Instant::now() + Duration::from_secs(wait_secs);

    let _ = writeln!(out, "题目: {}", project.display());
    let _ = writeln!(out, "compose: {}", prefix.join(" "));
    let _ = writeln!(out, "容器内端口: {}  本机映射: {}", port, host_port);
    let _ = writeln!(out, "FLAG 来源: {}（内容不打印）", flag_src);
    let _ = writeln!(out, "→ docker compose up -d --build");
    let _ = out.flush();
    let _ = err.flush();

    let mut port_ok = false;
    let mut up_argv = base.clone();
    up_argv.extend(["up".to_string(), "-d".to_string(), "--build".to_string()]);
    let remaining = deadline.saturating_duration_since(Instant::now());
    let up_timeout = remaining.max(Duration::from_secs(1));
    let up_rc = match run_command(&up_argv, &project, &env2, up_timeout, false) {
        ComposeOutcome::Timeout => {
            let _ = writeln!(err, "错误: compose up 超过 {}s", timeout);
            1
        }
        ComposeOutcome::SpawnErr(e) => {
            let _ = writeln!(err, "错误: compose up 退出码 1");
            let _ = writeln!(
                err,
                "  （无法启动 compose: {}）",
                py_os_error(&e, Some(Path::new(&up_argv[0])))
            );
            1
        }
        ComposeOutcome::Rc(rc) => {
            if rc != 0 {
                let _ = writeln!(err, "错误: compose up 退出码 {}", rc);
            }
            rc
        }
    };
    if up_rc == 0 {
        let _ = writeln!(out, "→ 探活 127.0.0.1:{}（最多等 {}s）", host_port, timeout);
        let _ = out.flush();
        port_ok = wait_port(host_port, deadline);
        if port_ok {
            let _ = writeln!(out, "✓ 端口 {} 已连通（容器内 {}）", host_port, port);
        } else {
            let _ = writeln!(err, "错误: {}s 内端口 {} 未连通", timeout, host_port);
        }
    }

    // 无条件 teardown
    let _ = writeln!(out, "→ docker compose down -v --remove-orphans");
    let _ = out.flush();
    let mut down_argv = base.clone();
    down_argv.extend([
        "down".to_string(),
        "-v".to_string(),
        "--remove-orphans".to_string(),
    ]);
    let teardown_rc =
        match run_command(&down_argv, &project, &env2, Duration::from_secs(120), false) {
            ComposeOutcome::Timeout => {
                let _ = writeln!(err, "错误: compose down 超时，请手动清理");
                1
            }
            ComposeOutcome::SpawnErr(e) => {
                let _ = writeln!(
                    err,
                    "错误: compose down 失败: {}",
                    py_os_error(&e, Some(Path::new(&down_argv[0])))
                );
                1
            }
            ComposeOutcome::Rc(rc) => rc,
        };

    if teardown_rc != 0 {
        let _ = writeln!(err, "错误: teardown 退出码 {}，可能有残留容器", teardown_rc);
        return Ok(1);
    }
    if up_rc == 0 && port_ok {
        let _ = writeln!(out, "✓ 通过：起得来、端口通（未解题验证）");
        return Ok(0);
    }
    Ok(1)
}

struct NewArgs {
    name: String,
    cat: String,
    dest: Option<String>,
}

struct TestArgs {
    dir: String,
    timeout: i64,
}

fn option_like(tok: &str) -> bool {
    if tok == "-" {
        return false;
    }
    if !tok.starts_with('-') {
        return false;
    }
    // argparse 把负数样式的 token 当作值
    let rest = &tok[1..];
    !rest
        .chars()
        .next()
        .map(|c| c.is_ascii_digit() || c == '.')
        .unwrap_or(false)
}

fn parse_new_challenge(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<NewArgs, i32> {
    let mut name: Option<String> = None;
    let mut cat: Option<String> = None;
    let mut dest: Option<String> = None;
    let mut extras: Vec<String> = Vec::new();
    let mut i = 0usize;
    let mut only_positional = false;
    while i < args.len() {
        let tok = &args[i];
        if !only_positional && tok == "--" {
            only_positional = true;
            i += 1;
            continue;
        }
        if !only_positional && (tok == "-h" || tok == "--help") {
            let _ = write!(out, "{}", NEW_HELP);
            let _ = out.flush();
            return Err(0);
        }
        if !only_positional && (tok == "--cat" || tok.starts_with("--cat=")) {
            let val = if let Some(v) = tok.strip_prefix("--cat=") {
                v.to_string()
            } else {
                if i + 1 >= args.len() || option_like(&args[i + 1]) {
                    let _ = writeln!(
                        err,
                        "{}toolkit new-challenge: error: argument --cat: expected one argument",
                        NEW_USAGE
                    );
                    return Err(2);
                }
                i += 1;
                args[i].clone()
            };
            if !CATEGORY_ORDER.contains(&val.as_str()) {
                let choices = CATEGORY_ORDER
                    .iter()
                    .map(|c| format!("'{}'", c))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(
                    err,
                    "{}toolkit new-challenge: error: argument --cat: invalid choice: '{}' (choose from {})",
                    NEW_USAGE, val, choices
                );
                return Err(2);
            }
            cat = Some(val);
            i += 1;
            continue;
        }
        if !only_positional && (tok == "--dest" || tok.starts_with("--dest=")) {
            let val = if let Some(v) = tok.strip_prefix("--dest=") {
                v.to_string()
            } else {
                if i + 1 >= args.len() || option_like(&args[i + 1]) {
                    let _ = writeln!(
                        err,
                        "{}toolkit new-challenge: error: argument --dest: expected one argument",
                        NEW_USAGE
                    );
                    return Err(2);
                }
                i += 1;
                args[i].clone()
            };
            dest = Some(val);
            i += 1;
            continue;
        }
        if !only_positional && option_like(tok) {
            extras.push(tok.clone());
            i += 1;
            continue;
        }
        if name.is_none() {
            name = Some(tok.clone());
        } else {
            extras.push(tok.clone());
        }
        i += 1;
    }
    let mut missing: Vec<&str> = Vec::new();
    if name.is_none() {
        missing.push("name");
    }
    if cat.is_none() {
        missing.push("--cat");
    }
    if !missing.is_empty() {
        let _ = writeln!(
            err,
            "{}toolkit new-challenge: error: the following arguments are required: {}",
            NEW_USAGE,
            missing.join(", ")
        );
        return Err(2);
    }
    if !extras.is_empty() {
        let _ = writeln!(
            err,
            "{}toolkit new-challenge: error: unrecognized arguments: {}",
            NEW_USAGE,
            extras.join(" ")
        );
        return Err(2);
    }
    Ok(NewArgs {
        name: name.unwrap(),
        cat: cat.unwrap(),
        dest,
    })
}

fn parse_test_challenge(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<TestArgs, i32> {
    let mut dir: Option<String> = None;
    let mut timeout: i64 = 300;
    let mut extras: Vec<String> = Vec::new();
    let mut i = 0usize;
    let mut only_positional = false;
    while i < args.len() {
        let tok = &args[i];
        if !only_positional && tok == "--" {
            only_positional = true;
            i += 1;
            continue;
        }
        if !only_positional && (tok == "-h" || tok == "--help") {
            let _ = write!(out, "{}", TEST_HELP);
            let _ = out.flush();
            return Err(0);
        }
        if !only_positional && (tok == "--timeout" || tok.starts_with("--timeout=")) {
            let val = if let Some(v) = tok.strip_prefix("--timeout=") {
                v.to_string()
            } else {
                if i + 1 >= args.len() || option_like(&args[i + 1]) {
                    let _ = writeln!(
                        err,
                        "{}toolkit test-challenge: error: argument --timeout: expected one argument",
                        TEST_USAGE
                    );
                    return Err(2);
                }
                i += 1;
                args[i].clone()
            };
            match parse_py_int(&val) {
                Some(v) => timeout = v,
                None => {
                    let _ = writeln!(
                        err,
                        "{}toolkit test-challenge: error: argument --timeout: invalid int value: '{}'",
                        TEST_USAGE, val
                    );
                    return Err(2);
                }
            }
            i += 1;
            continue;
        }
        if !only_positional && option_like(tok) {
            extras.push(tok.clone());
            i += 1;
            continue;
        }
        if dir.is_none() {
            dir = Some(tok.clone());
        } else {
            extras.push(tok.clone());
        }
        i += 1;
    }
    if dir.is_none() {
        let _ = writeln!(
            err,
            "{}toolkit test-challenge: error: the following arguments are required: dir",
            TEST_USAGE
        );
        return Err(2);
    }
    if !extras.is_empty() {
        let _ = writeln!(
            err,
            "{}toolkit test-challenge: error: unrecognized arguments: {}",
            TEST_USAGE,
            extras.join(" ")
        );
        return Err(2);
    }
    Ok(TestArgs {
        dir: dir.unwrap(),
        timeout,
    })
}

/// 子命令入口（不含二进制名）：argv[0] 为 new-challenge / test-challenge。
pub fn cli_in(
    argv: &[String],
    root: &Path,
    cwd: &Path,
    env: &HashMap<String, String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if argv.is_empty() {
        let _ = write!(out, "{}", TOP_USAGE);
        let _ = out.flush();
        return 2;
    }
    if argv[0] == "-h" || argv[0] == "--help" {
        let _ = write!(out, "{}", TOP_USAGE);
        let _ = out.flush();
        return 0;
    }
    let cmd = argv[0].as_str();
    let rest = &argv[1..];
    match cmd {
        "new-challenge" => match parse_new_challenge(rest, out, err) {
            Ok(a) => {
                match new_challenge_inner(&a.name, &a.cat, a.dest.as_deref(), root, cwd, env, out) {
                    Ok(()) => {
                        let _ = out.flush();
                        0
                    }
                    Err(CliError(msg)) => {
                        let _ = writeln!(err, "错误: {}", msg);
                        let _ = err.flush();
                        2
                    }
                }
            }
            Err(code) => code,
        },
        "test-challenge" => match parse_test_challenge(rest, out, err) {
            Ok(a) => match test_challenge_inner(&a.dir, a.timeout, cwd, env, out, err) {
                Ok(code) => {
                    let _ = out.flush();
                    let _ = err.flush();
                    code
                }
                Err(CliError(msg)) => {
                    let _ = writeln!(err, "错误: {}", msg);
                    let _ = err.flush();
                    let _ = out.flush();
                    2
                }
            },
            Err(code) => code,
        },
        _ => {
            let _ = writeln!(err, "未知子命令: {}", cmd);
            let _ = err.flush();
            2
        }
    }
}

/// CLI 入口：从进程环境收集 root/cwd/env，写入真实 stdout/stderr。
pub fn cli(argv: &[String]) -> i32 {
    let root = find_root();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let env: HashMap<String, String> = std::env::vars_os()
        .filter_map(|(k, v)| match (k.into_string(), v.into_string()) {
            (Ok(k), Ok(v)) => Some((k, v)),
            _ => None,
        })
        .collect();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let code = cli_in(argv, &root, &cwd, &env, &mut out, &mut err);
    let _ = out.flush();
    let _ = err.flush();
    code
}
