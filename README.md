# CTF Toolkit

本地 Web/CTF 工具台：把分散在 `~/.local/bin`、`~/ctf/tools`、Docker 镜像里的命令行工具收进一个界面。左栏选工具 → 填参数 → 运行 → 输出实时流回页面，命令行可一键复制回终端。提供 Tauri 桌面窗口与纯浏览器两种模式。

后端是 Rust 单二进制（`ctf-toolkit`），与 Tauri 桌面壳合在同一个产物里：**应用运行时不需要 Python**，也没有 sidecar / 端口握手协议。

## 特性

- 纯本地：仅监听 `127.0.0.1`（非回环地址必须显式 `--allow-remote`）。桌面窗口加载进程内 axum 回环服务；浏览器模式是同一个二进制加 `--port/--no-browser` 参数。
- 29 个工具 / 4 个分类，专注 Web，均带预设（列库、目录爆破、JWT 攻击、SSTI、PHP/Java 反序列化等）。
- 顶部「目标」框自动填充主字段（`{{TARGET}}` 占位符）；逗号/换行分隔可一次运行多个目标。
- 多任务并行：每个 run 一个标签页，独立轮询/缓冲；关闭运行中的标签即停止；历史记录可回放。
- 输出实时流式显示，支持停止、停止全部、复制、导出到 `~/ctf/evidence/`、查找高亮。
- 内置离线 CyberChef 与常用字典。
- `tools.toml` 热重载：存盘即生效，无需重启。
- 外部资源保持可编辑：`tools.toml`、`templates/`、`wordlists/`、`vendor/` 仍从仓库/安装目录读取。

## 界面

Lavender Mist 纸感工作台：奶白纸底 `#FCFAFD`、雾紫强调 `#78668F` 与淡粉 `#B2768E` 小点缀，细发丝线、留白与轻微明度差取代重描边；标题/应用名/工具名使用衬线回退（Noto Serif CJK SC / Songti SC），正文无衬线，终端为 `#F7F2FA` 淡紫纸底并带逻辑行号（可在设置中关闭；复制与导出不包含行号）。正文、次级文字、终端与焦点环均保持 WCAG AA 可读；界面文案全部为简体中文（工具名、工具描述、参数与终端输出来自 `tools.toml`/后端，保持原样）。左侧工具导航（搜索、收藏、最近使用、可折叠分类、历史与设置入口，可折叠为图标栏）；顶部全局上下文栏（目标、工作目录、当前工具面包屑、运行状态）；中间工具配置（必填/可选标记、高级参数默认折叠、预设 chips、附加参数、命令预览）；右侧多任务标签与等宽终端（流式输出、查找高亮、自动滚动暂停/回到底部、换行、行号、复制、导出、清空确认）。界面无外部字体/CDN 依赖，仍由单文件经典脚本 `web/app.js` 驱动，无构建步骤。配色 token 与对比度表见视觉验收记录。

主界面：目标框自动填充主字段，命令预览与后端拼装规则一致，真实工具输出流式回到底部终端。

![主界面](docs/images/toolkit-main.png)

多任务：每个 run 一个标签（工具名 + 短 id + 状态 + 耗时），独立轮询/缓冲/输出隔离；点 × 关闭，运行中的会先停止。

![多任务标签](docs/images/toolkit-tabs.png)

历史记录抽屉：打开时重新拉取历史，按工具/命令/目标搜索，分页加载；点一条即回放为标签。

![历史记录](docs/images/toolkit-history.png)

设置对话框：外观 / 终端 / 通用 / 存储 / 关于五组真实可用项——界面密度、侧栏折叠、减少动效、终端字号/行高/字体、换行、自动滚动、显示行号、记住工作目录/上次工具、清除收藏/最近使用/重置偏好；全部持久化到浏览器本地存储。

![设置](docs/images/toolkit-settings.png)

离线 CyberChef：`vendor/` 已拉取时内嵌显示；未拉取时给出可重试的降级提示，不影响其它工具与运行栏。

![离线 CyberChef 降级提示](docs/images/toolkit-chef.png)

响应式：1280×720 / 1366×768 / 1920×1080 与小窗 960×600 均无横向溢出；小窗自动折叠侧栏，配置区与终端保持并排（960×600 实例，Lavender Mist + 中文界面）。

![960×600 小窗](docs/images/toolkit-responsive-960x600.png)

Tauri 桌面模式：同一 release 二进制无参数启动，窗口加载同一套界面（Xvfb 实拍）。

![Tauri 桌面窗口](docs/images/tauri-desktop.png)

视觉验收记录与改前/改后对比截图见 [`docs/images/ui-review/README.md`](docs/images/ui-review/README.md)。

## 安装与启动

### 构建

```bash
cargo build --release             # 产物: target/release/ctf-toolkit（含 Tauri 桌面壳）
# 或（仅构建期需要 Node）：
npm install && npx tauri build
```

构建依赖：Rust ≥ 1.77、Node.js（仅 `npx tauri build` 需要）、webkit2gtk-4.1 / gtk3 / libsoup3 开发包。运行期不需要 Python、Node。

### 桌面模式（默认无参数）

```bash
bash scripts/install-desktop.sh   # 软链到 ~/.local/bin + 应用菜单入口（保持原路径/desktop 文件）
ctf-toolkit                       # 无参数 = Tauri 桌面模式
```

桌面模式在进程内起 axum 服务（内核分配 `127.0.0.1:0` 端口），窗口直接加载该回环地址；关闭窗口、Ctrl-C 或 kill 都会回收工具进程组（TERM → 2s → KILL）。`TOOLKIT_ROOT=/path/to/repo` 可指向其他仓库根；单实例锁 `ctf-toolkit-<uid>.lock` 防止重复启动。

### 浏览器 / 无 GUI 模式

```bash
bash scripts/fetch-vendor.sh   # 拉取字典与离线 CyberChef（约 80MB，不进 git）

bin/toolkit                    # 启动服务并打开浏览器（默认 http://127.0.0.1:8787/）
bin/toolkit --port 9000        # 指定端口（0 = 内核分配）
bin/toolkit --no-browser       # 仅启动服务
bin/toolkit --host 0.0.0.0 --allow-remote   # 对外暴露（危险）
```

`bin/toolkit` 只是仓库入口，内部 exec 已构建的 `target/release/ctf-toolkit`（优先 release，其次 debug；也可用 `CTF_TOOLKIT_BIN` 指定）。首次启动首行 stdout 会立即打印：

```
ctf-toolkit · <N> 个工具 · http://127.0.0.1:<port>/
```

换机器/新克隆：`cargo build --release && ln -sf "$PWD/bin/toolkit" ~/.local/bin/toolkit`。

## 测试

```bash
cargo test --workspace          # 核心库单测 + HTTP/运行器/challenge 集成测试 + 单二进制契约测试
python3 selftest/smoke.py       # 端到端链路（本地 PHP 靶站；6 个 case 全跑）
python3 selftest/smoke.py --ci  # CI 子集：--only curl,shell（只需 php-cli 与 curl）
python3 selftest/smoke.py --only curl,shell
```

CI（GitHub Actions）在每次 push/PR 运行：`node --check web/app.js`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo build --release`（含 Tauri 桌面壳）、无 python3 PATH 的二进制验证、`smoke.py --ci`。

> `selftest/smoke.py` 是端口/HTTP 级黑盒脚本；应用本身与其余测试都不依赖 Python（`tools.toml` 里的「静态服务」条目仍是包装外部命令 `python3 -m http.server`，按零改动契约保留）。

## 题目脚手架

`new-challenge` / `test-challenge` 已并入同一个二进制（`bin/toolkit` 转发）：

```bash
bin/toolkit new-challenge demo --cat pwn     # 生成 ./demo（默认目录 = ./<题目名>）
cp demo/flag.txt.example demo/flag.txt   # 填真 flag；flag.txt 已被 .gitignore 忽略
bin/toolkit test-challenge demo              # compose up → 探端口 → 无论成败 down -v
```

分类：`pwn`（socat 挂编译二进制）、`web`（python:slim HTTP）、`crypto` / `misc`（python:slim TCP）、`reverse`（HTTP 发二进制 + 口令换 flag）。生成物、输出行、参数错误文案与旧 `challenge.py` 逐字节一致（5 分类树 `diff -r` 与权限/输出核对）。

- 生成物齐套：`Dockerfile`、`docker-compose.yml`、`challenge.json`、`flag.txt.example`、`.gitignore`、`README.md`、`src/`。
- `FLAG` 只在 compose 运行时注入，Dockerfile 不写 `ENV`/`ARG`；服务按 `GZCTF_FLAG` → `FLAG` 读取（前者由 GZCTF 动态容器平台注入）。
- `challenge.json` 对齐 GZCTF 表单：标题/分类/类型/Flag 模板/分值/镜像/内存/CPU/存储/端口/附件；上传与启用留在 GZCTF 后台人工做。
- `test-challenge` 只验「起得来、端口通」，不解题；优先 `docker compose`，没有则退到 `docker-compose`，两者都缺会明确报错并以退出码 3 结束；失败也 teardown；`flag.txt` > `FLAG` env > 自测占位。
- 纯生成：无状态、无计分、不调用 GZCTF API。

## 工具清单

| 分类 | 工具 | 定位 |
|---|---|---|
| 探测 | `curl` `whatweb` `httpx` `nmap` `katana` `waybackurls` `subfinder` `dnsx` `amass` `wafw00f` `arjun` | 手工请求、指纹、存活探测、爬站、历史 URL、子域资产、WAF 识别、隐藏参数 |
| 爆破 | `ffuf` `dirsearch` `gobuster` `feroxbuster` | 目录 / 子域 / 参数 |
| 漏洞利用 | `sqlmap` `nuclei` `dalfox` `fenjing` `jwt_tool` `phpggc` `php_filter_chain` `ysoserial` | SQLi、模板扫描、XSS、SSTI、JWT、PHP/Java 反序列化 |
| 本地/辅助 | `静态服务` `nc 监听` `自由命令` `新建题目` `题目自测` `CyberChef` | 起站、收 shell、任意命令、题目脚手架与冒烟、编解码 |

工具本体不迁移，`tools.toml` 仅记录调用方式。

## 添加工具

在 `tools.toml` 追加条目即可，无需改代码：

```toml
[[tool]]
id = "nikto"
name = "nikto"
category = "vuln"          # recon / brute / vuln / local
icon = "🕵️"
desc = "经典 Web 扫描器"
notes = "-Tuning 调整测试项；-ssl 走 https"
cmd = ["nikto"]
fields = [
  { flag = "-h", label = "目标", kind = "text", ph = "{{TARGET}}", tgt = true },
  { flag = "-Tuning", label = "测试项", kind = "text", ph = "123b" },
  { flag = "-ssl", label = "-ssl", kind = "bool" },
]
presets = [ { label = "常规扫描", args = "-h {{TARGET}} -Tuning 123b" } ]
```

校验语法后刷新页面即生效（热重载；解析失败保留旧配置并在 stderr 告警）：

```bash
python3 -c "import tomllib;d=tomllib.load(open('tools.toml','rb'));print(len(d['tool']),'tools ok')"
```

字段说明：

- `kind`：`text` / `textarea` / `select`(`options`) / `bool`(`default="1"` 勾上) / `combo`(`options_from="wordlists"`) / `number`。
- `flag` 留空 = 位置参数；`repeat = true` = 一行一个参数；`tgt = true` = 顶部目标自动填充（一个工具只标一个）。
- 管道/重定向用 `mode = "shell"` + 一个 `raw = true` 字段。
- `ok_codes = [0, 64]` 指定视为成功的退出码；`strip_proxy = true` 丢弃环境代理（内置 httpx 的 Python 工具用）。

完整 schema 见 `tools.toml` 文件头注释。

## 目录

```
Cargo.toml            # Cargo workspace（根）
crates/ctf-toolkit-core/  # Rust 核心库：注册表/命令拼装/运行器/HTTP API/题目脚手架/静态服务
src-tauri/            # 单二进制入口 `ctf-toolkit`：Tauri 桌面壳（无参数）+ 无 GUI CLI 分发
tools.toml            # 工具注册表（热重载、零改动 schema）
templates/challenges/ # 题目模板（common + pwn/web/crypto/misc/reverse）
web/                  # 前端（原生 JS，无构建步骤，原样保留）
wordlists/            # 字典（gitignored，fetch-vendor.sh 拉取）
vendor/cyberchef/     # 离线 CyberChef（gitignored）
scripts/              # fetch-vendor.sh / install-desktop.sh
bin/toolkit           # 仓库入口启动器（exec 构建产物）
selftest/             # smoke.py 端到端黑盒 + www 靶站
```

运行日志落在 `~/.local/state/ctf-toolkit/logs/`，历史记录在 `~/.local/state/ctf-toolkit/history.jsonl`，导出复制到 `~/ctf/evidence/<工具>/`。旧 Python 版本留下的日志/history 可直接被新二进制回放。

## 说明

- **安全**：服务仅绑定 `127.0.0.1`（绑定其他地址需显式 `--allow-remote`，否则 stderr 报错并退出码 2）；POST 要求 `X-Requested-By: toolkit` 头并校验 `Origin` 与 `Host` 同源，静态文件解析符号链接后限制在 `web/`、`vendor/` 内。请勿对外暴露。
- **仅限授权目标**。
- **热重载**：`tools.toml` 按 mtime 重读；解析失败则告警并继续使用旧配置。
- **状态清理**：运行日志保留最近 200 个；单个 run 的磁盘日志上限 32MB（超限只留尾部 8MB）；`history.jsonl` 超 400 条裁剪到 300；内存最多 40 个 run、每个最多 60000 行输出；同时最多 20 个进程在跑。
- **退出清理**：SIGTERM/SIGINT/关窗走同一清理路径：先 TERM 全部工具进程组，2s 后 KILL 兜底；清理期间重复 SIGTERM 不得打断；退出码 0。
- **桌面与命令行同一产物**：无参数进入 Tauri 桌面模式；带服务 flags（`--port/--no-browser/--host/--allow-remote`）或子命令进入无 GUI 模式。二进制搬出仓库时从可执行文件目录向上查找 `tools.toml`，找不到用 `TOOLKIT_ROOT` 指定。
- **回退**：本次 Rust 重写在 `rust-rewrite` 分支/PR；需要回退时 revert PR 或回到 `main` 历史即可恢复 Python 后端（`toolkit.py` / `challenge.py`）。

## 已知限制

| 事项 | 现状 |
|---|---|
| 无鉴权 | 仅靠回环 + 自定义头；同一台机器上的本地进程均可调用 API |
| 输出仅本地 | 未自动汇总命中结果成 writeup，导出为原始日志 |
| 无 worker 复用 | 多目标起多个独立进程，不共享 worker |
| 平台 | 仍然 POSIX/Linux（进程组信号、`start_new_session` 等价、`bash -lc`、`flock`） |
