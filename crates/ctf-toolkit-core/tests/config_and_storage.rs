//! 配置注册表、热重载、wordlists 缓存、日志 trim/tail、history 读写与状态清理测试。
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use ctf_toolkit_core::config::{cfg_tools, load_config, ConfigStore, CATEGORIES};
use ctf_toolkit_core::history::{HistoryStore, HISTORY_KEEP};
use ctf_toolkit_core::paths::Paths;
use ctf_toolkit_core::runlog::{tail_lines, trim_log_file, TRUNC_MARK};
use ctf_toolkit_core::runner::Limits;
use ctf_toolkit_core::state::AppState;
use ctf_toolkit_core::wordlists::{wordlists, WordlistCache};
use serde_json::{json, Value};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .canonicalize()
        .unwrap()
}

// ── ConfigTest ────────────────────────────────────────────────────────────

#[test]
fn test_registry_loads_and_ids_unique() {
    let root = repo_root();
    let cfg = load_config(&root).expect("加载真实 tools.toml");
    let tools = cfg_tools(&cfg);
    assert_eq!(tools.len(), 29, "工具数量应为 29");
    let mut ids = std::collections::HashSet::new();
    for t in tools {
        let id = t.get("id").and_then(Value::as_str).expect("id");
        assert!(ids.insert(id.to_string()), "工具 id 重复: {}", id);
        assert!(t.get("mode").is_some());
        assert!(t.get("icon").is_some());
        assert!(t.get("view").is_some());
        assert!(t.get("presets").is_some());
        assert!(t.get("notes").is_some());
        assert!(t.get("cmd").is_some());
        let fields = t.get("fields").and_then(Value::as_array).expect("fields");
        let view = t.get("view").and_then(Value::as_str).unwrap_or("form");
        if view == "iframe" {
            continue;
        }
        let cmd = t.get("cmd").and_then(Value::as_array).unwrap();
        assert!(!cmd.is_empty(), "{} 没有 cmd", id);
        let cat = t.get("category").and_then(Value::as_str).unwrap();
        assert!(
            CATEGORIES.iter().any(|(c, _)| *c == cat),
            "{} 分类未知: {}",
            id,
            cat
        );
        let tgt_count = fields
            .iter()
            .filter(|f| {
                f.get("tgt")
                    .map(serde_json::Value::is_boolean)
                    .unwrap_or(false)
                    && f["tgt"] == json!(true)
            })
            .count();
        assert!(tgt_count <= 1, "{} 标了多个 tgt 字段", id);
        for f in fields {
            assert!(f.get("flag").is_some());
            assert!(f.get("kind").is_some());
            assert!(f.get("label").is_some());
            assert!(f.get("ph").is_some());
            assert!(f.get("hint").is_some());
            assert!(f.get("default").is_some());
            assert!(f.get("options").is_some());
            assert!(f.get("repeat").is_some());
            assert!(f.get("req").is_some());
        }
    }
    // 四个分类都在
    let cfg_cats = cfg.get("app").unwrap();
    assert!(cfg_cats.is_object());
    assert_eq!(CATEGORIES.len(), 4);
}

#[test]
fn test_config_defaults_and_fields_php_removed() {
    let dir = tempfile::tempdir().unwrap();
    let toml_text = r#"
[app]
title = "T"
[[tool]]
id = "a"
name = "A"
category = "recon"
desc = "d"
fields_php = "legacy"
fields = [
  { flag = "", kind = "select" },
  { flag = "-x" },
  { label = "手填", flag = "" },
]
"#;
    fs::write(dir.path().join("tools.toml"), toml_text).unwrap();
    let cfg = load_config(dir.path()).unwrap();
    let t = &cfg_tools(&cfg)[0];
    assert_eq!(t["mode"], "argv");
    assert_eq!(t["icon"], "•");
    assert_eq!(t["view"], "form");
    assert_eq!(t["presets"], json!([]));
    assert_eq!(t["notes"], "");
    assert_eq!(t["cmd"], json!([]));
    assert!(t.get("fields_php").is_none());
    let fields = t["fields"].as_array().unwrap();
    assert_eq!(fields[0]["flag"], "");
    assert_eq!(fields[0]["kind"], "select");
    assert_eq!(fields[0]["label"], "参数");
    assert_eq!(fields[0]["ph"], "");
    assert_eq!(fields[0]["hint"], "");
    assert_eq!(fields[0]["default"], "");
    assert_eq!(fields[0]["options"], json!([]));
    assert_eq!(fields[0]["repeat"], false);
    assert_eq!(fields[0]["req"], false);
    assert_eq!(fields[1]["kind"], "text");
    assert_eq!(fields[1]["label"], "-x");
    assert_eq!(fields[2]["label"], "手填");
}

#[test]
fn test_hot_reload_by_mtime_and_bad_config_keeps_old() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("tools.toml");
    let mk = |title: &str, id: &str| {
        format!(
            "[app]\ntitle = \"{}\"\n[[tool]]\nid = \"{}\"\nname = \"{}\"\ncategory = \"recon\"\ndesc = \"\"\ncmd = [\"echo\"]\nfields = []\n",
            title, id, id
        )
    };
    fs::write(&p, mk("one", "a")).unwrap();
    let store = ConfigStore::load(dir.path()).unwrap();
    assert_eq!(cfg_tools(&store.current())[0]["id"], "a");
    // 写新配置并推进 mtime
    fs::write(&p, mk("two", "b")).unwrap();
    let t0 = SystemTime::now() + Duration::from_secs(2);
    let f = fs::OpenOptions::new().write(true).open(&p).unwrap();
    f.set_modified(t0).unwrap();
    drop(f);
    let cfg = store.reload(dir.path());
    assert_eq!(cfg["app"]["title"], "two");
    assert_eq!(cfg_tools(&cfg)[0]["id"], "b");
    // 写坏配置：保留旧配置
    fs::write(&p, "[app\nbroken = ").unwrap();
    let t1 = SystemTime::now() + Duration::from_secs(4);
    let f = fs::OpenOptions::new().write(true).open(&p).unwrap();
    f.set_modified(t1).unwrap();
    drop(f);
    let cfg2 = store.reload(dir.path());
    assert_eq!(cfg2["app"]["title"], "two");
    assert_eq!(cfg_tools(&cfg2)[0]["id"], "b");
    // 配置恢复后热重载继续生效
    fs::write(&p, mk("three", "c")).unwrap();
    let t2 = SystemTime::now() + Duration::from_secs(6);
    let f = fs::OpenOptions::new().write(true).open(&p).unwrap();
    f.set_modified(t2).unwrap();
    drop(f);
    let cfg3 = store.reload(dir.path());
    assert_eq!(cfg3["app"]["title"], "three");
    assert_eq!(cfg_tools(&cfg3)[0]["id"], "c");
}

// ── WordlistCacheTest ─────────────────────────────────────────────────────

#[test]
fn test_wordlist_cache_refreshes_after_content_edit() {
    let dir = tempfile::tempdir().unwrap();
    let wd = dir.path().join("wordlists");
    fs::create_dir(&wd).unwrap();
    let f = wd.join("mini.txt");
    fs::write(&f, "a\nb\n").unwrap();
    let cache = Mutex::new(WordlistCache::default());
    let list = wordlists(dir.path(), &cache);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["path"], "wordlists/mini.txt");
    assert!(list[0]["label"].as_str().unwrap().contains("2 行"));
    // 只改内容并推进 mtime：缓存必须失效
    fs::write(&f, "a\nb\nc\n").unwrap();
    let fh = fs::OpenOptions::new().write(true).open(&f).unwrap();
    fh.set_modified(SystemTime::now() + Duration::from_secs(1))
        .unwrap();
    drop(fh);
    let list2 = wordlists(dir.path(), &cache);
    assert!(list2[0]["label"].as_str().unwrap().contains("3 行"));
    // 没换行结尾的文件也算一行
    fs::write(&f, "a\nb\nc").unwrap();
    let fh = fs::OpenOptions::new().write(true).open(&f).unwrap();
    fh.set_modified(SystemTime::now() + Duration::from_secs(2))
        .unwrap();
    drop(fh);
    let list3 = wordlists(dir.path(), &cache);
    assert!(list3[0]["label"].as_str().unwrap().contains("3 行"));
    // 目录不存在 -> []
    assert!(wordlists(&dir.path().join("nope"), &cache).is_empty());
}

#[test]
fn test_wordlist_sort_and_only_txt() {
    let dir = tempfile::tempdir().unwrap();
    let wd = dir.path().join("wordlists");
    fs::create_dir(&wd).unwrap();
    fs::write(wd.join("b.txt"), "1\n").unwrap();
    fs::write(wd.join("a.txt"), "1\n2\n").unwrap();
    fs::write(wd.join("ignore.md"), "x\n").unwrap();
    fs::create_dir(wd.join("dir.txt")).unwrap();
    let cache = Mutex::new(WordlistCache::default());
    let list = wordlists(dir.path(), &cache);
    let paths: Vec<&str> = list.iter().map(|v| v["path"].as_str().unwrap()).collect();
    assert_eq!(
        paths,
        vec!["wordlists/a.txt", "wordlists/b.txt", "wordlists/dir.txt"]
    );
    assert!(list[2]["label"].as_str().unwrap().contains("0 行"));
}

// ── LogSizeTest ───────────────────────────────────────────────────────────

#[test]
fn test_trim_log_file_keeps_tail() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("run.log");
    fs::write(&p, b"a\nb\nc\nd\ne\n").unwrap();
    trim_log_file(&p, 5, 4);
    let data = fs::read(&p).unwrap();
    assert!(data.starts_with(TRUNC_MARK));
    let tail = &data[TRUNC_MARK.len()..];
    assert_eq!(tail, b"e\n");
}

#[test]
fn test_trim_log_file_noop_under_limit() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("run.log");
    fs::write(&p, b"short\n").unwrap();
    trim_log_file(&p, 1024, 16);
    assert_eq!(fs::read(&p).unwrap(), b"short\n");
}

#[test]
fn test_trim_log_file_no_newline_in_tail() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("run.log");
    fs::write(&p, b"0123456789").unwrap();
    trim_log_file(&p, 4, 5); // tail 从偏移 5 开始："56789"，无换行 -> 整段保留
    let data = fs::read(&p).unwrap();
    assert_eq!(&data[TRUNC_MARK.len()..], b"56789");
}

#[test]
fn test_tail_lines_bounds_read() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("run.log");
    fs::write(&p, b"a\nb\nc\n").unwrap();
    assert_eq!(tail_lines(&p, 4, 10).unwrap(), vec!["c"]);
    assert_eq!(tail_lines(&p, 100, 10).unwrap(), vec!["a", "b", "c"]);
    assert_eq!(tail_lines(&p, 100, 1).unwrap(), vec!["c"]);
    // 从中间截断丢掉半行
    fs::write(&p, b"first\nsecond\nthird\n").unwrap();
    assert_eq!(tail_lines(&p, 10, 10).unwrap(), vec!["third"]);
    // Python splitlines 语义（\r 也分行）
    fs::write(&p, b"a\rb\x0bc\r\n").unwrap();
    assert_eq!(tail_lines(&p, 1000, 10).unwrap(), vec!["a", "b", "c"]);
}

// ── History 行为 ──────────────────────────────────────────────────────────

fn hist_record(i: usize) -> Value {
    json!({
        "id": format!("{:012x}", i),
        "tool_id": "shell",
        "title": "自由命令",
        "cmdline": "echo hi",
        "cwd": "/tmp",
        "status": "done",
        "rc": 0,
        "started": 1000.5,
        "elapsed": 0.1,
        "lines": 2,
    })
}

#[test]
fn test_history_append_trim_and_rewrite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.jsonl");
    let mut h = HistoryStore::load(path.clone());
    for i in 1..=310 {
        h.append(hist_record(i));
    }
    assert_eq!(h.records.len(), HISTORY_KEEP);
    assert_eq!(h.records[0]["id"], format!("{:012x}", 11));
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(
        text.lines().count(),
        310,
        "50 次重写前的 append 都写入了文件"
    );
    // 再 append 40 次到 350：第 350 次触发 rewrite，文件只剩最近 300 条
    for i in 311..=350 {
        h.append(hist_record(i));
    }
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 300);
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(first["id"], format!("{:012x}", 51));
    // 重新加载保留旧记录
    let h2 = HistoryStore::load(path.clone());
    assert_eq!(h2.records.len(), 300);
    assert_eq!(h2.records.last().unwrap()["id"], format!("{:012x}", 350));
}

#[test]
fn test_history_load_old_data_with_bad_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.jsonl");
    // 旧 Python ensure_ascii=False 带空格格式 + 中文 + 损坏行
    let old = "{\"id\": \"0123456789ab\", \"tool_id\": \"curl\", \"cmdline\": \"curl -s 'http://x'\", \"elapsed\": 1.2, \"rc\": 0}\nnot json\n{\"id\": \"abcdef012345\", \"中文\": \"值\"}\n";
    fs::write(&path, old).unwrap();
    let h = HistoryStore::load(path);
    assert_eq!(h.records.len(), 2);
    assert_eq!(h.records[0]["id"], "0123456789ab");
    assert_eq!(h.records[1]["中文"], "值");
}

#[test]
fn test_prune_state_logs_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    let home = dir.path().join("home");
    let state = dir.path().join("state");
    fs::create_dir_all(root.join("web")).unwrap();
    fs::write(root.join("tools.toml"), "[app]\ntitle='t'\n").unwrap();
    fs::create_dir_all(state.join("logs")).unwrap();
    // 210 个日志，mtime 递增；前 10 个最旧应被删
    for i in 0..210usize {
        let p = state.join("logs").join(format!("{:012x}.log", i));
        fs::write(&p, format!("line {}\n", i)).unwrap();
        let fh = fs::OpenOptions::new().write(true).open(&p).unwrap();
        fh.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + i as u64))
            .unwrap();
    }
    let hist_path = state.join("history.jsonl");
    let mut lines = String::new();
    for i in 0..410 {
        lines.push_str(&serde_json::to_string(&hist_record(i)).unwrap());
        lines.push('\n');
    }
    fs::write(&hist_path, lines).unwrap();
    let paths = Paths::custom(root, home, state.clone());
    let st = AppState::bootstrap(paths, Limits::default()).unwrap();
    let mut logs: Vec<String> = fs::read_dir(state.join("logs"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    logs.sort();
    assert_eq!(logs.len(), 200);
    assert!(!logs.iter().any(|l| l == "000000000000.log"));
    assert!(logs.contains(&format!("{:012x}.log", 209)));
    let h = st.history.lock().unwrap();
    assert_eq!(h.records.len(), 300);
    let file_lines = fs::read_to_string(&hist_path).unwrap().lines().count();
    assert_eq!(file_lines, 300);
}
