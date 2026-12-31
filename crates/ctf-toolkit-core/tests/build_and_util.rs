//! 迁移自 selftest/test_units.py 的 BuildTest / TgtValueTest，并补充布尔真值、
//! shell 模式、wordlists 替换、shlex 语义、Python splitlines 等黄金用例。
use std::path::PathBuf;

use ctf_toolkit_core::assemble::{build, shell_quote, shell_split, subst, tgt_value};
use ctf_toolkit_core::util::py_splitlines;
use serde_json::{json, Value};

fn root() -> PathBuf {
    PathBuf::from("/repo-root-for-tests")
}

fn tool(fields: Value, cmd: &[&str], mode: &str) -> Value {
    json!({
        "id": "t", "name": "t",
        "cmd": cmd.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "mode": mode,
        "fields": fields,
    })
}

fn build_ok(t: &Value, values: Value, extra: &str, target: &str) -> (Vec<String>, String) {
    let vals: Vec<Value> = match values {
        Value::Array(a) => a,
        other => vec![other],
    };
    let b = build(t, &vals, extra, target, &root()).expect("build 应成功");
    (b.argv, b.pretty)
}

#[test]
fn test_flags_in_order_and_empty_skipped() {
    let t = tool(
        json!([
            {"flag": "-a", "kind": "text"},
            {"flag": "-b", "kind": "text"},
            {"flag": "-c", "kind": "bool"}
        ]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!(["1", "", "1"]), "", "");
    assert_eq!(argv, vec!["echo", "-a", "1", "-c"]);
}

#[test]
fn test_positional_before_flags() {
    let t = tool(
        json!([
            {"flag": "", "kind": "select"},
            {"flag": "-u", "kind": "text"}
        ]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!(["dir", "http://x"]), "", "");
    assert_eq!(argv, vec!["echo", "dir", "-u", "http://x"]);
}

#[test]
fn test_repeat_splits_lines() {
    let t = tool(
        json!([{"flag": "-H", "kind": "textarea", "repeat": true}]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!(["A: 1\nB: 2\n\n"]), "", "");
    assert_eq!(argv, vec!["echo", "-H", "A: 1", "-H", "B: 2"]);
}

#[test]
fn test_repeat_python_splitlines_and_trim() {
    let t = tool(
        json!([{"flag": "-H", "kind": "textarea", "repeat": true}]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!([" A \r\nB\u{2028}C\rD\x0bE "]), "", "");
    assert_eq!(
        argv,
        vec!["echo", "-H", "A", "-H", "B", "-H", "C", "-H", "D", "-H", "E"]
    );
    let t2 = tool(
        json!([{"flag": "", "kind": "textarea", "repeat": true}]),
        &["echo"],
        "argv",
    );
    let (argv2, _) = build_ok(&t2, json!(["x\ny"]), "", "");
    assert_eq!(argv2, vec!["echo", "x", "y"]);
}

#[test]
fn test_target_substitution() {
    let t = tool(json!([{"flag": "-u", "kind": "text"}]), &["echo"], "argv");
    let (argv, _) = build_ok(&t, json!(["{{TARGET}}/login"]), "", "http://h:8080");
    assert_eq!(argv.last().unwrap(), "http://h:8080/login");
}

#[test]
fn test_target_autofill_placeholder() {
    let t = tool(
        json!([{"flag": "-u", "kind": "text", "tgt": true, "ph": "{{TARGET}}/FUZZ"}]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!([""]), "", "http://h");
    assert_eq!(argv.last().unwrap(), "http://h/FUZZ");
}

#[test]
fn test_target_autofill_hostname() {
    let t = tool(
        json!([{"flag": "", "kind": "text", "tgt": true, "ph": "10.0.0.5"}]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!([""]), "", "http://h:8080/x");
    assert_eq!(argv.last().unwrap(), "h");
}

#[test]
fn test_user_value_beats_autofill() {
    let t = tool(
        json!([{"flag": "-u", "kind": "text", "tgt": true, "ph": "{{TARGET}}"}]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!(["http://mine"]), "", "http://other");
    assert_eq!(argv.last().unwrap(), "http://mine");
}

#[test]
fn test_shell_mode_keeps_pipes() {
    let t = tool(
        json!([{"flag": "", "kind": "textarea", "raw": true}]),
        &["bash", "-lc"],
        "shell",
    );
    let (argv, _) = build_ok(&t, json!(["curl -s http://x | head"]), "", "");
    assert_eq!(argv, vec!["bash", "-lc", "curl -s http://x | head"]);
}

#[test]
fn test_shell_mode_quotes_non_raw() {
    let t = tool(
        json!([{"flag": "", "kind": "text"}]),
        &["bash", "-lc"],
        "shell",
    );
    let (argv, _) = build_ok(&t, json!(["a b; rm -rf /"]), "", "");
    assert_eq!(argv[2], "'a b; rm -rf /'");
}

#[test]
fn test_wordlist_path_becomes_absolute() {
    let t = tool(json!([{"flag": "-w", "kind": "text"}]), &["echo"], "argv");
    let (argv, pretty) = build_ok(&t, json!(["wordlists/common.txt"]), "", "");
    let expected = format!("{}/wordlists/common.txt", root().display());
    assert_eq!(argv.last().unwrap(), &expected);
    assert!(pretty.contains(&format!("{}/wordlists", root().display())));
    assert!(!pretty.contains(" -w 'wordlists"));
}

#[test]
fn test_extra_args_shlex_split() {
    let t = tool(json!([{"flag": "-u", "kind": "text"}]), &["echo"], "argv");
    let (argv, _) = build_ok(&t, json!(["http://x"]), "--batch -D 'my db'", "");
    assert_eq!(
        argv,
        vec!["echo", "-u", "http://x", "--batch", "-D", "my db"]
    );
}

#[test]
fn test_bool_truthiness_set() {
    for truthy in [
        json!(true),
        json!("1"),
        json!("true"),
        json!("on"),
        json!(1),
    ] {
        let t = tool(json!([{"flag": "-x", "kind": "bool"}]), &["echo"], "argv");
        let (argv, _) = build_ok(&t, json!([truthy.clone()]), "", "");
        assert_eq!(argv, vec!["echo", "-x"], "应视为真: {:?}", truthy);
    }
    for falsy in [
        json!(false),
        json!("0"),
        json!("yes"),
        json!("True"),
        json!(""),
        json!(0),
    ] {
        let t = tool(json!([{"flag": "-x", "kind": "bool"}]), &["echo"], "argv");
        let (argv, _) = build_ok(&t, json!([falsy.clone()]), "", "");
        assert_eq!(argv, vec!["echo"], "应视为假: {:?}", falsy);
    }
    // 没有 flag 的 bool 字段无论真假都不产出参数
    let t = tool(json!([{"flag": "", "kind": "bool"}]), &["echo"], "argv");
    let (argv, _) = build_ok(&t, json!(["1"]), "", "");
    assert_eq!(argv, vec!["echo"]);
}

#[test]
fn test_bool_default_for_missing_value_and_non_bool_bool() {
    let t = tool(
        json!([
            {"flag": "-k", "kind": "bool", "default": "1"},
            {"flag": "-o", "kind": "text", "default": "x"}
        ]),
        &["echo"],
        "argv",
    );
    let (argv, _) = build_ok(&t, json!([]), "", "");
    assert_eq!(argv, vec!["echo", "-k", "-o", "x"]);
    // 非 bool kind 收到 JSON true/false 转成 "1"/""
    let t2 = tool(json!([{"flag": "-v", "kind": "text"}]), &["echo"], "argv");
    let (a, _) = build_ok(&t2, json!([true]), "", "");
    assert_eq!(a, vec!["echo", "-v", "1"]);
    let (a2, _) = build_ok(&t2, json!([false]), "", "");
    assert_eq!(a2, vec!["echo"]);
}

#[test]
fn test_value_strips_only_newlines_and_skips_blank() {
    let t = tool(json!([{"flag": "-x", "kind": "text"}]), &["echo"], "argv");
    let (argv, _) = build_ok(&t, json!(["\n  hi there \n"]), "", "");
    assert_eq!(argv, vec!["echo", "-x", "  hi there "]);
    let (argv2, _) = build_ok(&t, json!(["\n  \n"]), "", "");
    assert_eq!(argv2, vec!["echo"]);
}

#[test]
fn test_shell_mode_extra_raw_and_wordlists_and_defaults() {
    let t = tool(
        json!([{"flag": "", "kind": "textarea", "raw": true, "default": "IGNORED_DEFAULT"}]),
        &["bash", "-lc"],
        "shell",
    );
    let (argv, _) = build_ok(
        &t,
        json!(["curl {{TARGET}}/x | grep wordlists/common.txt"]),
        "  --extra 'a b'  ",
        "http://t",
    );
    assert_eq!(argv.len(), 3);
    assert_eq!(argv[0], "bash");
    assert_eq!(argv[1], "-lc");
    assert_eq!(
        argv[2],
        format!(
            "curl http://t/x | grep {}/wordlists/common.txt --extra 'a b'",
            root().display()
        )
    );
    // shell 模式缺值时不取 default
    let b2 = build(&t, &[], "", "", &root()).unwrap();
    // 没有任何参数时 build 仍返回 ["bash","-lc",""]（空参校验在 spawn 里）
    assert_eq!(b2.argv, vec!["bash", "-lc", ""]);
}

#[test]
fn test_shell_mode_non_raw_quotes_and_bool_int_conversion() {
    let t = tool(
        json!([
            {"flag": "", "kind": "text"},
            {"flag": "", "kind": "bool"},
            {"flag": "", "kind": "number"}
        ]),
        &["bash", "-lc"],
        "shell",
    );
    let (argv, _) = build_ok(&t, json!(["a b", true, 0]), "", "");
    assert_eq!(argv[2], "'a b' 1");
    let (argv2, _) = build_ok(&t, json!(["a b", false, 5]), "", "");
    assert_eq!(argv2[2], "'a b' 1");
}

#[test]
fn test_abs_wordlists_rewrites_flags_and_cmd_subst() {
    let t = json!({
        "id":"t","name":"t","mode":"argv",
        "cmd":["{{ROOT}}/bin/tool"],
        "fields":[{"flag":"wordlists/-w","kind":"text"},{"flag":"--f","kind":"text"}]
    });
    let (argv, _) = build_ok(&t, json!(["wordlists/a.txt", "wordlists/b.txt"]), "", "");
    assert_eq!(
        argv,
        vec![
            format!("{}/bin/tool", root().display()),
            format!("{}/wordlists/-w", root().display()),
            format!("{}/wordlists/a.txt", root().display()),
            "--f".to_string(),
            format!("{}/wordlists/b.txt", root().display()),
        ]
    );
}

#[test]
fn test_unknown_placeholder_left_when_target_empty() {
    assert_eq!(
        subst("a {{ROOT}} {{TARGET}}", &root(), ""),
        format!("a {} {{{{TARGET}}}}", root().display())
    );
    assert_eq!(subst("{{TARGET}}/x", &root(), "http://h"), "http://h/x");
}

#[test]
fn test_tgt_value() {
    assert_eq!(
        tgt_value(&json!({"ph": "{{TARGET}}/FUZZ"}), "http://a:1"),
        "http://a:1/FUZZ"
    );
    assert_eq!(
        tgt_value(&json!({"ph": "1.2.3.4"}), "https://host.tld:8443/x?y=1"),
        "host.tld"
    );
    assert_eq!(tgt_value(&json!({}), "http://a"), "http://a");
    assert_eq!(tgt_value(&json!({"ph": "10.0.0.5"}), "host"), "host");
    assert_eq!(
        tgt_value(&json!({"ph": "x"}), "HTTPS://USER@Host.TLD:8443/x"),
        "host.tld"
    );
    assert_eq!(tgt_value(&json!({"ph": "x"}), "http://[::1]:8080/x"), "::1");
    assert_eq!(tgt_value(&json!({"ph": "x"}), "foo//bar"), "foo//bar");
    assert_eq!(tgt_value(&json!({"ph": ""}), "http://z"), "http://z");
    assert_eq!(tgt_value(&json!({"ph": "x"}), "http://h:abc/"), "h");
}

#[test]
fn test_shlex_quote_python_semantics() {
    assert_eq!(shell_quote(""), "''");
    assert_eq!(shell_quote("abc"), "abc");
    assert_eq!(shell_quote("wordlists/common.txt"), "wordlists/common.txt");
    assert_eq!(shell_quote("a b"), "'a b'");
    assert_eq!(shell_quote("a'b"), "'a'\"'\"'b'");
    assert_eq!(shell_quote("a\"b"), "'a\"b'");
    assert_eq!(shell_quote("中文"), "'中文'");
    assert_eq!(shell_quote("a$b"), "'a$b'");
    assert_eq!(shell_quote("a#b"), "'a#b'");
    assert_eq!(shell_quote("~"), "'~'");
    assert_eq!(shell_quote("]"), "']'");
    assert_eq!(shell_quote("a@%+=:,./-"), "a@%+=:,./-");
    assert_eq!(shell_quote("a\nb"), "'a\nb'");
}

#[test]
fn test_shlex_split_python_semantics() {
    let cases: &[(&str, Result<Vec<&str>, &str>)] = &[
        ("", Ok(vec![])),
        ("   ", Ok(vec![])),
        ("  a  b  ", Ok(vec!["a", "b"])),
        ("a\tb", Ok(vec!["a", "b"])),
        ("a\rb", Ok(vec!["a", "b"])),
        ("a\nb", Ok(vec!["a", "b"])),
        ("a#b", Ok(vec!["a#b"])),
        ("#x", Ok(vec!["#x"])),
        ("a\\ b", Ok(vec!["a b"])),
        ("a\\\nb", Ok(vec!["a\nb"])),
        ("'a b'", Ok(vec!["a b"])),
        ("\"a b\"", Ok(vec!["a b"])),
        ("\"a\\$b\"", Ok(vec!["a\\$b"])),
        ("'a\\'b'", Err("No closing quotation")),
        ("\"a\\\"b\"", Ok(vec!["a\"b"])),
        ("a\\", Err("No escaped character")),
        ("'unterminated", Err("No closing quotation")),
        ("\"unterm", Err("No closing quotation")),
        ("a''b", Ok(vec!["ab"])),
        ("\"\"", Ok(vec![""])),
        ("''", Ok(vec![""])),
        ("a \"\" b", Ok(vec!["a", "", "b"])),
        ("'", Err("No closing quotation")),
        ("\\", Err("No escaped character")),
        ("a\\\\b", Ok(vec!["a\\b"])),
        ("\\'", Ok(vec!["'"])),
        ("\r\n", Ok(vec![])),
        ("a\u{a0}b", Ok(vec!["a\u{a0}b"])),
        ("'a'#'b'", Ok(vec!["a#b"])),
        ("\"a\\zb\"", Ok(vec!["a\\zb"])),
        ("\"a\\\\b\"", Ok(vec!["a\\b"])),
        ("a\x0bb", Ok(vec!["a\x0bb"])),
        ("a\nb", Ok(vec!["a", "b"])),
    ];
    for (input, expected) in cases {
        match (shell_split(input), expected) {
            (Ok(got), Ok(exp)) => {
                let exp: Vec<String> = exp.iter().map(|s| s.to_string()).collect();
                assert_eq!(got, exp, "input={:?}", input);
            }
            (Err(got), Err(exp)) => assert_eq!(got, *exp, "input={:?}", input),
            (g, e) => panic!("input={:?} got={:?} expected={:?}", input, g, e),
        }
    }
}

#[test]
fn test_py_splitlines_edges() {
    assert_eq!(py_splitlines(""), Vec::<String>::new());
    assert_eq!(py_splitlines("a\n"), vec!["a"]);
    assert_eq!(py_splitlines("a\n\n"), vec!["a", ""]);
    assert_eq!(py_splitlines("a\r\nb"), vec!["a", "b"]);
    assert_eq!(py_splitlines("a\rb"), vec!["a", "b"]);
    assert_eq!(py_splitlines("\n"), vec![""]);
    assert_eq!(
        py_splitlines("a\u{0b}b\u{0c}c\u{1c}d\u{1d}e\u{1e}f\u{85}g\u{2028}h\u{2029}i"),
        vec!["a", "b", "c", "d", "e", "f", "g", "h", "i"]
    );
    assert_eq!(py_splitlines("a\u{a0}b"), vec!["a\u{a0}b"]);
}
