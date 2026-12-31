//! 进程内共享状态：路径、配置、运行表、历史、并发信号量与运行上限。
use std::collections::HashMap;
use std::fs;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};

use regex::Regex;
use tokio::sync::Semaphore;

use crate::config::ConfigStore;
use crate::history::HistoryStore;
use crate::paths::Paths;
use crate::runner::{Limits, Run};
use crate::util::now_epoch;
use crate::wordlists::WordlistCache;

pub const ANSI_PATTERN: &str = r"\x1b\[[0-9;?]*[a-zA-Z]|\x1b\][^\x07]*\x07";

pub struct AppState {
    pub paths: Paths,
    pub config: ConfigStore,
    pub wordlists: Mutex<WordlistCache>,
    pub runs: Mutex<HashMap<String, Arc<Run>>>,
    pub history: Mutex<HistoryStore>,
    pub slots: Arc<Semaphore>,
    pub limits: Limits,
    pub started: f64,
    pub port: AtomicU16,
    pub ansi_re: Regex,
}

impl AppState {
    /// 对应旧 toolkit.py 启动：建日志目录 → 载配置 → 载历史 → prune_state。
    pub fn bootstrap(paths: Paths, limits: Limits) -> Result<Arc<AppState>, String> {
        fs::create_dir_all(&paths.logs).map_err(|e| {
            format!(
                "无法创建状态目录 {}: {}",
                paths.logs.display(),
                crate::util::py_os_error(&e, Some(&paths.logs))
            )
        })?;
        let config = ConfigStore::load(&paths.root)?;
        let history = HistoryStore::load(paths.history_file());
        let slots = Arc::new(Semaphore::new(limits.max_concurrent.max(1)));
        let ansi_re = Regex::new(ANSI_PATTERN).expect("ANSI 正则必须合法");
        let started = now_epoch();
        let state = Arc::new(AppState {
            paths,
            config,
            wordlists: Mutex::new(WordlistCache::default()),
            runs: Mutex::new(HashMap::new()),
            history: Mutex::new(history),
            slots,
            limits,
            started,
            port: AtomicU16::new(0),
            ansi_re,
        });
        state.prune_state();
        Ok(state)
    }

    pub fn set_port(&self, port: u16) {
        self.port.store(port, Ordering::SeqCst);
    }

    pub fn port(&self) -> u16 {
        self.port.load(Ordering::SeqCst)
    }

    /// 清理历史日志（保留最近 keep_logs 个）与 history.jsonl（>400 裁到 300）。
    pub fn prune_state(&self) {
        let logs_dir = &self.paths.logs;
        let mut entries: Vec<(i128, std::path::PathBuf)> = Vec::new();
        if let Ok(rd) = fs::read_dir(logs_dir) {
            for ent in rd.flatten() {
                let name = ent.file_name().to_string_lossy().into_owned();
                if !name.ends_with(".log") {
                    continue;
                }
                let p = ent.path();
                if let Ok(meta) = fs::metadata(&p) {
                    let ns = crate::util::mtime_ns(&meta);
                    entries.push((ns, p));
                }
            }
        }
        entries.sort_by_key(|a| std::cmp::Reverse(a.0));
        let keep = self.limits.keep_logs;
        for (_, p) in entries.into_iter().skip(keep) {
            let _ = fs::remove_file(&p);
        }
        let mut hist = self.history.lock().unwrap_or_else(|e| e.into_inner());
        hist.prune_if_needed();
    }
}
