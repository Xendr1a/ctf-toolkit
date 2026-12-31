//! history.jsonl 读写（保留 300 / 裁剪 400 / 每 50 次 append 重写）。
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use serde_json::Value;

use crate::util::py_splitlines;

pub const HISTORY_KEEP: usize = 300;
pub const HISTORY_PRUNE_OVER: usize = 400;

pub struct HistoryStore {
    pub records: Vec<Value>,
    pub appends: u64,
    pub path: PathBuf,
}

impl HistoryStore {
    pub fn load(path: PathBuf) -> Self {
        let mut records = Vec::new();
        if let Ok(bytes) = fs::read(&path) {
            let text = String::from_utf8_lossy(&bytes);
            for line in py_splitlines(&text) {
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    records.push(v);
                }
            }
        }
        HistoryStore {
            records,
            appends: 0,
            path,
        }
    }

    pub fn rewrite(&self) {
        let mut buf = String::new();
        for r in &self.records {
            if let Ok(line) = serde_json::to_string(r) {
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        let _ = fs::write(&self.path, buf);
    }

    pub fn append(&mut self, rec: Value) {
        let line = serde_json::to_string(&rec).unwrap_or_else(|_| "null".to_string());
        self.records.push(rec);
        if self.records.len() > HISTORY_KEEP {
            let cut = self.records.len() - HISTORY_KEEP;
            self.records.drain(..cut);
        }
        self.appends += 1;
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = f.write_all(line.as_bytes());
            let _ = f.write_all(b"\n");
        }
        if self.appends % 50 == 0 {
            self.rewrite();
        }
    }

    pub fn prune_if_needed(&mut self) {
        if self.records.len() > HISTORY_PRUNE_OVER {
            let cut = self.records.len() - HISTORY_KEEP;
            self.records.drain(..cut);
            self.rewrite();
        }
    }
}
