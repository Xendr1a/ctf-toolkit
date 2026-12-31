//! HTTP 服务：axum 路由、同源校验、静态文件安全边界、与 toolkit.py 逐字段对齐的 JSON API。
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{to_bytes, Body};
use axum::extract::{Request, State};
use axum::http::{header, Method, Response, StatusCode};
use axum::Router;
use serde_json::{json, Map, Value};

use crate::config::{app_get, categories_json, cfg_tools};
use crate::runlog::tail_lines;
use crate::runner::{spawn_tool, stop_all, stop_run, trim_runs};
use crate::state::AppState;
use crate::util::{
    is_run_id, local_timestamp, now_epoch, parse_py_int, py_str, py_str_or_empty, round1,
    url_netloc,
};
use crate::wordlists::wordlists;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new().fallback(handle).with_state(state)
}

async fn handle(State(state): State<Arc<AppState>>, req: Request) -> Response<Body> {
    let method = req.method().clone();
    let head = method == Method::HEAD;
    let mut path = req.uri().path().to_string();
    if let Some(i) = path.find('#') {
        path.truncate(i);
    }
    let query_raw = req.uri().query().unwrap_or("").to_string();
    let query = parse_qs(&query_raw);

    if method == Method::GET || head {
        return handle_get(&state, &path, &query, head);
    }
    if method == Method::POST {
        return handle_post(state, req, &path, head).await;
    }
    // Python BaseHTTPRequestHandler 对未实现方法返回 501
    let body = format!("Unsupported method ('{}')", method).into_bytes();
    base_response(
        StatusCode::NOT_IMPLEMENTED,
        body,
        "text/plain; charset=utf-8",
        head,
    )
}

fn base_response(status: StatusCode, body: Vec<u8>, ctype: &str, head: bool) -> Response<Body> {
    let len = body.len();
    let resp_body = if head {
        Body::empty()
    } else {
        Body::from(body)
    };
    let mut res = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, ctype)
        .header(header::CONTENT_LENGTH, len.to_string())
        .header("x-content-type-options", "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        .body(resp_body)
        .unwrap();
    // 额外带上旧 Python 的 Server 头（可选，兼容任何检查）
    res.headers_mut().insert(
        header::SERVER,
        header::HeaderValue::from_static("ctf-toolkit"),
    );
    res
}

fn json_response(status: StatusCode, v: &Value, head: bool) -> Response<Body> {
    let body = serde_json::to_vec(v).unwrap_or_else(|_| b"null".to_vec());
    base_response(status, body, "application/json; charset=utf-8", head)
}

fn err_response(status: StatusCode, msg: &str, head: bool) -> Response<Body> {
    json_response(status, &json!({"error": msg}), head)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn unquote_plus(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Python `parse_qs`（keep_blank_values=False）中每个 key 的首个非空值。
fn parse_qs(q: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if q.is_empty() {
        return out;
    }
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        let key = unquote_plus(k);
        let val = unquote_plus(v);
        if val.is_empty() {
            continue;
        }
        out.entry(key).or_insert(val);
    }
    out
}

fn path_suffix(p: &Path) -> String {
    let name = match p.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        None => return String::new(),
    };
    if name.is_empty() || name == "." || name == ".." {
        return String::new();
    }
    match name.rfind('.') {
        Some(i) if i > 0 => name[i..].to_lowercase(),
        _ => String::new(),
    }
}

fn mime_for(p: &Path) -> &'static str {
    match path_suffix(p).as_str() {
        ".html" => "text/html; charset=utf-8",
        ".js" => "text/javascript; charset=utf-8",
        ".css" => "text/css; charset=utf-8",
        ".json" => "application/json",
        ".svg" => "image/svg+xml",
        ".png" => "image/png",
        ".jpg" => "image/jpeg",
        ".ico" => "image/x-icon",
        ".wasm" => "application/wasm",
        ".map" => "application/json",
        ".woff2" => "font/woff2",
        ".woff" => "font/woff",
        ".ttf" => "font/ttf",
        ".txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn handle_static(raw: PathBuf, base_raw: PathBuf, head: bool) -> Response<Body> {
    let base = match crate::util::resolve_path(&base_raw) {
        Ok(b) => b,
        Err(_) => return err_response(StatusCode::NOT_FOUND, "not found", head),
    };
    let mut p = match crate::util::resolve_path(&raw) {
        Ok(p) => p,
        Err(_) => return err_response(StatusCode::NOT_FOUND, "not found", head),
    };
    if p.is_dir() {
        p = match crate::util::resolve_path(&p.join("index.html")) {
            Ok(x) => x,
            Err(_) => return err_response(StatusCode::NOT_FOUND, "not found", head),
        };
    }
    if !p.starts_with(&base) {
        return err_response(StatusCode::FORBIDDEN, "forbidden", head);
    }
    let data = match fs::read(&p) {
        Ok(d) => d,
        Err(_) => return err_response(StatusCode::NOT_FOUND, "not found", head),
    };
    let ctype = mime_for(&p);
    base_response(StatusCode::OK, data, ctype, head)
}

fn handle_get(
    state: &Arc<AppState>,
    path: &str,
    query: &HashMap<String, String>,
    head: bool,
) -> Response<Body> {
    let root = &state.paths.root;
    if path == "/" || path == "/index.html" {
        return handle_static(root.join("web").join("index.html"), root.join("web"), head);
    }
    if let Some(rest) = path.strip_prefix("/web/") {
        return handle_static(root.join("web").join(rest), root.join("web"), head);
    }
    if let Some(rest) = path.strip_prefix("/vendor/") {
        return handle_static(root.join("vendor").join(rest), root.join("vendor"), head);
    }

    match path {
        "/api/state" => {
            let cfg = state.config.reload(root);
            let title = app_get(&cfg, "title")
                .cloned()
                .unwrap_or_else(|| Value::String("CTF Toolkit".to_string()));
            let workdir_default = app_get(&cfg, "workdir_default")
                .cloned()
                .unwrap_or_else(|| Value::String("~/ctf/evidence".to_string()));
            let wl = wordlists(root, &state.wordlists);
            let history = state
                .history
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .records
                .clone();
            let cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let uptime = round1(now_epoch() - state.started);
            let port = state.port.load(Ordering::SeqCst) as i64;
            let body = json!({
                "app": {
                    "title": title,
                    "port": port,
                    "uptime": uptime,
                    "root": root.to_string_lossy(),
                },
                "categories": categories_json(),
                "tools": cfg.get("tool").cloned().unwrap_or(Value::Array(Vec::new())),
                "wordlists": wl,
                "wordlists_dir": root.join("wordlists").to_string_lossy(),
                "workdir_default": workdir_default,
                "workdir_cwd": cwd,
                "history": history,
            });
            json_response(StatusCode::OK, &body, head)
        }
        "/api/poll" => {
            let id = query.get("id").cloned().unwrap_or_default();
            let run = state
                .runs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&id)
                .cloned();
            let run = match run {
                Some(r) => r,
                None => return err_response(StatusCode::NOT_FOUND, "no such run", head),
            };
            let from_s = query
                .get("from")
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let idx = match parse_py_int(&from_s) {
                Some(v) => v.max(0),
                None => return err_response(StatusCode::BAD_REQUEST, "from 必须是非负整数", head),
            };
            let p = run.poll_from(idx);
            let body = json!({
                "lines": p.lines,
                "next": p.next,
                "status": p.status.as_str(),
                "rc": p.rc,
                "elapsed": round1(p.elapsed),
            });
            json_response(StatusCode::OK, &body, head)
        }
        "/api/replay" => {
            let rid = query.get("id").cloned().unwrap_or_default();
            if !is_run_id(&rid) {
                return err_response(StatusCode::BAD_REQUEST, "无效的 run id", head);
            }
            let p = state.paths.logs.join(format!("{}.log", rid));
            if !p.exists() {
                return err_response(StatusCode::NOT_FOUND, "日志已不存在", head);
            }
            match tail_lines(&p, crate::runlog::TAIL_READ_BYTES, state.limits.max_lines) {
                Ok(lines) => {
                    let next = lines.len() as i64;
                    let body = json!({"lines": lines, "next": next, "status": "done"});
                    json_response(StatusCode::OK, &body, head)
                }
                Err(_) => err_response(StatusCode::NOT_FOUND, "日志已不存在", head),
            }
        }
        "/api/kill" => err_response(StatusCode::METHOD_NOT_ALLOWED, "用 POST", head),
        _ => err_response(StatusCode::NOT_FOUND, "not found", head),
    }
}

fn same_origin_ok(req: &Request) -> bool {
    let h = req.headers();
    let ok_header = h.get("x-requested-by").and_then(|v| v.to_str().ok()) == Some("toolkit");
    if !ok_header {
        return false;
    }
    if let Some(origin) = h
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty())
    {
        let host = h
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if url_netloc(origin) != host {
            return false;
        }
    }
    true
}

fn py_id_string(v: Option<&Value>) -> String {
    match v {
        Some(v) => py_str(v),
        None => "None".to_string(),
    }
}

async fn handle_post(state: Arc<AppState>, req: Request, path: &str, head: bool) -> Response<Body> {
    if !same_origin_ok(&req) {
        return err_response(StatusCode::FORBIDDEN, "拒绝：缺少 X-Requested-By 头", head);
    }
    let bytes = to_bytes(req.into_body(), 64 * 1024 * 1024)
        .await
        .unwrap_or_default();
    let d: Value = if bytes.is_empty() {
        Value::Object(Map::new())
    } else {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(v) if v.is_object() => v,
            _ => Value::Object(Map::new()),
        }
    };
    let get = |k: &str| -> Option<&Value> { d.get(k) };

    match path {
        "/api/run" => {
            let cfg = state.config.reload(&state.paths.root);
            let tool_val = get("tool");
            let tool = cfg_tools(&cfg)
                .iter()
                .find(|t| t.get("id") == tool_val)
                .cloned();
            let tool = match tool {
                Some(t) => t,
                None => return err_response(StatusCode::BAD_REQUEST, "未知工具", head),
            };
            let values: Vec<Value> = match get("values") {
                Some(Value::Array(a)) => a.clone(),
                _ => Vec::new(),
            };
            let extra = get("extra")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let target = get("target")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let cwd = match get("cwd").and_then(Value::as_str) {
                Some(s) if !s.is_empty() => s.to_string(),
                _ => app_get(&cfg, "workdir_default")
                    .and_then(Value::as_str)
                    .unwrap_or("~")
                    .to_string(),
            };
            match spawn_tool(&state, &tool, &values, &extra, &target, &cwd) {
                Ok(run) => {
                    trim_runs(&state);
                    let body = json!({
                        "id": run.id,
                        "cmdline": run.cmdline,
                        "cwd": run.cwd,
                    });
                    json_response(StatusCode::OK, &body, head)
                }
                Err(e) => err_response(StatusCode::BAD_REQUEST, &e, head),
            }
        }
        "/api/stop" => {
            let id = py_id_string(get("id"));
            let run = state
                .runs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&id)
                .cloned();
            match run {
                Some(r) if r.is_running() && r.pid() > 0 => {
                    stop_run(r);
                    json_response(StatusCode::OK, &json!({"ok": true}), head)
                }
                _ => err_response(StatusCode::BAD_REQUEST, "没有在跑", head),
            }
        }
        "/api/stop_all" => {
            let stopped = stop_all(&state);
            json_response(
                StatusCode::OK,
                &json!({"ok": true, "stopped": stopped}),
                head,
            )
        }
        "/api/export" => {
            let rid = py_str_or_empty(get("id").unwrap_or(&Value::Null));
            if !is_run_id(&rid) {
                return err_response(StatusCode::BAD_REQUEST, "无效的 run id", head);
            }
            let run = state
                .runs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&rid)
                .cloned();
            let src = match &run {
                Some(r) => r.log_path.clone(),
                None => state.paths.logs.join(format!("{}.log", rid)),
            };
            if !src.exists() {
                return err_response(StatusCode::NOT_FOUND, "日志不存在", head);
            }
            let slug = match &run {
                Some(r) => r.tool_id.clone(),
                None => "run".to_string(),
            };
            let dst_dir = state.paths.home.join("ctf").join("evidence").join(&slug);
            if let Err(e) = fs::create_dir_all(&dst_dir) {
                return json_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    &json!({"error": crate::util::py_os_error(&e, Some(&dst_dir))}),
                    head,
                );
            }
            let dst = dst_dir.join(format!("{}_{}.log", local_timestamp(), rid));
            match fs::copy(&src, &dst) {
                Ok(_) => json_response(
                    StatusCode::OK,
                    &json!({"path": dst.to_string_lossy()}),
                    head,
                ),
                Err(e) => json_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    &json!({"error": crate::util::py_os_error(&e, Some(&src))}),
                    head,
                ),
            }
        }
        _ => err_response(StatusCode::NOT_FOUND, "not found", head),
    }
}

/// 启动在独立线程 + tokio runtime 中的 HTTP 服务。
pub struct Server {
    pub port: u16,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    done: Option<std::sync::mpsc::Receiver<()>>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    pub fn start(listener: std::net::TcpListener, state: Arc<AppState>) -> Result<Server, String> {
        let port = listener
            .local_addr()
            .map_err(|e| format!("监听地址获取失败: {}", e))?
            .port();
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("监听设置失败: {}", e))?;
        state.set_port(port);
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let state_thread = state.clone();
        let join = std::thread::Builder::new()
            .name("ctf-toolkit-http".to_string())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        eprintln!("HTTP 运行时启动失败: {}", e);
                        let _ = done_tx.send(());
                        return;
                    }
                };
                rt.block_on(async move {
                    let tokio_listener = match tokio::net::TcpListener::from_std(listener) {
                        Ok(l) => l,
                        Err(e) => {
                            eprintln!("HTTP 监听失败: {}", e);
                            let _ = done_tx.send(());
                            return;
                        }
                    };
                    let app = router(state_thread);
                    let serve =
                        axum::serve(tokio_listener, app).with_graceful_shutdown(async move {
                            let _ = shutdown_rx.await;
                        });
                    if let Err(e) = serve.await {
                        eprintln!("HTTP 服务退出: {}", e);
                    }
                    let _ = done_tx.send(());
                });
            })
            .map_err(|e| format!("无法启动 HTTP 线程: {}", e))?;
        Ok(Server {
            port,
            shutdown: Some(shutdown_tx),
            done: Some(done_rx),
            join: Some(join),
        })
    }

    /// 通知停止并等待（最多 timeout）；超时则放弃等待，进程退出时线程随之结束。
    pub fn stop(&mut self, timeout: Duration) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        let finished = match self.done.take() {
            Some(rx) => rx.recv_timeout(timeout).is_ok(),
            None => true,
        };
        if finished {
            if let Some(j) = self.join.take() {
                let _ = j.join();
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
    }
}
