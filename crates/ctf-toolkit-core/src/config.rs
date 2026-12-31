//! tools.toml 加载、默认值归一化与按 mtime 热重载。
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde_json::{Map, Value};

use crate::util::{py_os_error, py_str, py_truthy};

pub const CATEGORIES: &[(&str, &str)] = &[
    ("recon", "探测"),
    ("brute", "爆破"),
    ("vuln", "漏洞利用"),
    ("local", "本地/辅助"),
];

pub fn categories_json() -> Value {
    let mut m = Map::new();
    for (k, v) in CATEGORIES {
        m.insert((*k).to_string(), Value::String((*v).to_string()));
    }
    Value::Object(m)
}

fn toml_to_json(v: toml::Value) -> Value {
    match v {
        toml::Value::String(s) => Value::String(s),
        toml::Value::Integer(i) => Value::Number(i.into()),
        toml::Value::Float(f) => serde_json::Number::from_f64(f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(a) => Value::Array(a.into_iter().map(toml_to_json).collect()),
        toml::Value::Table(t) => {
            let mut m = Map::new();
            for (k, val) in t {
                m.insert(k, toml_to_json(val));
            }
            Value::Object(m)
        }
    }
}

fn setdefault(m: &mut Map<String, Value>, key: &str, val: Value) {
    if !m.contains_key(key) {
        m.insert(key.to_string(), val);
    }
}

/// 与 Python `load_config()` 等价：读 tools.toml、补默认值、字段归一化。
pub fn load_config(root: &Path) -> Result<Value, String> {
    let path = root.join("tools.toml");
    let bytes = fs::read(&path).map_err(|e| py_os_error(&e, Some(&path)))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("invalid utf-8: {}", e))?;
    let tval: toml::Value = toml::from_str(&text).map_err(|e| e.to_string())?;
    let mut cfg = toml_to_json(tval);
    let obj = cfg
        .as_object_mut()
        .ok_or_else(|| "tools.toml 顶层必须是表".to_string())?;
    if !obj.contains_key("app") {
        obj.insert("app".to_string(), Value::Object(Map::new()));
    }
    let mut tools_out: Vec<Value> = Vec::new();
    if let Some(Value::Array(tools)) = obj.get("tool") {
        for t in tools {
            let mut tv = t.clone();
            if let Some(tm) = tv.as_object_mut() {
                setdefault(tm, "mode", Value::String("argv".to_string()));
                setdefault(tm, "icon", Value::String("•".to_string()));
                setdefault(tm, "view", Value::String("form".to_string()));
                setdefault(tm, "presets", Value::Array(Vec::new()));
                setdefault(tm, "notes", Value::String(String::new()));
                setdefault(tm, "cmd", Value::Array(Vec::new()));
                let raw_fields = tm
                    .get("fields")
                    .cloned()
                    .unwrap_or_else(|| Value::Array(Vec::new()));
                let mut fields_out: Vec<Value> = Vec::new();
                if let Value::Array(fields) = raw_fields {
                    for f in fields {
                        let mut fv = f;
                        if let Some(fm) = fv.as_object_mut() {
                            setdefault(fm, "flag", Value::String(String::new()));
                            setdefault(fm, "kind", Value::String("text".to_string()));
                            if !fm.contains_key("label") {
                                let label = match fm.get("flag") {
                                    Some(v) if py_truthy(v) => v.clone(),
                                    _ => Value::String("参数".to_string()),
                                };
                                fm.insert("label".to_string(), label);
                            }
                            setdefault(fm, "ph", Value::String(String::new()));
                            setdefault(fm, "hint", Value::String(String::new()));
                            setdefault(fm, "default", Value::String(String::new()));
                            setdefault(fm, "options", Value::Array(Vec::new()));
                            setdefault(fm, "repeat", Value::Bool(false));
                            setdefault(fm, "req", Value::Bool(false));
                        }
                        fields_out.push(fv);
                    }
                }
                tm.insert("fields".to_string(), Value::Array(fields_out));
                tm.remove("fields_php");
            }
            tools_out.push(tv);
        }
    }
    obj.insert("tool".to_string(), Value::Array(tools_out));
    Ok(cfg)
}

struct ConfigInner {
    cfg: Arc<Value>,
    mtime: Option<SystemTime>,
}

pub struct ConfigStore {
    inner: Mutex<ConfigInner>,
}

impl ConfigStore {
    pub fn load(root: &Path) -> Result<ConfigStore, String> {
        let cfg = load_config(root)?;
        let mtime = fs::metadata(root.join("tools.toml"))
            .ok()
            .and_then(|m| m.modified().ok());
        Ok(ConfigStore {
            inner: Mutex::new(ConfigInner {
                cfg: Arc::new(cfg),
                mtime,
            }),
        })
    }

    pub fn current(&self) -> Arc<Value> {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.cfg.clone()
    }

    /// 按 mtime 热重载；解析失败保留旧配置并向 stderr 打警告，不更新 mtime。
    pub fn reload(&self, root: &Path) -> Arc<Value> {
        let path = root.join("tools.toml");
        let mtime = match fs::metadata(&path).and_then(|m| m.modified()) {
            Ok(m) => m,
            Err(_) => return self.current(),
        };
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if Some(mtime) != g.mtime {
            match load_config(root) {
                Ok(cfg) => {
                    g.cfg = Arc::new(cfg);
                    g.mtime = Some(mtime);
                }
                Err(e) => {
                    eprintln!("[warn] tools.toml 解析失败，继续用旧配置: {}", e);
                }
            }
        }
        g.cfg.clone()
    }
}

pub fn cfg_tools(cfg: &Value) -> &[Value] {
    cfg.get("tool")
        .and_then(Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

pub fn app_map(cfg: &Value) -> Option<&Map<String, Value>> {
    cfg.get("app").and_then(Value::as_object)
}

pub fn app_get<'a>(cfg: &'a Value, key: &str) -> Option<&'a Value> {
    app_map(cfg).and_then(|m| m.get(key))
}

pub fn app_str<'a>(cfg: &'a Value, key: &str) -> Option<&'a str> {
    app_get(cfg, key).and_then(Value::as_str)
}

pub fn tool_id_str(tool: &Value) -> String {
    tool.get("id").map(py_str).unwrap_or_default()
}

pub fn tool_name_str(tool: &Value) -> String {
    tool.get("name").map(py_str).unwrap_or_default()
}
