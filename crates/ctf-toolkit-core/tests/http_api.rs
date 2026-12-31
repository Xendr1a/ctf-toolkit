//! HTTP API 黑盒契约测试（经 axum Router oneshot）+ 运行器集成测试。
//! 覆盖原 ApiValidationTest / StaticPathTest / ShutdownTest 以及契约里的
//! 状态、轮询、回放、导出、同源校验、并发上限、日志裁剪、内存行丢弃、历史等。
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use ctf_toolkit_core::assemble::shell_quote;
use ctf_toolkit_core::http::router;
use ctf_toolkit_core::paths::Paths;
use ctf_toolkit_core::runner::{terminate_runs, Limits};
use ctf_toolkit_core::state::AppState;

struct TestEnv {
    _dir: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
    state_dir: PathBuf,
    app: Arc<AppState>,
}

fn tools_toml(home: &Path) -> String {
    format!(
        r#"[app]
title = "Test Toolkit"
port = 0
workdir_default = "{home}/work"
proxy_env = "http://cfg-proxy:1"

[[tool]]
id = "shell"
name = "自由命令"
category = "local"
mode = "shell"
cmd = ["bash", "-lc"]
fields = [
  {{ flag = "", label = "命令", kind = "textarea", raw = true }},
]

[[tool]]
id = "echo"
name = "echo"
category = "recon"
cmd = ["echo"]
fields = [
  {{ flag = "-u", label = "url", kind = "text" }},
]
presets = [
  {{ label = "p", args = "-x", set = {{ "-u" = "http://x" }} }},
]

[[tool]]
id = "ok64"
name = "ok64"
category = "local"
mode = "shell"
allow_empty = true
ok_codes = [0, 64]
cmd = ["bash", "-lc"]
fields = [
  {{ flag = "", label = "cmd", kind = "textarea", raw = true }},
]

[[tool]]
id = "strip"
name = "strip"
category = "local"
mode = "shell"
strip_proxy = true
cmd = ["bash", "-lc"]
fields = [
  {{ flag = "", label = "cmd", kind = "textarea", raw = true }},
]

[[tool]]
id = "missingbin"
name = "missingbin"
category = "local"
cmd = ["ctf-toolkit-no-such-binary-xyz"]
fields = [
  {{ flag = "", label = "x", kind = "text" }},
]
"#,
        home = home.display()
    )
}

fn setup() -> TestEnv {
    setup_with_limits(Limits::default())
}

fn setup_with_limits(limits: Limits) -> TestEnv {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path();
    let root = base.join("base");
    let home = base.join("home");
    let state_dir = base.join("state");
    fs::create_dir_all(root.join("web").join("sub")).unwrap();
    fs::create_dir_all(root.join("vendor").join("chef")).unwrap();
    fs::create_dir_all(root.join("wordlists")).unwrap();
    fs::create_dir_all(home.join("work")).unwrap();
    fs::create_dir_all(home.join(".local/bin")).unwrap();
    fs::write(root.join("tools.toml"), tools_toml(&home)).unwrap();
    fs::write(root.join("web/index.html"), "<h1>index</h1>").unwrap();
    fs::write(root.join("web/style.css"), "body{color:red}").unwrap();
    fs::write(root.join("web/app.js"), "console.log(1)").unwrap();
    fs::write(root.join("web/sub/index.html"), "<h1>sub</h1>").unwrap();
    fs::write(root.join("vendor/chef/index.html"), "<h1>chef</h1>").unwrap();
    fs::write(root.join("wordlists/common.txt"), "admin\nlogin\n").unwrap();

    // 仓库外的秘文与符号链接逃逸
    let outside = base.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "TOOLKIT_TEST_SECRET_MARKER").unwrap();
    fs::write(outside.join("index.html"), "SYMLINK_INDEX_MARKER").unwrap();
    symlink(outside.join("secret.txt"), root.join("web/link.txt")).unwrap();
    let idx_dir = root.join("web/idxleak");
    fs::create_dir_all(&idx_dir).unwrap();
    symlink(outside.join("index.html"), idx_dir.join("index.html")).unwrap();

    // 前缀混淆的同级目录
    let evil = base.join("base_evil");
    fs::create_dir_all(&evil).unwrap();
    fs::write(evil.join("secret.txt"), "EVIL_SIBLING_MARKER").unwrap();

    let paths = Paths::custom(root.clone(), home.clone(), state_dir.clone());
    let app = AppState::bootstrap(paths, limits).unwrap();
    app.set_port(18080);
    TestEnv {
        _dir: dir,
        root,
        home,
        state_dir,
        app,
    }
}

async fn send(
    app: &Arc<AppState>,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<String>,
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let req = b.body(Body::from(body.unwrap_or_default())).unwrap();
    let resp = router(app.clone()).oneshot(req).await.unwrap();
    let (parts, body) = resp.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes().to_vec();
    (parts.status, parts.headers, bytes)
}

async fn get(app: &Arc<AppState>, uri: &str) -> (StatusCode, Vec<u8>) {
    let (s, _, b) = send(app, Method::GET, uri, &[], None).await;
    (s, b)
}

async fn get_json(app: &Arc<AppState>, uri: &str) -> (StatusCode, Value) {
    let (s, b) = get(app, uri).await;
    let v = serde_json::from_slice(&b).unwrap_or(Value::Null);
    (s, v)
}

async fn post_json(app: &Arc<AppState>, uri: &str, body: &Value) -> (StatusCode, Value) {
    let (s, _, b) = send(
        app,
        Method::POST,
        uri,
        &[
            ("x-requested-by", "toolkit"),
            ("content-type", "application/json"),
        ],
        Some(body.to_string()),
    )
    .await;
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

async fn wait_finished(app: &Arc<AppState>, id: &str) -> Value {
    for _ in 0..400 {
        let (s, v) = get_json(app, &format!("/api/poll?id={}&from=0", id)).await;
        if s == StatusCode::OK && v["status"] != "running" {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("run {} 未在 8s 内结束", id);
}

// ── 静态路由与安全边界 ────────────────────────────────────────────────────

#[tokio::test]
async fn static_routes_security_and_headers() {
    let env = setup();
    let app = &env.app;

    // GET / 与 /web/ 目录 index
    let (s, _, b) = send(app, Method::GET, "/", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b, b"<h1>index</h1>");
    let (s, _, b) = send(app, Method::GET, "/web/", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b, b"<h1>index</h1>");
    let (s, _, b) = send(app, Method::GET, "/web/sub/", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b, b"<h1>sub</h1>");

    // 正常静态资源 + Content-Type/安全头
    let (s, h, b) = send(app, Method::GET, "/web/style.css", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b, b"body{color:red}");
    assert_eq!(h["content-type"], "text/css; charset=utf-8");
    assert_eq!(h["x-content-type-options"], "nosniff");
    assert_eq!(h["cache-control"], "no-store");
    assert_eq!(h["content-length"], b.len().to_string());
    let (s, h, _) = send(app, Method::GET, "/web/app.js", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h["content-type"], "text/javascript; charset=utf-8");
    let (s, h, _) = send(app, Method::GET, "/vendor/chef/index.html", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h["content-type"], "text/html; charset=utf-8");

    // 符号链接逃逸 → 403，不泄漏内容
    let (s, _, b) = send(app, Method::GET, "/web/link.txt", &[], None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert!(!String::from_utf8_lossy(&b).contains("TOOLKIT_TEST_SECRET_MARKER"));
    assert_eq!(
        serde_json::from_slice::<Value>(&b).unwrap()["error"],
        "forbidden"
    );

    // 目录 index 符号链接逃逸 → 403
    let (s, _, b) = send(app, Method::GET, "/web/idxleak/", &[], None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert!(!String::from_utf8_lossy(&b).contains("SYMLINK_INDEX_MARKER"));

    // 同级前缀目录混淆 → 403（不能靠字符串 startswith）
    let (s, _, b) = send(
        app,
        Method::GET,
        "/web/../../base_evil/secret.txt",
        &[],
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert!(!String::from_utf8_lossy(&b).contains("EVIL_SIBLING_MARKER"));

    // 静态路由不能逃出 web/
    let (s, _, _) = send(app, Method::GET, "/web/../tools.toml", &[], None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _, _) = send(app, Method::GET, "/web/%2e%2e/tools.toml", &[], None).await;
    assert_eq!(s, StatusCode::NOT_FOUND); // Python urlparse 不 percent-decode 路径

    // 不存在 → 404 JSON；vendor 不存在 → 404
    let (s, _, b) = send(app, Method::GET, "/web/nope.css", &[], None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(
        serde_json::from_slice::<Value>(&b).unwrap()["error"],
        "not found"
    );
    let (s, _, _) = send(app, Method::GET, "/vendor/missing.txt", &[], None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // HEAD 不写 body，但 Content-Length 为完整长度
    let (s, h, b) = send(app, Method::HEAD, "/web/style.css", &[], None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(b.is_empty());
    assert_eq!(h["content-length"], "15");
    assert_eq!(h["content-type"], "text/css; charset=utf-8");

    // 未知路由
    let (s, v) = get_json(app, "/api/nope").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "not found");
    let (s, v) = get_json(app, "/api/kill").await;
    assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(v["error"], "用 POST");
}

// ── /api/state ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn state_fields_match_contract() {
    let env = setup();
    let (s, v) = get_json(&env.app, "/api/state").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["app"]["title"], "Test Toolkit");
    assert_eq!(v["app"]["port"], 18080);
    assert_eq!(v["app"]["root"], env.root.to_string_lossy().as_ref());
    assert!(v["app"]["uptime"].is_number());
    assert_eq!(v["categories"]["recon"], "探测");
    assert_eq!(v["categories"]["brute"], "爆破");
    assert_eq!(v["categories"]["vuln"], "漏洞利用");
    assert_eq!(v["categories"]["local"], "本地/辅助");
    let tools = v["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 5);
    let shell = tools.iter().find(|t| t["id"] == "shell").unwrap();
    assert_eq!(shell["mode"], "shell");
    assert_eq!(shell["icon"], "•");
    assert_eq!(shell["view"], "form");
    assert_eq!(shell["notes"], "");
    assert_eq!(shell["presets"], json!([]));
    assert_eq!(shell["fields"][0]["label"], "命令");
    assert_eq!(shell["fields"][0]["kind"], "textarea");
    assert_eq!(
        v["wordlists"],
        json!([{"path":"wordlists/common.txt","label":"common.txt（2 行）"}])
    );
    assert_eq!(
        v["wordlists_dir"],
        env.root.join("wordlists").to_string_lossy().as_ref()
    );
    assert_eq!(v["workdir_default"], format!("{}/work", env.home.display()));
    assert_eq!(
        v["workdir_cwd"],
        std::env::current_dir().unwrap().to_string_lossy().as_ref()
    );
    assert_eq!(v["history"], json!([]));
}

// ── poll / replay 校验 ─────────────────────────────────────────────────────

#[tokio::test]
async fn api_poll_and_replay_validation() {
    let env = setup();
    let app = &env.app;

    // 未知 id 404
    let (s, v) = get_json(app, "/api/poll?id=doesnotexist&from=0").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "no such run");

    // 起一个短任务
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"echo","values":["x"],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = v["id"].as_str().unwrap().to_string();
    let (s, v) = get_json(app, &format!("/api/poll?id={}&from=abc", id)).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "from 必须是非负整数");
    // 负数 from 合法（按 0 处理）
    let (s, v) = get_json(app, &format!("/api/poll?id={}&from=-5", id)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["lines"].is_array());
    assert!(v["next"].is_i64());
    // 缺省 from=0
    let (s, _v) = get_json(app, &format!("/api/poll?id={}", id)).await;
    assert_eq!(s, StatusCode::OK);
    wait_finished(app, &id).await;

    // replay：合法 12hex id
    fs::write(
        env.state_dir.join("logs/0123456789ab.log"),
        "OK_LINE\nsecond\n",
    )
    .unwrap();
    let (s, v) = get_json(app, "/api/replay?id=0123456789ab").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["lines"], json!(["OK_LINE", "second"]));
    assert_eq!(v["next"], 2);
    assert_eq!(v["status"], "done");

    // replay：路径穿越/非法 id 400 且不泄漏内容
    let outside = env._dir.path().join("outside/secret.log");
    fs::write(&outside, "TRAVERSAL_MARKER").unwrap();
    for bad in [
        "/api/replay?id=..%2F..%2Foutside%2Fsecret.log",
        "/api/replay?id=..%2Foutside%2Fsecret",
        "/api/replay?id=0123456789AB",
        "/api/replay?id=0123456789a",
        "/api/replay?id=",
        "/api/replay",
    ] {
        let (s, b) = get(app, bad).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{}", bad);
        assert!(!String::from_utf8_lossy(&b).contains("TRAVERSAL_MARKER"));
        assert_eq!(
            serde_json::from_slice::<Value>(&b).unwrap()["error"],
            "无效的 run id"
        );
    }
    // replay：不存在的合法 id 404
    let (s, v) = get_json(app, "/api/replay?id=fedcba987654").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "日志已不存在");
}

// ── POST 同源校验与未知路由 ─────────────────────────────────────────────────

#[tokio::test]
async fn post_origin_and_generic_errors() {
    let env = setup();
    let app = &env.app;
    // 缺 X-Requested-By → 403
    let (s, _, b) = send(
        app,
        Method::POST,
        "/api/run",
        &[("content-type", "application/json")],
        Some(json!({"tool":"echo","values":["x"]}).to_string()),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(
        serde_json::from_slice::<Value>(&b).unwrap()["error"],
        "拒绝：缺少 X-Requested-By 头"
    );
    // 错误头值 → 403
    let (s, _, _) = send(
        app,
        Method::POST,
        "/api/run",
        &[("x-requested-by", "other")],
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Origin 不匹配 Host → 403
    let (s, _, _) = send(
        app,
        Method::POST,
        "/api/stop_all",
        &[
            ("x-requested-by", "toolkit"),
            ("origin", "http://evil.example"),
            ("host", "127.0.0.1:18080"),
        ],
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Origin "null" → 403
    let (s, _, _) = send(
        app,
        Method::POST,
        "/api/stop_all",
        &[
            ("x-requested-by", "toolkit"),
            ("origin", "null"),
            ("host", "127.0.0.1:18080"),
        ],
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Origin netloc == Host → 通过
    let (s, _, b) = send(
        app,
        Method::POST,
        "/api/stop_all",
        &[
            ("x-requested-by", "toolkit"),
            ("origin", "http://127.0.0.1:18080"),
            ("host", "127.0.0.1:18080"),
        ],
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<Value>(&b).unwrap()["stopped"], 0);
    // 未知 POST 路由（通过校验后）→ 404
    let (s, v) = post_json(app, "/api/nope", &json!({})).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "not found");
    // POST /api/kill → 404（Python 只实现了 GET /api/kill 的 405）
    let (s, _) = post_json(app, "/api/kill", &json!({})).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // 非法 JSON body → 当成 {}；/api/run 未知工具
    let (s, _, b) = send(
        app,
        Method::POST,
        "/api/run",
        &[("x-requested-by", "toolkit")],
        Some("{not json".to_string()),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(
        serde_json::from_slice::<Value>(&b).unwrap()["error"],
        "未知工具"
    );
}

// ── /api/run 校验 ──────────────────────────────────────────────────────────

#[tokio::test]
async fn api_run_validation_and_errors() {
    let env = setup();
    let app = &env.app;

    // 未知工具
    let (s, v) = post_json(app, "/api/run", &json!({"tool":"nope"})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "未知工具");
    // 无参数
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["   "],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "没有任何参数——至少填一个字段或用预设");
    // 工作目录不存在
    let missing = env.root.join("no-such-dir");
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["echo hi"],"cwd": missing.to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], format!("工作目录不存在: {}", missing.display()));
    // 缺省 cwd 用 workdir_default，且 ~ 展开
    let (s, v) = post_json(app, "/api/run", &json!({"tool":"echo","values":["hi"]})).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["cwd"], env.home.join("work").to_string_lossy().as_ref());
    assert_eq!(v["cmdline"], "echo -u hi");
    let id = v["id"].as_str().unwrap();
    assert_eq!(id.len(), 12);
    assert!(id
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    wait_finished(app, id).await;

    // 命令不存在
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"missingbin","values":["x"],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .starts_with("命令不存在: ctf-toolkit-no-such-binary-xyz ("),
        "error={}",
        v["error"]
    );

    // 并发上限 20：占满信号量后报错，释放后恢复
    let mut permits = Vec::new();
    for _ in 0..20 {
        permits.push(env.app.slots.clone().try_acquire_owned().unwrap());
    }
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"echo","values":["x"],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "并发已满（最多 20 个同时跑），先停几个再试");
    drop(permits);
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"echo","values":["x"],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    wait_finished(app, v["id"].as_str().unwrap()).await;

    // 参数拼装：未知工具/空额外参数等走 shell
    let (s, v) = post_json(app, "/api/run", &json!({"tool":"shell","values":["printf 'a\\nb\\n'"],"extra": "ignored-not-split", "cwd": env.home.join("work").to_string_lossy()})).await;
    assert_eq!(s, StatusCode::OK);
    // shell 模式 extra 直接拼在命令尾部：printf 'a\nb\n' ignored-not-split 会报命令不存在（ignored-not-split），但仍可看到输出
    let id = v["id"].as_str().unwrap();
    wait_finished(app, id).await;

    // allow_empty=true 允许无参数
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"ok64","values":[""],"cwd": env.home.join("work").to_string_lossy()}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    wait_finished(app, v["id"].as_str().unwrap()).await;
}

// ── 运行、输出、状态码、日志/history ────────────────────────────────────────

#[tokio::test]
async fn run_output_status_codes_history_and_export() {
    let env = setup();
    let app = &env.app;
    let cwd = env.home.join("work").to_string_lossy().into_owned();

    // echo done
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"echo","values":["hello"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = v["id"].as_str().unwrap().to_string();
    assert_eq!(v["cmdline"], "echo -u hello");
    let fin = wait_finished(app, &id).await;
    assert_eq!(fin["status"], "done");
    assert_eq!(fin["rc"], 0);
    assert!(fin["elapsed"].is_number());
    let lines: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(lines.iter().any(|l| l == "-u hello"), "lines={:?}", lines);
    assert!(
        lines.last().unwrap().contains("[退出码 0] done · 耗时"),
        "last={:?}",
        lines.last()
    );
    assert!(lines.last().unwrap().contains("s"));
    // log 磁盘文件只有进程输出，不含结束摘要
    let log = fs::read_to_string(env.state_dir.join("logs").join(format!("{}.log", id))).unwrap();
    assert_eq!(log, "-u hello\n");
    // history 记录字段齐全（Run.meta + cmdline/cwd 已包含）
    let (s, st) = get_json(app, "/api/state").await;
    assert_eq!(s, StatusCode::OK);
    let hist = st["history"].as_array().unwrap();
    assert_eq!(hist.len(), 1);
    let rec = &hist[0];
    for k in [
        "id", "tool_id", "title", "cmdline", "cwd", "status", "rc", "started", "elapsed", "lines",
    ] {
        assert!(rec.get(k).is_some(), "history 缺字段 {}", k);
    }
    assert_eq!(rec["id"], id.as_str());
    assert_eq!(rec["tool_id"], "echo");
    assert_eq!(rec["title"], "echo");
    assert_eq!(rec["cmdline"], "echo -u hello");
    assert_eq!(rec["cwd"], cwd.as_str());
    assert_eq!(rec["status"], "done");
    assert_eq!(rec["rc"], 0);
    assert_eq!(rec["lines"], 2); // hello + 结束摘要行
    let hist_file = fs::read_to_string(env.state_dir.join("history.jsonl")).unwrap();
    assert_eq!(hist_file.lines().count(), 1);
    assert_eq!(
        serde_json::from_str::<Value>(hist_file.lines().next().unwrap()).unwrap()["id"],
        id.as_str()
    );

    // export 到 ~/ctf/evidence/<tool>/<时间>_<id>.log
    let (s, v) = post_json(app, "/api/export", &json!({"id": id})).await;
    assert_eq!(s, StatusCode::OK);
    let path = v["path"].as_str().unwrap();
    let p = PathBuf::from(path);
    assert!(p.starts_with(env.home.join("ctf/evidence/echo")));
    let fname = p.file_name().unwrap().to_string_lossy().into_owned();
    assert!(fname.ends_with(&format!("_{}.log", id)));
    assert_eq!(fs::read_to_string(&p).unwrap(), "-u hello\n");

    // export：RUNS 里没有但 logs/<id>.log 存在 → slug=run
    fs::write(env.state_dir.join("logs/abcdefabcdef.log"), "old-log\n").unwrap();
    let (s, v) = post_json(app, "/api/export", &json!({"id":"abcdefabcdef"})).await;
    assert_eq!(s, StatusCode::OK);
    let p2 = PathBuf::from(v["path"].as_str().unwrap());
    assert!(p2.starts_with(env.home.join("ctf/evidence/run")));
    assert_eq!(fs::read_to_string(&p2).unwrap(), "old-log\n");
    // export 非法/不存在
    for bad in ["", "../x", "ABCDEFABCDEF", "short"] {
        let (s, v) = post_json(app, "/api/export", &json!({"id": bad})).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "bad={:?} resp={:?}", bad, v);
        assert_eq!(v["error"], "无效的 run id");
    }
    let (s, v) = post_json(app, "/api/export", &json!({"id": 12345})).await;
    assert_eq!(
        s,
        StatusCode::BAD_REQUEST,
        "数字 id 转字符串后仍非法: {:?}",
        v
    );
    let (s, v) = post_json(app, "/api/export", &json!({})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "无效的 run id");
    let (s, v) = post_json(app, "/api/export", &json!({"id":"001122334455"})).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "日志不存在");

    // ANSI 剥离 + 通用换行（\r 也分行）
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["printf '\\033[31mRED\\033[0m\\n'"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id2 = v["id"].as_str().unwrap().to_string();
    let fin = wait_finished(app, &id2).await;
    let lines2: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(lines2.iter().any(|l| l == "RED"), "lines={:?}", lines2);
    let log2 = fs::read_to_string(env.state_dir.join("logs").join(format!("{}.log", id2))).unwrap();
    assert_eq!(log2, "RED\n");

    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["printf 'a\\rb\\n'"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id3 = v["id"].as_str().unwrap().to_string();
    let fin = wait_finished(app, &id3).await;
    let lines3: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(lines3.iter().any(|l| l == "a"));
    assert!(lines3.iter().any(|l| l == "b"));
    let log3 = fs::read_to_string(env.state_dir.join("logs").join(format!("{}.log", id3))).unwrap();
    assert_eq!(log3, "a\nb\n");

    // failed (rc=3)
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["exit 3"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fin = wait_finished(app, v["id"].as_str().unwrap()).await;
    assert_eq!(fin["status"], "failed");
    assert_eq!(fin["rc"], 3);
    assert!(fin["lines"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .as_str()
        .unwrap()
        .contains("[退出码 3] failed"));

    // killed (负退出码)
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["kill -TERM $$"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fin = wait_finished(app, v["id"].as_str().unwrap()).await;
    assert_eq!(fin["status"], "killed");
    assert_eq!(fin["rc"], -15);

    // ok_codes [0, 64]: exit 64 视为 done
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"ok64","values":["exit 64"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fin = wait_finished(app, v["id"].as_str().unwrap()).await;
    assert_eq!(fin["status"], "done");
    assert_eq!(fin["rc"], 64);

    // PYTHONUNBUFFERED 与 PATH 前插 ~/.local/bin
    let cmd = "printf '%s|%s' \"$PYTHONUNBUFFERED\" \"${PATH%%:*}\"";
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":[cmd],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fin = wait_finished(app, v["id"].as_str().unwrap()).await;
    let lines_env: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let expected = format!("1|{}/.local/bin", env.home.display());
    assert!(
        lines_env.iter().any(|l| l == &expected),
        "lines={:?}",
        lines_env
    );

    // strip_proxy 工具：8 个代理变量（含配置补的 4 个）都不能传给子进程
    let cmd_strip = "printf '%s|%s|%s|%s' \"${http_proxy-unset}\" \"${https_proxy-unset}\" \"${HTTP_PROXY-unset}\" \"${HTTPS_PROXY-unset}\"";
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"strip","values":[cmd_strip],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fin = wait_finished(app, v["id"].as_str().unwrap()).await;
    let lines_strip: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(
        lines_strip.iter().any(|l| l == "unset|unset|unset|unset"),
        "lines={:?}",
        lines_strip
    );
}

// ── 停止 / stop_all ────────────────────────────────────────────────────────

#[tokio::test]
async fn stop_and_stop_all_terminate_process_group() {
    let env = setup();
    let app = &env.app;
    let cwd = env.home.join("work").to_string_lossy().into_owned();

    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":["sleep 30"],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = v["id"].as_str().unwrap().to_string();
    // POST /api/run 返回时子进程已 spawn，run 状态为 running；无需固定等待
    let (s, p) = get_json(app, &format!("/api/poll?id={}&from=0", id)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(p["status"], "running");
    // 还没退出 → stop 返回 ok
    let (s, v) = post_json(app, "/api/stop", &json!({"id": id})).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["ok"], true);
    let fin = wait_finished(app, &id).await;
    assert_ne!(fin["status"], "running");
    // 已结束再 stop → 400 没有在跑
    let (s, v) = post_json(app, "/api/stop", &json!({"id": id})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "没有在跑");
    // 未知 id
    let (s, v) = post_json(app, "/api/stop", &json!({"id":"000000000000"})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "没有在跑");

    // stop_all 同时停多个
    let mut ids = Vec::new();
    for _ in 0..2 {
        let (s, v) = post_json(
            app,
            "/api/run",
            &json!({"tool":"shell","values":["sleep 30"],"cwd": cwd}),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        ids.push(v["id"].as_str().unwrap().to_string());
    }
    let (s, v) = post_json(app, "/api/stop_all", &json!({})).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["ok"], true);
    assert!(
        v["stopped"].as_u64().unwrap() >= 2,
        "stopped={}",
        v["stopped"]
    );
    for id in ids {
        let fin = wait_finished(app, &id).await;
        assert_ne!(fin["status"], "running");
    }
}

// ── 日志裁剪 + 内存行上限（通过自定义 limits 快速验证）──────────────────────

#[tokio::test]
async fn pump_trims_log_and_drops_memory_lines() {
    let limits = Limits {
        max_log_bytes: 200,
        keep_log_bytes: 60,
        max_lines: 5,
        drop_chunk: 2,
        ..Limits::default()
    };
    let env = setup_with_limits(limits);
    let app = &env.app;
    let cwd = env.home.join("work").to_string_lossy().into_owned();

    // 日志裁剪：输出 3000+ 字节，超过 max_log_bytes 时保留尾部并按行边界切
    let cmd = "for i in $(seq 1 100); do echo \"line-$i-abcdefghijklmnopqrstuvwxyz\"; done";
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":[cmd],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = v["id"].as_str().unwrap().to_string();
    let _fin = wait_finished(app, &id).await;
    let log_path = env.state_dir.join("logs").join(format!("{}.log", id));
    let data = fs::read(&log_path).unwrap();
    assert!(
        data.starts_with(ctf_toolkit_core::runlog::TRUNC_MARK),
        "日志应以截断标记开头"
    );
    assert!(data.len() < 1000, "日志应被裁剪, len={}", data.len());
    assert!(
        data.ends_with(b"line-100-abcdefghijklmnopqrstuvwxyz\n"),
        "尾部应保留最后一行: {:?}",
        String::from_utf8_lossy(&data)
    );
    assert!(!data.windows(9).any(|w| w == b"line-1-ab")); // 前部已丢

    // 内存行上限：max_lines=5 drop_chunk=2
    let cmd2 = "for i in 1 2 3 4 5 6 7 8 9 10; do echo l$i; done";
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":[cmd2],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id2 = v["id"].as_str().unwrap().to_string();
    let fin = wait_finished(app, &id2).await;
    let lines: Vec<String> = fin["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(lines.len(), 5, "lines={:?}", lines);
    assert_eq!(
        &lines[..4],
        &[
            "l7".to_string(),
            "l8".to_string(),
            "l9".to_string(),
            "l10".to_string()
        ]
    );
    assert!(lines[4].contains("[退出码 0] done"));
    // next = dropped(6) + len(5) = 11
    let (s, p) = get_json(app, &format!("/api/poll?id={}&from=0", id2)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(p["next"], 11);
    let (s, p) = get_json(app, &format!("/api/poll?id={}&from=7", id2)).await;
    assert_eq!(s, StatusCode::OK);
    let got: Vec<String> = p["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(got.len(), 4);
    assert_eq!(got[0], "l8");
}

// ── 旧数据回放（旧 Python 写的 history.jsonl + logs）──────────────────────

#[tokio::test]
async fn old_state_data_is_replayed_by_new_backend() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    let home = dir.path().join("home");
    let state_dir = dir.path().join("state");
    fs::create_dir_all(root.join("web")).unwrap();
    fs::create_dir_all(state_dir.join("logs")).unwrap();
    fs::write(root.join("tools.toml"), "[app]\ntitle='Old Root'\n").unwrap();
    fs::write(
        state_dir.join("history.jsonl"),
        "{\"id\": \"0123456789ab\", \"tool_id\": \"curl\", \"title\": \"curl\", \"cmdline\": \"curl -s http://old\", \"cwd\": \"/tmp\", \"status\": \"done\", \"rc\": 0, \"started\": 1700000000.0, \"elapsed\": 0.4, \"lines\": 3}\n",
    )
    .unwrap();
    fs::write(
        state_dir.join("logs/0123456789ab.log"),
        "old line 1\r\nold line 2\r\n",
    )
    .unwrap();
    let paths = Paths::custom(root.clone(), home, state_dir.clone());
    let app = AppState::bootstrap(paths, Limits::default()).unwrap();
    app.set_port(1);
    let (s, st) = get_json(&app, "/api/state").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(st["history"][0]["id"], "0123456789ab");
    assert_eq!(st["history"][0]["cmdline"], "curl -s http://old");
    let (s, rep) = get_json(&app, "/api/replay?id=0123456789ab").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(rep["lines"], json!(["old line 1", "old line 2"]));
    assert_eq!(rep["next"], 2);
    assert_eq!(rep["status"], "done");
}

// ── Shutdown：terminate_runs 对忽略 SIGTERM 的工具兜底 SIGKILL ──────────────

#[tokio::test]
async fn terminate_runs_kills_sigterm_ignorer() {
    let env = setup();
    let app = &env.app;
    let cwd = env.home.join("work").to_string_lossy().into_owned();
    // bash 忽略 TERM 并在循环里持续运行；只有 SIGKILL 能杀掉。
    // 用 ready 标记文件同步：trap 安装完成后才写文件，避免固定 sleep 赌启动时序。
    let ready = env.home.join("sigterm_ignorer_ready");
    let cmd = format!(
        "trap '' TERM; : > {}; while :; do sleep 1; done",
        shell_quote(&ready.to_string_lossy())
    );
    let (s, v) = post_json(
        app,
        "/api/run",
        &json!({"tool":"shell","values":[cmd],"cwd": cwd}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id = v["id"].as_str().unwrap().to_string();
    let wait_start = std::time::Instant::now();
    while !ready.exists() {
        assert!(
            wait_start.elapsed() < Duration::from_secs(5),
            "bash 未在 5s 内安装 trap（ready 标记 {} 未出现）",
            ready.display()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let run = env.app.runs.lock().unwrap().get(&id).cloned().unwrap();
    let pid = run.pid();
    assert!(run.is_running());
    let t0 = std::time::Instant::now();
    terminate_runs(app, 0.3);
    let elapsed = t0.elapsed();
    assert!(
        elapsed >= Duration::from_millis(250),
        "应等待宽限期后 KILL，elapsed={:?}",
        elapsed
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "清理不能拖太久，elapsed={:?}",
        elapsed
    );
    assert_ne!(
        run.status().as_str(),
        "running",
        "忽略 SIGTERM 的工具必须被 SIGKILL"
    );
    // 进程已被 wait 回收（kill(pid,0) 返回 ESRCH）
    let alive = unsafe { libc::kill(pid, 0) };
    assert_eq!(alive, -1, "进程 {} 应已被回收", pid);
}
