//! 题目脚手架 CLI 测试：生成树、参数解析/错误文案、compose 探测与假 docker 冒烟。
use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ctf_toolkit_core::challenge::cli_in;
use serde_json::Value;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .canonicalize()
        .unwrap()
}

fn env_map(home: &Path, path: &str) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars_os()
        .filter_map(|(k, v)| match (k.into_string(), v.into_string()) {
            (Ok(k), Ok(v)) => Some((k, v)),
            _ => None,
        })
        .collect();
    env.insert("HOME".into(), home.to_string_lossy().into_owned());
    env.insert("PATH".into(), path.to_string());
    env.remove("FLAG");
    env
}

fn run_cli(
    argv: &[String],
    root: &Path,
    cwd: &Path,
    env: &HashMap<String, String>,
) -> (i32, String, String) {
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let code = cli_in(argv, root, cwd, env, &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

// ── 5 个分类生成树与输出 ────────────────────────────────────────────────────

#[test]
fn new_challenge_all_categories_byte_structure() {
    let root = repo_root();
    let dir = tempfile::tempdir().unwrap();
    let cwd = dir.path().join("work");
    let home = dir.path().join("home");
    fs::create_dir_all(&cwd).unwrap();
    fs::create_dir_all(&home).unwrap();
    let env = env_map(&home, "/usr/bin:/bin");

    struct CatCase {
        cat: &'static str,
        name: &'static str,
        title: &'static str,
        port: u32,
        image: &'static str,
        files: Vec<&'static str>,
        src_exec: Vec<&'static str>,
    }
    let cases = vec![
        CatCase {
            cat: "pwn",
            name: "demo_pwn",
            title: "Pwn",
            port: 31337,
            image: "ctf-demo-pwn:latest",
            files: vec![
                ".dockerignore",
                ".gitignore",
                "README.md",
                "challenge.json",
                "docker-compose.yml",
                "flag.txt.example",
                "Dockerfile",
                "src/chall.c",
            ],
            src_exec: vec![],
        },
        CatCase {
            cat: "web",
            name: "demo-web",
            title: "Web",
            port: 8080,
            image: "ctf-demo-web:latest",
            files: vec![
                ".dockerignore",
                ".gitignore",
                "README.md",
                "challenge.json",
                "docker-compose.yml",
                "flag.txt.example",
                "Dockerfile",
                "src/app.py",
            ],
            src_exec: vec!["src/app.py"],
        },
        CatCase {
            cat: "crypto",
            name: "demo-crypto",
            title: "Crypto",
            port: 31337,
            image: "ctf-demo-crypto:latest",
            files: vec![
                ".dockerignore",
                ".gitignore",
                "README.md",
                "challenge.json",
                "docker-compose.yml",
                "flag.txt.example",
                "Dockerfile",
                "src/server.py",
            ],
            src_exec: vec!["src/server.py"],
        },
        CatCase {
            cat: "misc",
            name: "demo-misc",
            title: "Misc",
            port: 31337,
            image: "ctf-demo-misc:latest",
            files: vec![
                ".dockerignore",
                ".gitignore",
                "README.md",
                "challenge.json",
                "docker-compose.yml",
                "flag.txt.example",
                "Dockerfile",
                "src/server.py",
            ],
            src_exec: vec!["src/server.py"],
        },
        CatCase {
            cat: "reverse",
            name: "demo-reverse",
            title: "Reverse",
            port: 8080,
            image: "ctf-demo-reverse:latest",
            files: vec![
                ".dockerignore",
                ".gitignore",
                "README.md",
                "challenge.json",
                "docker-compose.yml",
                "flag.txt.example",
                "Dockerfile",
                "Makefile",
                "src/chall.c",
                "src/server.py",
            ],
            src_exec: vec!["src/server.py"],
        },
    ];

    for c in cases {
        let dest_rel = format!("out/{}", c.cat);
        let argv = args(&["new-challenge", c.name, "--cat", c.cat, "--dest", &dest_rel]);
        let (code, out, err) = run_cli(&argv, &root, &cwd, &env);
        assert_eq!(code, 0, "cat={} err={}", c.cat, err);
        assert_eq!(err, "");
        let target = cwd.join(&dest_rel);
        let mut expected_out = format!("已生成 {} 题目 {}\n", c.title, c.name);
        expected_out.push_str(&format!("  目录: {}\n", target.display()));
        for f in &c.files {
            expected_out.push_str(&format!("  {}\n", f));
        }
        expected_out.push('\n');
        expected_out.push_str("下一步:\n");
        expected_out.push_str(&format!("  cd {}\n", target.display()));
        expected_out.push_str(
            "  cp flag.txt.example flag.txt   # 改成真 flag；flag.txt 已被 .gitignore 忽略\n",
        );
        expected_out.push_str("  toolkit test-challenge .\n");
        assert_eq!(out, expected_out, "cat={}", c.cat);

        // 文件清单与内容无残留占位符
        let mut actual_files = Vec::new();
        fn walk(base: &Path, cur: &Path, out: &mut Vec<String>) {
            for ent in fs::read_dir(cur).unwrap() {
                let p = ent.unwrap().path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    out.push(p.strip_prefix(base).unwrap().to_string_lossy().into_owned());
                }
            }
        }
        walk(&target, &target, &mut actual_files);
        actual_files.sort();
        let mut expected_files: Vec<String> = c.files.iter().map(|s| s.to_string()).collect();
        expected_files.sort();
        assert_eq!(actual_files, expected_files, "cat={}", c.cat);
        for f in &c.files {
            let p = target.join(f);
            let text = fs::read_to_string(&p).unwrap();
            assert!(!text.contains("{{"), "{} 仍有占位符: {}", f, c.cat);
        }
        // challenge.json 字段
        let cj: Value =
            serde_json::from_str(&fs::read_to_string(target.join("challenge.json")).unwrap())
                .unwrap();
        assert_eq!(cj["title"], c.name);
        assert_eq!(cj["category"], c.title);
        assert_eq!(cj["containerImage"], c.image);
        assert_eq!(cj["type"], "DynamicContainer");
        assert_eq!(cj["flag"], "flag{change_me}");
        assert!(cj["content"]
            .as_str()
            .unwrap()
            .contains(&format!("{}：{} 题目骨架", c.name, c.title)));
        assert_eq!(cj["exposePort"], c.port);
        let expected_file_name = if c.cat == "reverse" { "chall" } else { "" };
        assert_eq!(cj["fileName"], expected_file_name);
        let expected_attach = if c.cat == "reverse" {
            serde_json::json!(["dist/chall"])
        } else {
            serde_json::json!([])
        };
        assert_eq!(cj["attachments"], expected_attach);
        // 权限：模板里的可执行脚本保持可执行，其余普通文件
        for f in &c.files {
            let mode = fs::metadata(target.join(f)).unwrap().permissions().mode() & 0o777;
            if c.src_exec.contains(f) {
                assert_eq!(mode, 0o755, "{} {} mode={:o}", c.cat, f, mode);
            } else {
                assert_eq!(
                    mode & 0o111,
                    0,
                    "{} {} 不应可执行 mode={:o}",
                    c.cat,
                    f,
                    mode
                );
            }
        }
        // 生成目录 0700（mkdtemp + rename）
        let dirmode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        assert_eq!(dirmode, 0o700, "cat={} mode={:o}", c.cat, dirmode);
    }
}

#[test]
fn new_challenge_renders_expected_values() {
    // README / Dockerfile / compose / reverse server 的关键渲染结果
    let root = repo_root();
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let env = env_map(&home, "/usr/bin:/bin");
    let (code, _, err) = run_cli(
        &args(&[
            "new-challenge",
            "my_task",
            "--cat",
            "reverse",
            "--dest",
            "rev",
        ]),
        &root,
        dir.path(),
        &env,
    );
    assert_eq!(code, 0, "{}", err);
    let t = dir.path().join("rev");
    let readme = fs::read_to_string(t.join("README.md")).unwrap();
    assert!(readme.contains("# my_task"));
    assert!(readme.contains("Reverse（`reverse`）"));
    assert!(readme.contains("`8080`"));
    assert!(readme.contains("`dist/chall`（先在本机跑 `make`）"));
    assert!(readme.contains("curl -O http://127.0.0.1:8080/chall"));
    let compose = fs::read_to_string(t.join("docker-compose.yml")).unwrap();
    assert!(compose.contains("image: ctf-my-task:latest"));
    assert!(compose.contains("127.0.0.1:${HOST_PORT:-8080}:8080"));
    let server = fs::read_to_string(t.join("src/server.py")).unwrap();
    assert!(server.contains("PASSWORD = \"my_task-r3v\""));
    assert!(server.contains("PORT = 8080"));
    // 带 ~ 的 dest 按 HOME 展开
    let (code, out, err) = run_cli(
        &args(&[
            "new-challenge",
            "homeq",
            "--cat",
            "pwn",
            "--dest",
            "~/homeq",
        ]),
        &root,
        dir.path(),
        &env,
    );
    assert_eq!(code, 0, "{}", err);
    assert!(home.join("homeq/challenge.json").is_file());
    assert!(out.contains(&format!("目录: {}", home.join("homeq").display())));
}

// ── 参数解析 / 帮助文案 / 错误文案 ──────────────────────────────────────────

const NEW_USAGE: &str = "usage: toolkit new-challenge [-h] --cat {pwn,web,crypto,misc,reverse}\n                             [--dest DEST]\n                             name\n";
const NEW_HELP: &str = "usage: toolkit new-challenge [-h] --cat {pwn,web,crypto,misc,reverse}\n                             [--dest DEST]\n                             name\n\n生成可本地起、可上传 GZCTF 的题目工程\n\npositional arguments:\n  name                  题目名（目录名/镜像名，字母数字_-）\n\noptions:\n  -h, --help            show this help message and exit\n  --cat {pwn,web,crypto,misc,reverse}\n                        题目分类\n  --dest DEST           生成目录（默认 ./<name>）\n";
const TEST_USAGE: &str = "usage: toolkit test-challenge [-h] [--timeout TIMEOUT] dir\n";
const TEST_HELP: &str = "usage: toolkit test-challenge [-h] [--timeout TIMEOUT] dir\n\ncompose up → 探活端口 → 无条件 teardown\n\npositional arguments:\n  dir                题目工程目录（含 docker-compose.yml / challenge.json）\n\noptions:\n  -h, --help         show this help message and exit\n  --timeout TIMEOUT  构建+启动+探活总超时秒数（默认 300）\n";
const TOP_USAGE: &str = "用法:\n  toolkit new-challenge <name> --cat pwn|web|crypto|misc|reverse [--dest DIR]\n  toolkit test-challenge <dir> [--timeout 300]\n";

#[test]
fn cli_help_and_parse_errors_byte_equal() {
    let root = repo_root();
    let dir = tempfile::tempdir().unwrap();
    let env = env_map(dir.path(), "/usr/bin:/bin");
    let run = |a: &[&str]| run_cli(&args(a), &root, dir.path(), &env);

    assert_eq!(run(&[]), (2, TOP_USAGE.to_string(), "".to_string()));
    assert_eq!(run(&["-h"]), (0, TOP_USAGE.to_string(), "".to_string()));
    assert_eq!(run(&["--help"]), (0, TOP_USAGE.to_string(), "".to_string()));
    assert_eq!(
        run(&["bogus"]),
        (2, "".to_string(), "未知子命令: bogus\n".to_string())
    );
    assert_eq!(
        run(&["new-challenge", "-h"]),
        (0, NEW_HELP.to_string(), "".to_string())
    );
    assert_eq!(
        run(&["new-challenge", "--cat", "pwn", "-h"]),
        (0, NEW_HELP.to_string(), "".to_string())
    );
    assert_eq!(
        run(&["test-challenge", "-h"]),
        (0, TEST_HELP.to_string(), "".to_string())
    );

    assert_eq!(
        run(&["new-challenge"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: the following arguments are required: name, --cat\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["new-challenge", "x"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: the following arguments are required: --cat\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["new-challenge", "x", "--cat", "bad"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: argument --cat: invalid choice: 'bad' (choose from 'pwn', 'web', 'crypto', 'misc', 'reverse')\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["new-challenge", "x", "--cat", "pwn", "--bogus"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: unrecognized arguments: --bogus\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["new-challenge", "x", "--cat", "pwn", "extra"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: unrecognized arguments: extra\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["new-challenge", "x", "--cat", "pwn", "--dest"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit new-challenge: error: argument --dest: expected one argument\n",
                NEW_USAGE
            )
        )
    );
    assert_eq!(
        run(&["test-challenge"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit test-challenge: error: the following arguments are required: dir\n",
                TEST_USAGE
            )
        )
    );
    assert_eq!(
        run(&["test-challenge", "d", "--timeout", "abc"]),
        (
            2,
            "".to_string(),
            format!(
                "{}toolkit test-challenge: error: argument --timeout: invalid int value: 'abc'\n",
                TEST_USAGE
            )
        )
    );

    // CliError 文案（退出码 2）
    let (code, out, err) = run(&["new-challenge", "_bad", "--cat", "pwn"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "错误: 题目名只能用字母/数字/下划线/连字符，字母或数字开头（≤48 字符）\n"
    );
    let long = "a".repeat(49);
    let (code, _, err) = run(&["new-challenge", &long, "--cat", "pwn"]);
    assert_eq!(code, 2);
    assert!(err.contains("题目名只能用字母/数字/下划线/连字符"));
    // 目标已存在（不覆盖）
    fs::create_dir(dir.path().join("dup")).unwrap();
    let (code, _, err) = run(&["new-challenge", "dup", "--cat", "pwn"]);
    assert_eq!(code, 2);
    assert_eq!(
        err,
        format!(
            "错误: 目标已存在，不覆盖: {}\n",
            dir.path().join("dup").display()
        )
    );
    // --cat= 形式与 --dest= 形式
    let (code, _, err) = run(&["new-challenge", "eqform", "--cat=web", "--dest=eqdir"]);
    assert_eq!(code, 0, "{}", err);
    assert!(dir.path().join("eqdir/challenge.json").is_file());
}

// ── 假 docker 测试 test-challenge ───────────────────────────────────────────

struct FakeEnv {
    _dir: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
    bin: PathBuf,
    sysbin: PathBuf,
    faux: PathBuf,
}

fn make_sysbin(dir: &Path) -> PathBuf {
    let sysbin = dir.join("sysbin");
    fs::create_dir_all(&sysbin).unwrap();
    for name in ["bash", "sleep"] {
        for cand in ["/usr/bin", "/bin"] {
            let p = Path::new(cand).join(name);
            if p.is_file() {
                let _ = symlink(&p, sysbin.join(name));
                break;
            }
        }
    }
    sysbin
}

fn fake_script() -> &'static str {
    r#"#!/usr/bin/env bash
all="$*"
case "$all" in
  *version*)
    exit 0
    ;;
esac
case "$all" in
  *" up "*)
    if [ -n "$FLAGFILE" ]; then printf '%s' "$FLAG" > "$FLAGFILE"; fi
    if [ -n "$PORTFILE" ]; then printf '%s' "$HOST_PORT" > "$PORTFILE"; fi
    if [ -n "$UPFILE" ]; then printf '%s\n' "$all" >> "$UPFILE"; fi
    if [ -n "$UPMODE" ]; then
      if [ "$UPMODE" = "timeout" ]; then exec sleep 5; fi
    fi
    if [ -n "$ACKFILE" ]; then
      i=0
      while [ ! -f "$ACKFILE" ] && [ "$i" -lt 500 ]; do sleep 0.01; i=$((i + 1)); done
    fi
    exit "${UP_RC:-0}"
    ;;
  *" down "*)
    if [ -n "$DOWNFILE" ]; then printf '%s\n' "$all" >> "$DOWNFILE"; fi
    exit "${DOWN_RC:-0}"
    ;;
esac
exit 1
"#
}

fn fake_env_with(has_v2: bool, has_v1: bool) -> FakeEnv {
    let dir = tempfile::tempdir().unwrap();
    let root = repo_root();
    let home = dir.path().join("home");
    let bin = dir.path().join("bin");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let sysbin = make_sysbin(dir.path());
    let faux = dir.path().join("faux");
    fs::create_dir_all(&faux).unwrap();
    if has_v2 {
        let p = bin.join("docker");
        fs::write(&p, fake_script()).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    if has_v1 {
        let p = bin.join("docker-compose");
        fs::write(&p, fake_script()).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    FakeEnv {
        _dir: dir,
        root,
        home,
        bin,
        sysbin,
        faux,
    }
}

impl FakeEnv {
    fn env(&self) -> HashMap<String, String> {
        let path = format!("{}:{}", self.bin.display(), self.sysbin.display());
        env_map(&self.home, &path)
    }

    fn project(&self, name: &str, challenge_json: &str) -> PathBuf {
        let p = self._dir.path().join(name);
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("docker-compose.yml"), "services: {}\n").unwrap();
        fs::write(p.join("challenge.json"), challenge_json).unwrap();
        p
    }
}

#[test]
fn test_challenge_validation_errors() {
    let fe = fake_env_with(false, false);
    let env = fe.env();
    let root = &fe.root;
    let cwd = fe._dir.path();

    // 目录不存在
    let missing = cwd.join("nope");
    let (code, out, err) = run_cli(&args(&["test-challenge", "nope"]), root, cwd, &env);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(err, format!("错误: 目录不存在: {}\n", missing.display()));

    // 缺 docker-compose.yml
    let p = cwd.join("emptyproj");
    fs::create_dir_all(&p).unwrap();
    let (code, _, err) = run_cli(&args(&["test-challenge", "emptyproj"]), root, cwd, &env);
    assert_eq!(code, 2);
    assert_eq!(
        err,
        format!(
            "错误: 不是题目工程（缺 docker-compose.yml）: {}\n",
            p.display()
        )
    );

    // 缺 challenge.json
    let p = fe.project("nojson", "{}");
    fs::remove_file(p.join("challenge.json")).unwrap();
    let (code, _, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy()]),
        root,
        cwd,
        &env,
    );
    assert_eq!(code, 2);
    assert_eq!(
        err,
        format!(
            "错误: 读不到 {}: [Errno 2] No such file or directory: '{}'\n",
            p.join("challenge.json").display(),
            p.join("challenge.json").display()
        )
    );

    // 非法 JSON
    let p = fe.project("badjson", "{not json");
    let (code, _, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy()]),
        root,
        cwd,
        &env,
    );
    assert_eq!(code, 2);
    assert!(err.starts_with(&format!(
        "错误: {} 不是合法 JSON: ",
        p.join("challenge.json").display()
    )));

    // 非法 exposePort
    let p = fe.project("badport", "{}");
    for (content, label) in [
        ("{}", "missing"),
        ("{\"exposePort\": 0}", "zero"),
        ("{\"exposePort\": 65536}", "big"),
        ("{\"exposePort\": \"80\"}", "string"),
        ("{\"exposePort\": 80.5}", "float"),
        ("{\"exposePort\": true}", "bool"),
        ("{\"exposePort\": null}", "null"),
    ] {
        fs::write(p.join("challenge.json"), content).unwrap();
        let (code, _, err) = run_cli(
            &args(&["test-challenge", &p.to_string_lossy()]),
            root,
            cwd,
            &env,
        );
        assert_eq!(code, 2, "label={}", label);
        assert_eq!(
            err,
            format!(
                "错误: {} 缺少合法的 exposePort（容器内端口）\n",
                p.join("challenge.json").display()
            ),
            "label={}",
            label
        );
    }
    // 嵌套 container.exposePort 合法
    fs::write(
        p.join("challenge.json"),
        "{\"exposePort\": null, \"container\": {\"exposePort\": 8080}}",
    )
    .unwrap();
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy()]),
        root,
        cwd,
        &env,
    );
    assert_eq!(code, 3, "合法嵌套端口应走到 compose 探测");
    assert_eq!(out, "");
    assert_eq!(err, "错误: 未找到 Docker Compose。\n  需要 `docker compose`（v2 插件）或 `docker-compose`（v1）其一。\n  Arch: sudo pacman -S docker-compose；其他发行版见 Docker 文档。\n");
}

#[test]
fn test_challenge_no_compose_returns_3() {
    let fe = fake_env_with(false, false);
    let env = fe.env();
    let p = fe.project("proj", "{\"exposePort\": 8080}");
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy()]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    assert_eq!(code, 3);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "错误: 未找到 Docker Compose。\n  需要 `docker compose`（v2 插件）或 `docker-compose`（v1）其一。\n  Arch: sudo pacman -S docker-compose；其他发行版见 Docker 文档。\n"
    );
}

#[test]
fn test_challenge_v2_success_with_port_and_teardown() {
    let fe = fake_env_with(true, false);
    let mut env = fe.env();
    let p = fe.project("proj", "{\"exposePort\": 8080}");
    fs::write(p.join("flag.txt"), "flag{from_file}\n").unwrap();
    let flagfile = fe.faux.join("flag.txt");
    let portfile = fe.faux.join("port.txt");
    let ackfile = fe.faux.join("ack.txt");
    let upfile = fe.faux.join("up.txt");
    let downfile = fe.faux.join("down.txt");
    env.insert("FLAG".into(), "flag{from_env}".into());
    env.insert("FLAGFILE".into(), flagfile.to_string_lossy().into_owned());
    env.insert("PORTFILE".into(), portfile.to_string_lossy().into_owned());
    env.insert("ACKFILE".into(), ackfile.to_string_lossy().into_owned());
    env.insert("UPFILE".into(), upfile.to_string_lossy().into_owned());
    env.insert("DOWNFILE".into(), downfile.to_string_lossy().into_owned());

    let argv = args(&["test-challenge", "proj", "--timeout", "5"]);
    let root = fe.root.clone();
    let cwd = fe._dir.path().to_path_buf();
    let env_t = env.clone();
    let project_abs = p.clone();
    let portfile_t = portfile.clone();
    let ackfile_t = ackfile.clone();
    let handle = std::thread::spawn(move || run_cli(&argv, &root, &cwd, &env_t));
    // 等假 docker 写出 HOST_PORT 后在测试里绑监听端口；绑定后写 ACKFILE 放行假 docker 退出
    let wait_start = Instant::now();
    let mut host_port: Option<u16> = None;
    while host_port.is_none() {
        assert!(
            wait_start.elapsed() < Duration::from_secs(5),
            "假 docker 未在 5s 内写出 HOST_PORT"
        );
        if let Ok(txt) = fs::read_to_string(&portfile_t) {
            if let Ok(port) = txt.trim().parse::<u16>() {
                host_port = Some(port);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let host_port = host_port.unwrap();
    let listener = std::net::TcpListener::bind(("127.0.0.1", host_port)).expect("绑定监听端口");
    fs::write(&ackfile_t, "bound\n").unwrap();
    let (code, out, err) = handle.join().unwrap();
    drop(listener);
    assert_eq!(code, 0, "out={}\nerr={}", out, err);
    assert_eq!(err, "");
    let pid = std::process::id();
    let pname = format!("ctf-test-proj-{}", pid);
    let expected_out = format!(
        "题目: {}\ncompose: docker compose\n容器内端口: 8080  本机映射: {}\nFLAG 来源: flag.txt（内容不打印）\n→ docker compose up -d --build\n→ 探活 127.0.0.1:{}（最多等 5s）\n✓ 端口 {} 已连通（容器内 8080）\n→ docker compose down -v --remove-orphans\n✓ 通过：起得来、端口通（未解题验证）\n",
        project_abs.display(),
        host_port,
        host_port,
        host_port
    );
    assert_eq!(out, expected_out);
    assert_eq!(fs::read_to_string(&flagfile).unwrap(), "flag{from_file}");
    let up = fs::read_to_string(&upfile).unwrap();
    assert_eq!(
        up.trim_end(),
        format!("compose -p {} -f docker-compose.yml up -d --build", pname)
    );
    let down = fs::read_to_string(&downfile).unwrap();
    assert_eq!(
        down.trim_end(),
        format!(
            "compose -p {} -f docker-compose.yml down -v --remove-orphans",
            pname
        )
    );
}

#[test]
fn test_challenge_up_failure_and_teardown_always() {
    let fe = fake_env_with(true, false);
    let mut env = fe.env();
    let p = fe.project("proj2", "{\"exposePort\": 31337}");
    let flagfile = fe.faux.join("flag.txt");
    let upfile = fe.faux.join("up.txt");
    let downfile = fe.faux.join("down.txt");
    env.insert("FLAGFILE".into(), flagfile.to_string_lossy().into_owned());
    env.insert("UPFILE".into(), upfile.to_string_lossy().into_owned());
    env.insert("DOWNFILE".into(), downfile.to_string_lossy().into_owned());
    env.insert("UP_RC".into(), "7".into());
    env.insert("DOWN_RC".into(), "0".into());
    env.insert("FLAG".into(), "  flag{env_only}  ".into());
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy(), "--timeout", "5"]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    assert_eq!(code, 1, "out={}\nerr={}", out, err);
    assert_eq!(err, "错误: compose up 退出码 7\n");
    assert!(out.contains("FLAG 来源: 环境变量 FLAG（内容不打印）\n"));
    assert!(out.contains("→ docker compose down -v --remove-orphans\n"));
    assert!(!out.contains("✓ 通过"));
    assert_eq!(fs::read_to_string(&flagfile).unwrap(), "flag{env_only}");
    assert!(fs::read_to_string(&downfile)
        .unwrap()
        .contains(" down -v --remove-orphans"));
    // 没有 flag.txt / FLAG → 自测占位
    let p3 = fe.project("proj3", "{\"exposePort\": 31337}");
    env.remove("FLAG");
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p3.to_string_lossy(), "--timeout", "5"]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    assert_eq!(code, 1);
    assert_eq!(err, "错误: compose up 退出码 7\n");
    assert!(out.contains("FLAG 来源: 自测占位（内容不打印）\n"));
    assert_eq!(
        fs::read_to_string(&flagfile).unwrap(),
        "flag{test_local_only}"
    );
    // teardown 失败 → 退出码 1 且明确报错（即使 up 也失败）
    env.insert("DOWN_RC".into(), "3".into());
    let (code, _, err) = run_cli(
        &args(&["test-challenge", &p3.to_string_lossy(), "--timeout", "5"]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    assert_eq!(code, 1);
    assert!(err.contains("错误: compose up 退出码 7\n"));
    assert!(err.contains("错误: teardown 退出码 3，可能有残留容器\n"));
}

#[test]
fn test_challenge_v1_fallback() {
    let fe = fake_env_with(false, true);
    let mut env = fe.env();
    let p = fe.project("projv1", "{\"exposePort\": 8080}");
    let downfile = fe.faux.join("down.txt");
    env.insert("DOWNFILE".into(), downfile.to_string_lossy().into_owned());
    env.insert("UP_RC".into(), "2".into());
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy(), "--timeout", "5"]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    assert_eq!(code, 1, "out={}\nerr={}", out, err);
    assert_eq!(err, "错误: compose up 退出码 2\n");
    let exe = fe.bin.join("docker-compose");
    assert!(
        out.contains(&format!("compose: {}\n", exe.display())),
        "out={}",
        out
    );
    let down = fs::read_to_string(&downfile).unwrap();
    assert!(down.contains(" down -v --remove-orphans"), "down={}", down);
}

#[test]
fn test_challenge_port_wait_timeout_and_up_timeout() {
    // 端口探活超时：up 正常退出但没有监听端口
    let fe = fake_env_with(true, false);
    let mut env = fe.env();
    let p = fe.project("projwait", "{\"exposePort\": 8080}");
    let portfile = fe.faux.join("port.txt");
    let downfile = fe.faux.join("down.txt");
    env.insert("PORTFILE".into(), portfile.to_string_lossy().into_owned());
    env.insert("DOWNFILE".into(), downfile.to_string_lossy().into_owned());
    let t0 = Instant::now();
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy(), "--timeout", "1"]),
        &fe.root,
        fe._dir.path(),
        &env,
    );
    let elapsed = t0.elapsed();
    assert_eq!(code, 1, "out={}\nerr={}", out, err);
    assert!(
        elapsed >= Duration::from_millis(900),
        "elapsed={:?}",
        elapsed
    );
    assert!(elapsed < Duration::from_secs(5), "elapsed={:?}", elapsed);
    let host_port: u16 = fs::read_to_string(&portfile)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(err, format!("错误: 1s 内端口 {} 未连通\n", host_port));
    assert!(out.contains(&format!("→ 探活 127.0.0.1:{}（最多等 1s）\n", host_port)));
    assert!(out.contains("→ docker compose down -v --remove-orphans\n"));
    assert!(fs::read_to_string(&downfile).unwrap().contains(" down "));

    // compose up 超时 → 被杀掉、仍然 teardown
    let mut env2 = fe.env();
    env2.insert("UPMODE".into(), "timeout".into());
    env2.insert("DOWNFILE".into(), downfile.to_string_lossy().into_owned());
    let t0 = Instant::now();
    let (code, out, err) = run_cli(
        &args(&["test-challenge", &p.to_string_lossy(), "--timeout", "1"]),
        &fe.root,
        fe._dir.path(),
        &env2,
    );
    let elapsed = t0.elapsed();
    assert_eq!(code, 1, "out={}\nerr={}", out, err);
    assert!(
        elapsed >= Duration::from_millis(900),
        "elapsed={:?}",
        elapsed
    );
    assert!(elapsed < Duration::from_secs(5), "elapsed={:?}", elapsed);
    assert_eq!(err, "错误: compose up 超过 1s\n");
    assert!(out.contains("→ docker compose down -v --remove-orphans\n"));
}
