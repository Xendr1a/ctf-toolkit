//! wordlists/*.txt 扫描与 (mtime, size) 签名缓存。
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::util::mtime_ns;

type Sig = Vec<(String, i128, u64)>;

#[derive(Default)]
pub struct WordlistCache {
    sig: Option<Sig>,
    items: Vec<Value>,
}

fn count_lines(path: &Path) -> u64 {
    let mut f = match File::open(path) {
        Ok(f) => f,
        Err(_) => return 0,
    };
    let mut buf = [0u8; 64 * 1024];
    let mut newlines: u64 = 0;
    let mut total: u64 = 0;
    let mut last: u8 = 0;
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                total += n as u64;
                last = buf[n - 1];
                newlines += buf[..n].iter().filter(|&&b| b == b'\n').count() as u64;
            }
            Err(_) => return 0,
        }
    }
    if total > 0 && last != b'\n' {
        newlines += 1;
    }
    newlines
}

pub fn wordlists(root: &Path, cache: &Mutex<WordlistCache>) -> Vec<Value> {
    let d = root.join("wordlists");
    if !d.is_dir() {
        return Vec::new();
    }
    let cached_items = || -> Vec<Value> {
        cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .items
            .clone()
    };
    let rd = match fs::read_dir(&d) {
        Ok(rd) => rd,
        Err(_) => return cached_items(),
    };
    let mut entries: Vec<(String, std::path::PathBuf, i128, u64)> = Vec::new();
    for ent in rd {
        let ent = match ent {
            Ok(e) => e,
            Err(_) => return cached_items(),
        };
        let name = ent.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".txt") {
            continue;
        }
        let p = ent.path();
        let meta = match fs::metadata(&p) {
            Ok(m) => m,
            Err(_) => return cached_items(),
        };
        entries.push((name, p, mtime_ns(&meta), meta.len()));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let sig: Sig = entries
        .iter()
        .map(|(n, _, m, s)| (n.clone(), *m, *s))
        .collect();
    {
        let g = cache.lock().unwrap_or_else(|e| e.into_inner());
        if g.sig.as_ref() == Some(&sig) {
            return g.items.clone();
        }
    }
    let mut out = Vec::new();
    for (name, path, _, _) in &entries {
        let n = count_lines(path);
        out.push(json!({
            "path": format!("wordlists/{}", name),
            "label": format!("{}（{} 行）", name, n),
        }));
    }
    let mut g = cache.lock().unwrap_or_else(|e| e.into_inner());
    g.sig = Some(sig);
    g.items = out.clone();
    out
}
