//! 命令拼装：与旧 toolkit.py 的 subst/tgt_value/abs_wordlists/build 逐字节等价。
use std::path::Path;

use serde_json::Value;

use crate::util::{
    py_splitlines, py_str, py_str_or_empty, py_strip, py_strip_newlines, py_truthy, url_hostname,
};

pub struct Built {
    pub argv: Vec<String>,
    pub pretty: String,
}

/// Python `shlex.quote`（安全字符集为 ASCII 字母数字 + `%+,-./:=@_`）。
pub fn shell_quote(s: &str) -> String {
    if s.is_empty() {
        return "''".to_string();
    }
    let safe = |b: u8| -> bool {
        b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'%' | b'+' | b',' | b'-' | b'.' | b'/' | b':' | b'=' | b'@' | b'_'
            )
    };
    if s.bytes().all(safe) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            out.push_str("'\"'\"'");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShState {
    Space,
    Word,
    Single,
    Double,
    Escape,
}

fn is_shlex_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// Python `shlex.split(s, comments=False, posix=True)` 等价实现。
/// （shlex crate 把 `#` 当注释、空白集合也不含 `\r`，与 Python 不等价，故按 shlex.py 状态机实现。）
pub fn shell_split(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut token = String::new();
    let mut quoted = false;
    let mut state = ShState::Space;
    let mut escaped_state = ShState::Word;
    let mut chars = s.chars();
    let mut cur = chars.next();
    loop {
        match state {
            ShState::Space => match cur {
                None => break,
                Some(c) if is_shlex_ws(c) => cur = chars.next(),
                Some('\\') => {
                    escaped_state = ShState::Word;
                    state = ShState::Escape;
                    cur = chars.next();
                }
                Some('\'') => {
                    state = ShState::Single;
                    cur = chars.next();
                }
                Some('"') => {
                    state = ShState::Double;
                    cur = chars.next();
                }
                Some(c) => {
                    token.push(c);
                    state = ShState::Word;
                    cur = chars.next();
                }
            },
            ShState::Single => {
                quoted = true;
                match cur {
                    None => return Err("No closing quotation".to_string()),
                    Some('\'') => {
                        state = ShState::Word;
                        cur = chars.next();
                    }
                    Some(c) => {
                        token.push(c);
                        cur = chars.next();
                    }
                }
            }
            ShState::Double => {
                quoted = true;
                match cur {
                    None => return Err("No closing quotation".to_string()),
                    Some('"') => {
                        state = ShState::Word;
                        cur = chars.next();
                    }
                    Some('\\') => {
                        escaped_state = ShState::Double;
                        state = ShState::Escape;
                        cur = chars.next();
                    }
                    Some(c) => {
                        token.push(c);
                        cur = chars.next();
                    }
                }
            }
            ShState::Word => match cur {
                None => {
                    if !token.is_empty() || quoted {
                        out.push(std::mem::take(&mut token));
                    }
                    break;
                }
                Some(c) if is_shlex_ws(c) => {
                    if !token.is_empty() || quoted {
                        out.push(std::mem::take(&mut token));
                        quoted = false;
                    }
                    state = ShState::Space;
                    cur = chars.next();
                }
                Some('\'') => {
                    state = ShState::Single;
                    cur = chars.next();
                }
                Some('"') => {
                    state = ShState::Double;
                    cur = chars.next();
                }
                Some('\\') => {
                    escaped_state = ShState::Word;
                    state = ShState::Escape;
                    cur = chars.next();
                }
                Some(c) => {
                    token.push(c);
                    cur = chars.next();
                }
            },
            ShState::Escape => match cur {
                None => return Err("No escaped character".to_string()),
                Some(c) => {
                    if escaped_state == ShState::Double && c != '\\' && c != '"' {
                        token.push('\\');
                    }
                    token.push(c);
                    state = escaped_state;
                    cur = chars.next();
                }
            },
        }
    }
    Ok(out)
}

pub fn subst(s: &str, root: &Path, target: &str) -> String {
    let mut out = s.replace("{{ROOT}}", &root.to_string_lossy());
    if !target.is_empty() && out.contains("{{TARGET}}") {
        out = out.replace("{{TARGET}}", target);
    }
    out
}

/// 主字段留空时用顶部目标框填：占位符里有 {{TARGET}} 就代入，否则取主机名。
pub fn tgt_value(f: &Value, target: &str) -> String {
    let ph_val = f.get("ph");
    let ph_owned: String = match ph_val {
        Some(v) if py_truthy(v) => py_str(v),
        _ => "{{TARGET}}".to_string(),
    };
    if ph_owned.contains("{{TARGET}}") {
        return ph_owned.replace("{{TARGET}}", target);
    }
    let s = if target.contains("//") {
        target.to_string()
    } else {
        format!("//{}", target)
    };
    match url_hostname(&s) {
        Ok(Some(h)) => h,
        Ok(None) => target.to_string(),
        Err(_) => target.to_string(),
    }
}

/// 把 wordlists/ 开头的相对字典路径换成绝对路径。
pub fn abs_wordlists(tokens: Vec<String>, root: &Path) -> Vec<String> {
    let wd = root.join("wordlists");
    let wd_str = wd.to_string_lossy();
    tokens
        .into_iter()
        .map(|t| {
            if let Some(rest) = t.strip_prefix("wordlists/") {
                format!("{}/{}", wd_str, rest)
            } else {
                t
            }
        })
        .collect()
}

fn field_flag(f: &Value) -> Option<String> {
    match f.get("flag") {
        Some(v) if py_truthy(v) => Some(py_str(v)),
        _ => None,
    }
}

fn field_is_bool(f: &Value) -> bool {
    f.get("kind").and_then(Value::as_str) == Some("bool")
}

fn is_bool_true_raw(raw: &Value) -> bool {
    match raw {
        Value::Bool(true) => true,
        Value::String(s) => s == "1" || s == "true" || s == "on",
        Value::Number(n) => n.as_f64() == Some(1.0),
        _ => false,
    }
}

/// 把表单值拼成 argv。返回 (argv, 人类可读命令行)。
pub fn build(
    tool: &Value,
    values: &[Value],
    extra: &str,
    target: &str,
    root: &Path,
) -> Result<Built, String> {
    let empty_fields = Vec::new();
    let fields = tool
        .get("fields")
        .and_then(Value::as_array)
        .unwrap_or(&empty_fields);
    let mut args: Vec<String> = Vec::new();

    for (i, f) in fields.iter().enumerate() {
        let mut raw: Value = match values.get(i) {
            Some(v) => v.clone(),
            None => f.get("default").cloned().unwrap_or(Value::Null),
        };
        if py_truthy(f.get("tgt").unwrap_or(&Value::Null))
            && py_strip(&py_str_or_empty(&raw)).is_empty()
            && !target.is_empty()
        {
            raw = Value::String(tgt_value(f, target));
        }
        if field_is_bool(f) {
            if is_bool_true_raw(&raw) {
                if let Some(flag) = field_flag(f) {
                    args.push(flag);
                }
            }
            continue;
        }
        // Python: if isinstance(raw, bool): raw = "1" if raw else ""
        let raw_str = if let Value::Bool(b) = raw {
            if b {
                "1".to_string()
            } else {
                String::new()
            }
        } else {
            py_str_or_empty(&raw)
        };
        let val = py_strip_newlines(&subst(&raw_str, root, target)).to_string();
        if py_strip(&val).is_empty() {
            continue;
        }
        let flag = field_flag(f);
        if py_truthy(f.get("repeat").unwrap_or(&Value::Null)) {
            for ln in py_splitlines(&val) {
                let ln = py_strip(&ln);
                if ln.is_empty() {
                    continue;
                }
                if let Some(fl) = &flag {
                    args.push(fl.clone());
                    args.push(ln.to_string());
                } else {
                    args.push(ln.to_string());
                }
            }
            continue;
        }
        if let Some(fl) = flag {
            args.push(fl);
            args.push(val);
        } else {
            args.push(val);
        }
    }

    let extra_trim = py_strip(extra);
    if !extra.is_empty() && !extra_trim.is_empty() {
        let expanded = subst(extra_trim, root, target);
        let split = shell_split(&expanded)?;
        args.extend(split);
    }

    let mode = tool.get("mode").and_then(Value::as_str).unwrap_or("argv");
    if mode == "shell" {
        let mut parts: Vec<String> = Vec::new();
        for (i, f) in fields.iter().enumerate() {
            let mut raw: Value = values
                .get(i)
                .cloned()
                .unwrap_or(Value::String(String::new()));
            // Python: if isinstance(raw, (bool, int)): raw = "1" if raw else ""
            let is_py_int_or_bool = match &raw {
                Value::Bool(_) => true,
                Value::Number(n) => !n.is_f64(),
                _ => false,
            };
            if is_py_int_or_bool {
                let truthy = match &raw {
                    Value::Bool(b) => *b,
                    Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
                    _ => false,
                };
                raw = Value::String(if truthy { "1".into() } else { String::new() });
            }
            if py_truthy(f.get("tgt").unwrap_or(&Value::Null))
                && py_strip(&py_str_or_empty(&raw)).is_empty()
                && !target.is_empty()
            {
                raw = Value::String(tgt_value(f, target));
            }
            let stripped = py_strip(&subst(&py_str_or_empty(&raw), root, target)).to_string();
            if stripped.is_empty() {
                continue;
            }
            if py_truthy(f.get("raw").unwrap_or(&Value::Null)) {
                parts.push(stripped);
            } else {
                parts.push(shell_quote(&stripped));
            }
        }
        if !extra.is_empty() && !py_strip(extra).is_empty() {
            parts.push(subst(py_strip(extra), root, target));
        }
        let joined = parts.join(" ").replace(
            "wordlists/",
            &format!("{}/", root.join("wordlists").to_string_lossy()),
        );
        args = vec![joined];
    }

    let cmd_tokens: Vec<String> = tool
        .get("cmd")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().map(py_str).collect())
        .unwrap_or_default();
    let mut argv: Vec<String> = cmd_tokens
        .into_iter()
        .map(|c| subst(&c, root, target))
        .collect();
    argv.extend(abs_wordlists(args, root));
    let pretty = argv
        .iter()
        .map(|a| shell_quote(a))
        .collect::<Vec<_>>()
        .join(" ");
    Ok(Built { argv, pretty })
}
