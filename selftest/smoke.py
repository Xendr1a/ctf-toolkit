#!/usr/bin/env python3
"""端到端自测：起一个本地 PHP 靶站，然后通过 ctf-toolkit 的 HTTP API 把几条常用链路真跑一遍。

  python3 selftest/smoke.py                 # 自己起 toolkit（8788）＋靶站（8899），跑全部 6 个 case
  python3 selftest/smoke.py --port 8787     # 打到已经在跑的实例
  python3 selftest/smoke.py --only curl,shell   # 只跑指定工具对应的 case
  python3 selftest/smoke.py --ci            # CI 子集（curl + shell，只需 php-cli 与 curl）

每一步都断言真实输出，结果打表格。全部通过返回 0。
"""
from __future__ import annotations

import argparse
import json
import os
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "selftest" / "www"


def toolkit_cmd() -> list[str]:
    """找到 ctf-toolkit 二进制：CTF_TOOLKIT_BIN → target/release → target/debug → src-tauri/target。"""
    env_bin = os.environ.get("CTF_TOOLKIT_BIN")
    cands: list[Path] = []
    if env_bin:
        cands.append(Path(env_bin))
    cands += [
        ROOT / "target" / "release" / "ctf-toolkit",
        ROOT / "target" / "debug" / "ctf-toolkit",
        ROOT / "src-tauri" / "target" / "release" / "ctf-toolkit",
        ROOT / "src-tauri" / "target" / "debug" / "ctf-toolkit",
    ]
    for c in cands:
        if c.is_file() and os.access(c, os.X_OK):
            return [str(c)]
    raise SystemExit("找不到 ctf-toolkit 二进制；先运行 cargo build --release（或设置 CTF_TOOLKIT_BIN）")


def free(port: int) -> bool:
    with socket.socket() as s:
        return s.connect_ex(("127.0.0.1", port)) != 0


def wait_port(port: int, t=15.0):
    end = time.time() + t
    while time.time() < end:
        with socket.socket() as s:
            if s.connect_ex(("127.0.0.1", port)) == 0:
                return True
        time.sleep(0.2)
    return False


def api(port: int, path: str, body: dict | None = None, timeout=20):
    req = urllib.request.Request(
        f"http://127.0.0.1:{port}{path}",
        data=json.dumps(body).encode() if body is not None else None,
        headers={"X-Requested-By": "toolkit", "Content-Type": "application/json"},
        method="POST" if body is not None else "GET",
    )
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read())


def run_tool(port: int, tool: str, values: list, extra: str, target: str, cwd: str, limit=180):
    """跑一个工具，返回完整输出。"""
    r = api(port, "/api/run", {"tool": tool, "values": values, "extra": extra, "target": target, "cwd": cwd})
    rid, nxt, out = r["id"], 0, []
    end = time.time() + limit
    while time.time() < end:
        p = api(port, f"/api/poll?id={rid}&from={nxt}")
        nxt = p["next"]
        out += p["lines"]
        if p["status"] != "running":
            return "\n".join(out), p["status"], r["cmdline"]
        time.sleep(0.4)
    api(port, "/api/stop", {"id": rid})
    return "\n".join(out), "timeout", r["cmdline"]


CASES = []


def case(name, tool_id):
    def deco(fn):
        CASES.append((name, tool_id, fn))
        return fn
    return deco


@case("curl 打靶页", "curl")
def t_curl(p, tgt, cwd):
    out, st, cmd = run_tool(p, "curl", [f"{tgt}/?id=1", "", "", "", "", "", "1", "1", "1", "1"], "", "", cwd, 60)
    assert st == "done", f"状态 {st}"
    assert "flag{local_demo_only}" in out, "响应里没有数据"
    return cmd


@case("whatweb 指纹", "whatweb")
def t_whatweb(p, tgt, cwd):
    out, st, cmd = run_tool(p, "whatweb", [f"{tgt}/", "", "", "1"], "", "", cwd, 90)
    assert st == "done", f"状态 {st}"
    assert "PHP" in out.upper(), out[-300:]
    return cmd


@case("ffuf 目录爆破", "ffuf")
def t_ffuf(p, tgt, cwd):
    out, st, cmd = run_tool(p, "ffuf", [f"{tgt}/FUZZ", "wordlists/common.txt", "", "", "", "",
                                       "", "200,301,302,403", "php", "40", "", "1"], "", "", cwd, 180)
    assert st == "done", f"状态 {st}"
    assert "admin" in out.lower(), out[-400:]
    return cmd


@case("sqlmap 注入取证", "sqlmap")
def t_sqlmap(p, tgt, cwd):
    out, st, cmd = run_tool(p, "sqlmap", [f"{tgt}/?id=1", "", "", "", "", "sqlite", "1", "1", "", "", "4",
                                          "", "1", "1"], "--tables --flush-session", "", cwd, 240)
    assert st in ("done", "failed"), f"状态 {st}"
    assert "users" in out and "boolean-based blind" in out, out[-500:]
    return cmd


@case("phpggc 列链", "phpggc")
def t_phpggc(p, tgt, cwd):
    out, st, cmd = run_tool(p, "phpggc", ["1", "", "", "", "", "", ""], "", "", cwd, 90)
    assert st == "done", f"状态 {st}"
    assert "Laravel" in out, out[-300:]
    return cmd


@case("shell 自由命令", "shell")
def t_shell(p, tgt, cwd):
    out, st, cmd = run_tool(p, "shell", [f"curl -s -o /dev/null -w '%{{http_code}}' {tgt}/"], "", "", cwd, 60)
    assert st == "done" and "200" in out, out[-300:]
    return cmd


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=0, help="已在跑的 toolkit 端口；不填则自己起一个")
    ap.add_argument("--keep", action="store_true", help="跑完不关靶站/toolkit")
    ap.add_argument("--only", default="", help="只跑指定工具的 case（逗号分隔：curl,whatweb,ffuf,sqlmap,phpggc,shell）")
    ap.add_argument("--ci", action="store_true", help="CI 子集：等价于 --only curl,shell")
    a = ap.parse_args()

    only_raw = a.only.strip()
    if a.ci and not only_raw:
        only_raw = "curl,shell"
    selected = CASES
    if only_raw:
        wanted = {x.strip() for x in only_raw.split(",") if x.strip()}
        known = {tool for _, tool, _ in CASES}
        unknown = sorted(wanted - known)
        if unknown:
            print(f"未知 --only 工具: {', '.join(unknown)}（可选: {', '.join(sorted(known))}）")
            return 2
        selected = [c for c in CASES if c[1] in wanted]
        if not selected:
            print("--only 没有匹配到任何 case")
            return 2

    procs = []
    tp = a.port
    if not tp:
        tp = 8788
        if not free(tp):
            print(f"端口 {tp} 被占用，用 --port 指定已有实例")
            return 2
        env = os.environ.copy()
        env.setdefault("TOOLKIT_ROOT", str(ROOT))
        # tools.toml 的 app.proxy_env 会给没有代理变量的环境补 http(s)_proxy；
        # 让 curl/靶站工具对回环地址绕过代理（对齐有 NO_PROXY 的本地环境）。
        no_proxy = env.get("NO_PROXY") or env.get("no_proxy") or ""
        parts = [p.strip() for p in no_proxy.split(",") if p.strip()]
        for host in ("127.0.0.1", "localhost", "::1"):
            if host not in parts:
                parts.append(host)
        env["NO_PROXY"] = env["no_proxy"] = ",".join(parts)
        procs.append(subprocess.Popen(
            toolkit_cmd() + ["--no-browser", "--port", str(tp)],
            cwd=ROOT, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT,
        ))
        if not wait_port(tp):
            print("toolkit 没起来")
            return 2

    wp = 8899
    if free(wp):
        procs.append(subprocess.Popen(["php", "-S", f"127.0.0.1:{wp}", "-t", str(WEB)],
                                      cwd=WEB, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT))
        if not wait_port(wp):
            print("靶站没起来（php -S 失败？）")
            return 2
    tgt = f"http://127.0.0.1:{wp}"
    cwd = str(ROOT)

    ok = 0
    print(f"toolkit :{tp}   靶站 {tgt}\n" + "─" * 70)
    for name, _tool, fn in selected:
        t0 = time.time()
        try:
            cmd = fn(tp, tgt, cwd)
            ok += 1
            print(f"  ✓ {name:<16} {time.time()-t0:5.1f}s  {cmd[:96]}")
        except AssertionError as e:
            print(f"  ✗ {name:<16} {time.time()-t0:5.1f}s  {e}")
    print("─" * 70)
    print(f"{ok}/{len(selected)} 通过")

    if not a.keep:
        for p_ in procs:
            p_.terminate()
        for p_ in procs:
            try:
                p_.wait(5)
            except subprocess.TimeoutExpired:
                p_.kill()
    return 0 if ok == len(selected) else 1


if __name__ == "__main__":
    sys.exit(main())
