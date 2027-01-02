# UI 视觉验收记录（ui-art-direction 第 8 节）

验收方式：真实 Firefox（Marionette / WebDriver，1440×900、1280×720、1366×768、1920×1080、1024×640、960×600，headless）+ 真实 `target/release/ctf-toolkit` 后端；全部截图来自实际渲染页面，未使用设计稿或占位图。Tauri 桌面壳另用 Xvfb + release 二进制实拍（见最终报告）。

## 第一轮：整体审查

对照截图：`before-initial.png`、`before-1280x720.png`。

- 结论：左侧导航 / 顶部上下文栏 / 配置区 / 终端四区构图成立，高信息密度、无渐变发光与无意义卡片，视觉焦点在终端与主运行按钮；配色符合低饱和石墨灰 + 柔和靛蓝。
- 发现的问题：
  1. 小窗口（≤1180px）把配置区叠在终端上方，1024×640 时终端仅 ~190px、960×600 时仅 ~158px，核心输出区被挤压。
  2. 多标签在空间不足时所有标签一起收缩，工具名被截成「自由…」；同一工具多目标时也没有短 id 区分。
  3. 命令预览 `max-height: 54px`，两行以上命令在栏内偏挤。
  4. Alert/Toast 位于右上角（top:60px），直接盖住命令预览栏与复制按钮，甚至拦截点击（WebDriver 报 `element click intercepted`）。
  5. 组件样式里仍散落十余处硬编码 hex（按钮 hover/active、终端状态行、滚动条等），未全部走 Design Tokens。

## 第二轮：细节审查

- 对齐/间距：配置头、字段标签、必填/可选 badge、预设 chips、附加参数、底部操作条间距遵循 4/8/12/16/24；终端工具栏图标 26px 命中区、行数/状态右对齐。
- 圆角/边框：面板 10px、输入/按钮 6px、chip/徽标胶囊，无大圆角卡片堆叠；焦点可见环 2px accent。
- 字体层级：工具标题 15px / 描述 11.5px / 字段 11.5px / 终端等宽 12.5px；命令预览与终端共用终端字体变量。
- 交互状态（用真实 pointer/keyboard 动作验证，不只读 CSS）：
  - Hover：`.btn.primary:hover` 背景 `rgb(160,174,255)`；导航工具 hover 背景 accent-soft；`matches(':hover')` 均为真。
  - Focus-visible：Tab 聚焦到侧栏折叠按钮时 outline `rgb(139,156,246) 2px`；输入框聚焦边框 accent + 2px accent-soft ring。
  - Disabled：停止/全部停止在无运行任务时禁用并降低不透明度；运行启动瞬间禁用运行按钮防重复提交。
  - Tooltip：hover/focus `[data-tip]` 元素显示自定义 tooltip（如「查找输出 (Ctrl+F)」「折叠侧栏」）；折叠侧栏时 tooltip 定位在图标右侧。
  - 动效：抽屉/弹窗/Toast/侧栏 140ms 过渡；`prefers-reduced-motion` 与设置内「减少动效」均将计算后的 transition-duration 降为 0.000001s。
- 本轮修复：所有 hex 收拢进 `:root` Token（含派生 `--term-*`、`--btn-*`、`--error-*` 等）；Toast 改为右下角且 `pointer-events: none`，不再遮挡/拦截操作；空 `.tmeta` 使用 `hidden` 不占 flex gap。

## 第三轮：实际使用审查

截图：`after-initial.png`、`after-1280x720.png`、`after-1024x640.png`、`after-960x600.png`、`after-error-toast.png`，以及 README 用图 `docs/images/toolkit-*.png`。

- 真实工具：curl 打本地 PHP 靶站流式回显（toolkit-main.png）；shell 输出 80–120 行流式文本；失败命令 `exit 2` 显示红色状态/标签点；无效工作目录触发 run 400，Toast + 右上状态区同时报错。
- 多任务：4/5 目标并行标签、独立缓冲与输出隔离、切换不串台；关闭标签、停止单任务、停止全部确认框（取消保留运行 / 确认后停止）均验证。
- 终端：向上滚动暂停跟底（新增行数 56→78 时 scrollTop 保持 0，出现「回到底部」按钮），点击/回到底部恢复跟底；查找 80 处匹配、Enter 下一个、Shift+Enter 上一个；换行开关、复制命令/输出、导出到 `~/ctf/evidence/`、清空确认。
- 历史：抽屉打开重新拉取，搜索过滤，分页加载 50→100，点击回放为 done 标签并可继续查找/复制/导出。
- 设置：字号 16px / 行高 1.9 / 系统等宽 / 舒适密度 / 侧栏折叠 / 记住工作目录 全部即时生效，刷新后 localStorage 恢复；重置偏好恢复默认并保留后端历史。
- 空状态 / 错误状态：初始空终端提示、历史空搜索提示、run 400 Toast、失败退出码红色状态、CyberChef vendor 缺失降级与重试按钮、`vendor` 临时存在时 iframe 正常加载（测试后已清理）。
- 尺寸：1280×720、1366×768、1920×1080、1024×640、960×600 全部 `scrollWidth == innerWidth`，无横向溢出；960×600 下终端高度 401px（修复前 158px）。
- 键盘：Ctrl/Cmd+Enter 运行、Ctrl/Cmd+K 搜索、Ctrl+F 查找、Esc 关弹层/抽屉/查找。

## 第四轮：主动改进与二次截图

| # | 问题（改前） | 改动 | 二次确认（改后） |
|---|---|---|---|
| 1 | 小窗上下堆叠，终端被压到 158–190px | ≤1180px 保持左右并排，配置区缩至 328/304px；仅 <880px 才兜底堆叠 | `before-1024x640.png` → `after-1024x640.png`、`before-960x600.png` → `after-960x600.png`；960×600 终端 401px，无溢出 |
| 2 | 标签被集体压缩截断、无短 id、空 meta 占位 | 标签 `flex: 0 0 auto` 不收缩、恢复 `#短id`、隐藏空耗时、标签栏横向滚动并在激活/缩放时把当前标签滚入可视区；≤1040px 收紧标签内边距 | `before-1280x720.png` → `after-1280x720.png`（当前标签完整可见） |
| 3 | Toast 盖住命令预览/复制按钮并拦截点击 | Toast 移至右下角、`pointer-events: none`、入场方向改自下而上 | `before-error-toast.png` → `after-error-toast.png`；真实点击复制在 Toast 存在时通过 |
| 4 | 命令预览两行以上偏挤 | `#cmdline` max-height 54→66px、行高 1.45、padding 6px | `docs/images/toolkit-tabs.png`、`after-960x600.png` 多行预览完整可读 |
| 5 | 组件散落硬编码颜色 | 全部收拢为 `:root` Design Tokens（含终端/按钮/Toast/滚动条派生 token） | 二次全量截图确认配色无变化；`grep` 非 token 声明外无 hex |

## 仍无法截图/视觉验收的项目（如实说明）

- **输入法/中文候选框**：headless Firefox 无 IME，不声称验证。
- **本机安装 Inter / JetBrains Mono 时的真实字体渲染**：测试环境未装这两款字体，截图显示的是 system-ui / 等宽回退栈；只能确认 font stack 设置正确。
- **动效时间曲线的主观流畅度**：验证了计算样式与 `prefers-reduced-motion` 生效，未录制视频评估观感。
- **Tauri WebKitGTK 内的 hover/focus/tooltip 实际绘制**：桌面模式只实拍了窗口加载新 UI、单实例与关闭无孤儿进程；交互态均在 Firefox 中验证。
- **剪贴板真实粘贴结果**：通过真实点击触发 `已复制到剪贴板` Toast，但未在外部应用里粘贴核对内容。
- **原生滚动条外观**：Xvfb/Firefox headless 下滚动条样式与真实桌面环境（GTK/WebKit）可能有差异。

---

# 第二轮返工：PR #3 反馈「低对比度 + 全中文界面」

触发：Xendr1a 看完 PR #3 后反馈「我感觉好难看，我喜欢低对比度」，随后追加「两个都要」：同一分支 `ui-redesign` / 同一 PR #3 把界面文案全部改成简体中文。功能、布局结构、交互逻辑、API、Rust 代码均未改动；改动范围仍为 `web/**`、`docs/images/**`、`README.md`。

## 改前问题

- **对比过硬**：`#111318` 底 + `#E1E5EC` 正文（面板上 13.38:1）+ `#2A303A` 描边 + `#8B9CF6` 亮蓝紫强调，深底/亮字/亮边形成高对比 dashboard 观感；终端为近纯黑 `#0C0F13` + `#D5DCE6`（13.91:1）。
- **层次靠描边而不是明度**：surface 差分小但边框明显，面板、输入框、chip、notes、tab 都有独立描边；导航激活态还有 2px 亮色竖条。
- **小字与提示偏暗**：`--text-dim #6B7482` 在 `panel-elevated` 上只有 3.26:1（低于 AA 4.5）；终端空状态提示 `#5D6775` 在终端底上 3.35:1。低对比度方向下如果不处理会直接「糊掉」。
- **原生控件未收口**：范围滑块直接使用浏览器默认高亮轨道/滑块（截图可见近白色轨道），与低对比度界面冲突。
- **状态文案混用**：终端工具栏/历史仍显示 `running`、`done`、`rc=0`、`s`、`h/m/s`；历史时间为浏览器默认英文格式（AM/PM）；设置分组标题为 Appearance/Terminal/General/Storage/About，品牌副标题为 Security Workbench。

## 设计方向与 token 对照

方向：**低对比度、柔和、克制** —— 压平表面明度差、边框改为低 alpha 线、层次优先用留白/字重/轻微明度/选中底色；强调色降饱和为灰蓝靛，只用于交互/选中/主按钮；状态色降饱和但保留绿/黄/红色相区分；终端使用接近面板的柔和深底，不再是近纯黑。

| Token | 改前 | 改后 | 说明 |
|---|---|---|---|
| `--app-bg` | `#111318` | `#16181D` | 应用底色，略抬升、去纯黑 |
| `--sidebar-bg` | `#15181E` | `#1A1D23` | 与主区差分收小 |
| `--panel-bg` | `#191D24` | `#1B1E24` | 面板底色 |
| `--panel-elevated` | `#20252D` | `#20232A` | 输入/控件/浮层 |
| `--border` | `#2A303A` | `rgba(255,255,255,.06)`（面板上 ≈ `#292C31`） | 低 alpha 柔和线 |
| `--border-soft` | `#232932` | `rgba(255,255,255,.04)` | 分割线/结构线 |
| `--border-strong` | `#363E4B` | `rgba(255,255,255,.10)`（≈ `#32343A`） | 悬停/浮层边界 |
| `--text-primary` | `#E1E5EC` | `#B8BFCC` | 柔和中浅灰（面板 9.03:1） |
| `--text-secondary` | `#929BAA` | `#8A93A2` | 次级文字（5.39:1） |
| `--text-dim` | `#6B7482` | `#828B9A` | 占位/提示，抬到 AA（4.58:1 于 elevated） |
| `--text-nav` / `--text-code` | `#C3CAD6` / `#B7C3D6` | `#B0B7C4` / `#A9B2C0` | 导航/命令预览 |
| `--accent` / `--accent-hover` / `--accent-active` | `#8B9CF6` / `#A0AEFF` / `#7E8FE8` | `#8693C9` / `#93A0D0` / `#7784B7` | 灰蓝靛，降饱和 |
| `--accent-soft` / `--accent-border` | `rgba(139,156,246,.13)` / `.42` | `rgba(134,147,201,.11)` / `.28` | 选中态更轻 |
| `--focus-ring` / `--focus-soft` | 复用 accent / accent-soft | `#96A2CE` / `rgba(150,162,206,.22)` | 焦点环保持清晰（6.64:1） |
| `--success` / `--warning` / `--error` | `#8EBFA3` / `#D9B783` / `#D99A9A` | `#8FAE9C` / `#C2AB8A` / `#C99A9A` | 降饱和，保留色相区分 |
| `--term-bg` / `--term-fg` | `#0C0F13` / `#D5DCE6` | `#171A1F` / `#B6BDC9` | 接近面板的柔和终端底 + 中浅灰正文 |
| `--term-hint` / `--term-ok` / `--term-err` | `#5D6775` / `#A5CEB5` / `#E3A6A6` | `#7F8897` / `#8FAE9C` / `#C99A9A` | 空状态可读 + 状态柔和 |
| `--ink-on-accent` | `#101319` | `#14161C` | 主按钮文字 |
| `--tooltip-bg` | `#0D1014` | `#15181D` | 浮层底色 |
| 阴影/遮罩 | 0.45–0.62 黑 + 大扩散 | `--shadow-*` 0.28–0.38 + 遮罩 0.58 | 浮层更轻 |
| 悬停/内嵌底色 | 多处 `rgba(255,255,255,.045/.012)` | `--hover-bg` `.035` / `--hover-bg-soft` `.022` / `--surface-inset` `.018` | 全部收拢为 token |

补充：`--text-dim` 在面板/侧栏/终端上均 ≥4.5，仅在 `panel-elevated` 上 4.58 也达 AA；`--border`/`--border-strong` 对比度刻意保持 ≈1.19/1.34，仅作辅助层次，不承担文字或唯一状态区分；focus/选中/状态另有高对比文本或 2px focus ring。

## 实际对比度表（WCAG 2 相对亮度公式，脚本计算）

| 组合（前景 / 背景） | 改前（色值 → 对比度） | 改后（色值 → 对比度） | 说明 |
|---|---|---|---|
| text-primary / panel-bg | `#E1E5EC` on `#191D24` → **13.38:1** | `#B8BFCC` on `#1B1E24` → **9.03:1** | 正文，≥4.5 AA |
| text-primary / panel-elevated | `#E1E5EC` on `#20252D` → **12.19:1** | `#B8BFCC` on `#20232A` → **8.51:1** | 正文，≥4.5 AA |
| text-primary / app-bg | `#E1E5EC` on `#111318` → **14.71:1** | `#B8BFCC` on `#16181D` → **9.61:1** | 正文，≥4.5 AA |
| text-primary / term-bg | `#E1E5EC` on `#0C0F13` → **15.2:1** | `#B8BFCC` on `#171A1F` → **9.44:1** | 正文，≥4.5 AA |
| text-secondary / panel-bg | `#929BAA` on `#191D24` → **6.03:1** | `#8A93A2` on `#1B1E24` → **5.39:1** | 次级文本，≥4.5 AA |
| text-secondary / panel-elevated | `#929BAA` on `#20252D` → **5.49:1** | `#8A93A2` on `#20232A` → **5.07:1** | 次级文本，≥4.5 AA |
| text-dim / panel-bg | `#6B7482` on `#191D24` → **3.58:1** | `#828B9A` on `#1B1E24` → **4.86:1** | 占位/提示，小字 ≥4.5 |
| text-dim / panel-elevated | `#6B7482` on `#20252D` → **3.26:1** | `#828B9A` on `#20232A` → **4.58:1** | 占位/提示，小字 ≥4.5 |
| text-nav / sidebar-bg | `#C3CAD6` on `#15181E` → **10.78:1** | `#B0B7C4` on `#1A1D23` → **8.37:1** | 导航 |
| text-code / panel-bg | `#B7C3D6` on `#191D24` → **9.49:1** | `#A9B2C0` on `#1B1E24` → **7.8:1** | 命令预览 |
| accent / panel-bg | `#8B9CF6` on `#191D24` → **6.59:1** | `#8693C9` on `#1B1E24` → **5.59:1** | 强调色/选中态 |
| accent / panel-elevated | `#8B9CF6` on `#20252D` → **6.0:1** | `#8693C9` on `#20232A` → **5.27:1** | 强调色 |
| term-fg / term-bg | `#D5DCE6` on `#0C0F13` → **13.91:1** | `#B6BDC9` on `#171A1F` → **9.23:1** | 终端正文 |
| term-hint / term-bg | `#5D6775` on `#0C0F13` → **3.35:1** | `#7F8897` on `#171A1F` → **4.88:1** | 终端空状态提示 |
| term-ok / term-bg | `#A5CEB5` on `#0C0F13` → **11.06:1** | `#8FAE9C` on `#171A1F` → **7.23:1** | 终端成功 |
| term-err / term-bg | `#E3A6A6` on `#0C0F13` → **9.39:1** | `#C99A9A` on `#171A1F` → **7.12:1** | 终端失败 |
| success / panel-bg | `#8EBFA3` on `#191D24` → **8.15:1** | `#8FAE9C` on `#1B1E24` → **6.92:1** | 状态色（色相可辨） |
| warning / panel-bg | `#D9B783` on `#191D24` → **8.89:1** | `#C2AB8A` on `#1B1E24` → **7.54:1** | 状态色（色相可辨） |
| error / panel-bg | `#D99A9A` on `#191D24` → **7.27:1** | `#C99A9A` on `#1B1E24` → **6.82:1** | 状态色（色相可辨） |
| ink-on-accent / accent（主按钮） | `#101319` on `#8B9CF6` → **7.25:1** | `#14161C` on `#8693C9` → **6.05:1** | ≥4.5 AA |
| ink-on-accent / accent-hover（悬停） | `#101319` on `#A0AEFF` → **8.85:1** | `#14161C` on `#93A0D0` → **7.04:1** | ≥4.5 AA |
| ink-on-accent / accent-active（按下） | `#101319` on `#7E8FE8` → **6.18:1** | `#14161C` on `#7784B7` → **4.97:1** | ≥4.5 AA |
| text-primary / 选中态（panel+accent-soft） | `#E1E5EC` on `#282E3F` → **10.7:1** | `#B8BFCC` on `#272B36` → **7.65:1** | 选中项标题 |
| text-secondary / 选中态 | `#929BAA` on `#282E3F` → **4.82:1** | `#8A93A2` on `#272B36` → **4.56:1** | 选中项元信息 |
| accent / 选中态 | `#8B9CF6` on `#282E3F` → **5.27:1** | `#8693C9` on `#272B36` → **4.73:1** | 选中图标/强调 |
| success / success-soft（面板上） | `#8EBFA3` on `#273033` → **6.51:1** | `#8FAE9C` on `#282E31` → **5.71:1** | 状态徽标 |
| warning / warning-soft（面板上） | `#D9B783` on `#302F2F` → **7.02:1** | `#C2AB8A` on `#2C2C2E` → **6.3:1** | 状态徽标 |
| error / error-soft（面板上） | `#D99A9A` on `#302C32` → **5.9:1** | `#C99A9A` on `#2C2A30` → **5.79:1** | 状态徽标 |
| focus-ring / panel-bg（2px） | `#8B9CF6` on `#191D24` → **6.59:1** | `#96A2CE` on `#1B1E24` → **6.64:1** | 非文本焦点 ≥3 |
| focus-ring / panel-elevated（2px） | `#8B9CF6` on `#20252D` → **6.0:1** | `#96A2CE` on `#20232A` → **6.26:1** | 非文本焦点 ≥3 |
| border / panel-bg（非文本边界） | `#2A303A` on `#191D24` → **1.27:1** | `rgba(255,255,255,.06)`→`#292C31` on `#1B1E24` → **1.19:1** | 仅辅助层次 |
| border-strong / panel-bg | `#363E4B` on `#191D24` → **1.57:1** | `rgba(255,255,255,.10)`→`#32343A` on `#1B1E24` → **1.34:1** | 悬停/浮层边界 |

结论：正文/主按钮/强调/状态/终端全部满足 WCAG AA（≥4.5:1，非文本焦点 ≥3:1）；旧版 `text-dim`、`term-hint` 不足 4.5 的问题一并修复；只有边框作为低对比层次辅助低于 3:1，不承担文字或唯一状态区分。

## 本轮视觉/交互改动

- **表面与边框**：应用/侧栏/面板/浮层改近邻色阶；`--border` 从实色改为 `rgba(255,255,255,.06)`，结构分割线用 `.04`，浮层边界 `.10`；侧栏/顶栏/面板头尾/抽屉/弹窗分隔统一 `--border-soft`。阴影与遮罩整体减淡（`--shadow-*`、`--overlay-bg`）。
- **去噪**：移除导航激活态左侧 2px 亮条（改由选中底色 + 弱 accent-border + 图标强调表达）；移除 notes 的左侧 accent 竖线（改为 `--surface-inset` + `--border-soft` 的轻容器）；`.adv`、chips、tabs、inputs、badges、status-badge 边框降到低 alpha。
- **控件**：自定义 range 轨道/滑块（`--scroll-thumb-hover` 轨道、`--accent` 滑块与 `::-moz-range-progress`，不再出现浏览器白色轨道）；select 箭头改为 CSS 渐变（无 data-URI 硬编码颜色）；主按钮快捷键 `kbd` 提高不透明度（0.7→0.88）与字号（9.5→10px）。
- **可读性**：`--text-dim`、`--term-hint` 提亮到 AA；选中 tab 的 `#短id`/耗时改用 secondary；小号功能文字（品牌副标题、顶栏标签、命令预览标签、设置分组标题/说明、只读 badge、About 值）提升到 10–12px，避免低对比下糊。
- **中文化**（同 PR #3）：品牌副标题「安全工作台」；设置分组/说明/选项全中文（外观/终端/通用/存储/关于、等宽字体、浏览器本地存储、系统「减少动态效果」）；状态映射统一走 `statusLabel()`（运行中/完成/失败/已停止/错误）；耗时统一「秒」、退出码「退出码 N」、历史 `rc=` → `退出码`、运行时长 `h/m/s` →「小时/分/秒」、历史时间用 `zh-CN` 24 小时格式；`aria-label`/`data-tip`/空状态/Toast/确认框/错误文案逐条核对。
- **保留不翻**：`CTF Toolkit` 产品名、工具名/描述/参数 label/flag/hint/notes（来自 `tools.toml`）、工具 id、命令与终端输出、路径/文件名/环境变量/命令示例、URL、版本号、快捷键符号（Ctrl/Shift/Enter/Esc 等）、字体名 `JetBrains Mono`、`Rust`/`Tauri`/`cyberchef` 等产品与技术名；后端追加的终端状态行 `[退出码 N] done · 耗时 …s` 属于终端输出，保持原样（后端测试断言该格式）。
- **参考工具**：`ui-ux-pro-max` 的 color 域查询返回开发者工具高对比色板（如 `#0F172A + #F8FAFC`），与「低对比度」明确方向冲突，未照搬，按其检查项（语义 token、对比度、焦点、禁用态）手工建立色板并实测。`impeccable detect --json --changed` 修复后剩余：`cramped-padding`（搜索框为单行输入，上下不留 padding，判定为启发式误报）、`overused-font`（Inter 为任务书指定字体栈）、`em-dash-overuse`（中文文案「——」）；`low-contrast` 与 `undersized-ui-text` 已清零。

## 第三轮视觉验收：改前/改后截图

所有改前/改后均为真实 Firefox（Marionette headless）渲染，真实后端；截图在 `docs/images/ui-review/`：

| 场景 | 改前（高对比） | 改后（低对比 + 中文） |
|---|---|---|
| 主界面 1440×900 | `lowcontrast-before-main.png` | `lowcontrast-after-main.png`（README 用图 `docs/images/toolkit-main.png`） |
| 1366×768 | `lowcontrast-before-1366x768.png` | `lowcontrast-after-1366x768.png` |
| 小窗 960×600 | `lowcontrast-before-960x600.png` | `lowcontrast-after-960x600.png`（README 用图 `docs/images/toolkit-responsive-960x600.png`） |
| 设置对话框（终端组） | `lowcontrast-before-settings.png` | `lowcontrast-after-settings.png`（README 用图 `docs/images/toolkit-settings.png`）+ `lowcontrast-after-960-settings.png` |
| 多任务 + 终端输出 | `lowcontrast-before-task.png` | `lowcontrast-after-task.png`（README 用图 `docs/images/toolkit-tabs.png`） |
| 历史抽屉 | `lowcontrast-before-history.png` | `lowcontrast-after-history.png`（README 用图 `docs/images/toolkit-history.png`） |
| CyberChef 降级 | 旧 `toolkit-chef.png` | `docs/images/toolkit-chef.png`（重拍） |

## 第四轮：主动改进与二次确认

| # | 发现的问题 | 改动 | 二次确认 |
|---|---|---|---|
| 1 | 旧 `text-dim`（3.26–3.58:1）与 `term-hint`（3.35:1）不足以读清，低对比方向下会糊 | 提亮到 `#828B9A` / `#7F8897`，实测 4.58–4.88:1；终端/占位文字在截图中可读 | 对比度表 + `lowcontrast-after-main.png`、`lowcontrast-after-task.png` |
| 2 | 设置里的 range 轨道/滑块仍用原生高对比白色，与环境割裂 | 自定义轨道/滑块颜色到 token，去掉浏览器默认白轨 | `lowcontrast-before-settings.png` → `lowcontrast-after-settings.png`（滑块与轨道都压到灰蓝系） |
| 3 | 选中态左侧亮竖条 + notes 左侧 accent 线造成「盒子套盒子」与尖锐感 | 移除竖线，改用选中底色/弱边框/图标色；notes 改轻容器；结构分割线统一 `.04` alpha | `lowcontrast-before-main.png` → `lowcontrast-after-main.png`、`lowcontrast-after-history.png` |
| 4 | 低对比度导致部分 9–10.5px 标签与按钮快捷键偏小/偏淡 | 小字提到 10–12px；`btn.primary kbd` 透明度 0.7→0.88、字号 10px；`impeccable detect` 低对比/小字告警清零 | 二次截图 + detect JSON（`low-contrast`/`undersized-ui-text` 0 条） |
| 5 | 状态/时间/单位仍混用英文内部值（`done`、`rc=0`、`s`、AM/PM、Appearance 等） | 用 `statusLabel()` 映射、中文单位与 `zh-CN` 24 小时时间；设置分组/选项/说明全中文 | `lowcontrast-after-task.png`、`lowcontrast-after-history.png`、`lowcontrast-after-settings.png`；DOM 读取 `完成 · 退出码 0 · 0 秒`、`2026/12/31 19:06:12` |

### 真实使用复查

- 1440×900 / 1366×768 / 960×600：`document.documentElement.scrollWidth - innerWidth == 0`，无横向溢出；960×600 终端可读区高度 456px；960×600 设置弹窗 760×546 无内部溢出/滚动条。
- 功能未回归（Firefox 实测）：真实 curl 请求本地 PHP 靶站并流式回显；shell 多目标 3 标签并行、独立缓冲、完成状态；停止单任务、停止全部确认（取消保留运行、确认后停止 1 个任务）；历史打开重拉、搜索 `ligne` 过滤 2 条、点击回放为完成标签；设置终端字号 16px 刷新后保持；iframe CyberChef 缺失降级提示正常。此前轮次已验证的复制/导出/清空/查找/分页/收藏/最近/拖拽无关项未改代码路径。
- 浏览器读取计算样式：`body` 背景 `rgb(22,24,29)`、正文 `rgb(184,191,204)`；面板 `rgb(27,30,36)`；终端 `rgb(23,26,31)`；输入 `rgb(32,35,42)`；主按钮 `rgb(134,147,201)`；键盘 Tab 焦点 outline `rgb(150,162,206) solid 2px`（offset 2px）；主按钮 hover `rgb(147,160,208)`；range 轨道 `rgb(54,59,69)`。

### 仍无法截图/未验证项（如实说明）

- **中文 IME 候选框**：headless Firefox 无输入法；仅验证文本渲染与布局，不声称验证候选框。
- **Inter / JetBrains Mono 真实字体**：测试机未安装，截图为 Noto/system 回退；字体栈与设置切换已验证。
- **长期阅读舒适度与动效观感**：靠对比度计算与静态截图；未做长时间人因测试/录屏评审。
- **Tauri WebKitGTK 内的交互态**：桌面壳仅实拍加载新 UI、单实例与关闭清理；hover/focus/range 的绘制在 Firefox 验证，WebKitGTK 视觉差异未逐项截图。
- **`impeccable detect` 剩余项**：搜索框上下无 padding、Inter 字体、中文 em-dash 为已说明的启发式告警/任务书指定，不作修改。

---

# 第三轮返工：方向 A · Lavender Mist（PR #3 / ui-redesign）

触发：Xendr1a 选定两套设计稿中的 **方向 A · Lavender Mist（奶白纸感工作台）**，要求把设计稿全量落到真实应用。实现范围仅 `web/index.html`、`web/style.css`、`web/app.js`、`docs/images/**`、`README.md`；API、Rust 后端、`tools.toml`、模板、脚本、CI 均未改。界面仍为全中文，工具名/工具描述/参数名/命令/终端输出保持原样。

## 本轮方向与设计系统

- **气质**：奶白纸面 + 雾紫强调 + 淡粉小点缀；层次靠留白、发丝线、字重与轻微明度差，而不是重描边和卡片盒。终端是 `#F7F2FA` 淡紫纸底代码块，不再是黑底终端。
- **字体**：标题/应用名/工具名/弹窗标题/面板标题 `Noto Serif CJK SC / Noto Serif SC / Songti SC / STSong / Georgia`（本机无 `LXGW WenKai`，截图显示 `Noto Serif CJK SC`）；UI 无衬线 `Noto Sans CJK SC / Noto Sans SC / PingFang SC / Microsoft YaHei / system-ui`；等宽 `JetBrains Mono / Cascadia Code / DejaVu Sans Mono / ui-monospace`。全部 CSS font stack，无网络字体/CDN。
- **字号**：工具标题 28px/600；描述 12px/1.7；字段标签 11.5px；输入 12px（等宽 11.5px）；终端默认 12px / 行高 1.78；标签与强调 11.5–12.5px；元信息 10–10.5px；面板标题 19px，弹窗标题 20px。
- **间距与圆角**：4/8/12/16/24；输入/按钮/导航 6–8px，终端与预览块 10px，弹窗 14px；无大圆角卡片堆叠。
- **全部 token 收拢 `:root`**：`web/style.css` 中 `:root` 之外无裸 hex/rgba（已 grep 校验）；hover/active/disabled/focus、终端语法色、阴影、遮罩、滚动条均走变量。
- **图标**：沿用项目内联线性 SVG 图标（无外部图标库），当前工具/分类/操作图标沿用原有映射；折叠为图标栏时保留 tooltip。

### Token 对照（方向 A，实际落地值）

| Token | Hex | 用途 | 对比度实测（WCAG 2） |
|---|---|---|---|
| `--paper` | `#FCFAFD` | 页面纸底 | — |
| `--surface` | `#FFFDFF` | 弹窗、输入 focus 底 | ink `12.05:1` |
| `--sidebar-bg` | `#FAF8FC` | 侧栏 | ink `11.56:1`；ink-2 `5.63:1` |
| `--wash` | `#F5F0F9` | 输入/搜索/悬停/选中底 | ink `10.87:1`；ink-2 `5.30:1`；占位 `4.99:1` |
| `--wash-deep` | `#EFE9F5` | 输入 hover | — |
| `--code-bg` / `--term-bg` | `#F7F2FA` | 终端与预览纸底 | term-fg `9.71:1`；term-muted `5.39:1` |
| `--ink` | `#393340` | 正文/标题 | `11.75:1` on paper |
| `--ink-2` | `#6B5F78` | 次级文字/元信息/hint | `5.73:1` on paper；`5.39:1` on term-bg |
| `--ink-3` | `#6F637C` | 占位符（wash 上） | `4.99:1` on wash |
| `--accent` | `#78668F` | 强调/焦点环/主按钮/选中 | `4.94:1` on paper；主按钮白字 `5.07:1` |
| `--accent-hover` | `#604C78` | hover/active/选中项文字 | `7.22:1` on paper；`6.11:1` on accent-wash；主按钮 hover `7.40:1` |
| `--accent-wash` | `#EDE5F4` | 选中/激活/图标底 | accent-hover `6.11:1` |
| `--accent-soft` | `#D5C8E1` | 柔和装饰/当前查找标记 | 非文字 |
| `--warm` | `#B2768E` | 淡粉：圆点、fav、运行标记 | `3.44:1` on paper（装饰/非文字，≥3:1） |
| `--rose-ink` | `#8F5B72` | 危险操作文字/状态错误 | `5.18:1` on paper；`4.67:1` on rose-wash |
| `--rose-wash` | `#F8ECF1` | 危险 hover / 淡粉底 | rose-ink `4.67:1` |
| `--rule` / `--rule-strong` | `#ECE5F1` / `#DCD1E5` | 发丝线 / 较强输入线 | 非文字（约 1.19–1.42:1） |
| `--focus-ring` | `#78668F` | 2px 焦点环（offset 2px） | `4.94:1` on paper；`5.07:1` on surface |
| `--term-fg` | `#433A50` | 终端正文 | `9.71:1` on `#F7F2FA` |
| `--term-line` | `#756A82` | 行号（aria-hidden、user-select:none） | `4.60:1` on `#F7F2FA` |
| `--term-green` | `#4F7564` | 200 OK / 成功 | `4.69:1` |
| `--term-rose` | `#965A72` | JSON 字符串 / 失败行 | `4.76:1` |
| `--term-accent` | `#6E5A87` | 响应头/JSON key/数字 | `5.48:1` |
| `--term-mark-bg` | `#F7DDE5` | 查找高亮底 | ink `9.54:1` |
| `--selection-bg` | `#E7DCEF` | 文本选择 | ink `9.23:1` |
| `--ok / --warn / --danger` | `#4E7562 / #8A6D3F / #8F5B72` | 成功/警告/错误 | `5.00 / 4.66 / 5.18:1` on paper |

终端空状态提示 `#6B5F78` on `#F7F2FA` 为 `5.39:1`；查找当前项 `--accent-soft` 底 + ink 约 `7.5:1`。所有正文、次级、占位、终端状态、按钮、焦点均 ≥4.5:1（非文字装饰与发丝线除外，已注明）。

## 实际落地改动

### 布局与组件

- **App shell**：侧栏 232px（`#app.sidebar-collapsed` 64px 图标栏，JS 在 <1100px 自动折叠、可手动展开）；顶栏 58px（面包屑 `分类 / 工具名` 由 JS 输出 `<span>`，目标/工作目录改为 wash 填充的轻量上下文框，运行状态为淡粉圆点 + `N 个任务运行中`）；主区配置 360px + 输出自适应。
- **侧栏**：品牌区改用衬线 `CTF Toolkit` + 安全副标题；搜索框 wash + `Ctrl K`；收藏/最近使用/分类统一安静列表，分类头保留图标、计数与折叠箭头；展开时工具行只显示名称（去掉重复小图标），当前工具 wash 底 + 雾紫加粗 + 淡粉圆点；折叠后显示工具图标 + tooltip。历史/设置入口在底部。
- **工具配置**：隐藏旧 `.tool-ic` 方块，工具名改为 28px 衬线；预设行与「预设」标签同一行 chips；字段标签 cap 化（flag 小 mono、必填为淡粉点 + 文字、可选为轻灰文字）；输入/文本域为 wash 无边框填充、focus 时白底 + 雾紫边 + 3px 柔环；短 hint（如「一行一个」）内联到标签行右侧，长 hint 留在字段下；布尔项 wash 平铺；高级参数为发丝线 `<details>`（默认折叠，命中预设自动展开）；notes 去掉盒子，加淡粉「提示」前缀；附加参数独立区块；底部运行栏主按钮雾紫，停止/全部停止为安静文字按钮（禁用 0.38 不透明度）。
- **命令预览 / 任务标签**：命令预览透明纸面 + 淡粉 `$` 与可点击复制；多标签改为纸面下划线式（激活标签白底 + 2px 雾紫下划线；状态点 + 短 id + 中文状态 + 耗时 + 关闭），JS 增加 `.tstate`（运行中/完成/失败/已停止/错误）；窄屏隐藏 id/状态/耗时，保留名称与关闭；标签栏横向滚动并在激活/缩放时把当前标签滚入视野。
- **终端**：`.terminal-wrap` 为 `#F7F2FA` 纸块（1px 发丝线 + 10px 圆角）；输出改为逐逻辑行 DOM `.term-line` + 左侧行号 gutter（`.no`，`aria-hidden`、`user-select:none`），文本在 `.txt`；支持 `--term-font-size/--term-line-height/--term-font` 设置、换行（`nowrap` 横向滚动）、查找高亮/当前项、自动滚动暂停与回到底部、⚠ 丢弃行 note、`✓/✗` 状态着色、轻量语法着色（HTTP 状态、响应头、JSON 字符串/key/数字；查找模式退回 `<mark>` 高亮）；底部 `.term-status` 显示真实状态（完成/失败/运行中/退出码/秒）与「输出结束」。
- **设置对话框**：820px 纸面弹窗；左 178px 分组导航（外观/终端/通用/存储/关于），右面板 19px 衬线标题 + 发丝线行；滑杆改自定义 3px 轨道（Firefox progress 与 WebKit `--pct` 渐变填充）与圆形拇指；新增「显示行号」设置；终端预览为 `#F7F2FA` 纸底；外观/通用/存储/关于同步保留，重置偏好后恢复默认（含行号开启）。
- **历史抽屉**：600px 纸面抽屉，衬线标题 + 计数，搜索 wash 框，条目为发丝线分隔（无卡片边框），状态改为彩色圆点 + 中文状态，命令等宽、元信息 10.5px；点击回放成已完成标签。
- **确认框 / Toast / Tooltip / 错误态**：确认框纸面化（危险按钮 rose-ink 填充，安全操作 accent）；Toast 纸面卡片右下角不拦截点击，状态图标用 ok/rose/warn/accent；Tooltip 改为墨色底 + 纸白字；fatal/错误/空状态均走 paper/wash token。
- **Chef 降级**：`.chef-state` 使用 wash 纸面 + 1px 发丝线，衬线标题「离线 CyberChef 资源未就绪」，命令示例等宽；iframe 仍走 `#FFFFFF` 白底 + 发丝线。

### 终端行号与行为保持

- 行号是独立 `<span class="no" aria-hidden="true">`，不进入 `r.lines`；**复制输出**走 `outText(r)`、**导出**走后端 `/api/export`，均不包含行号；**查找**逐行 `<mark>` 高亮，计数与上下跳转沿用原逻辑；**自动滚动**、**清空**、**回到底部**、**换行**均按 `.term-line` 重排后验证；**丢行**时 note 行不编号，实际行号从 `dropped + 1` 开始。
- 设置「显示行号」默认开启，关闭后 `body.no-line-numbers` 隐藏行号并恢复无 gutter 的左内边距；已做刷新持久化与重置验证。
- 大输出验证：`seq 1 4050`（4050 行）在真实后端运行，页面保留 4000 行 + 1 条 note（4051 行 / +51 未显示），首行号 `52`、末行号 `4051`，行号与文本一致，自动滚到底部；DOM 4001 行，运行到完成约 0.34s（含现有轮询/渲染流程）。
- 后端在输出末尾追加的 `[退出码 N] done · 耗时 …s` 保持原样显示（终端输出，功能文案不翻）；仅对其前置换行做显示归一化，避免行号落在空行上。

### 本轮 JS 改动（仅展示/本地偏好相关）

- `DEFAULT_PREFS` / `loadPrefs` / `applyPrefs`：新增 `lineNumbers`（默认 true）；终端默认字号/行高调整为 A 稿 12px / 1.78；`body.no-line-numbers`。
- `selectTool`：面包屑输出分类/工具 span；`fieldEl`：短 hint 内联到标签行、占位符 `{{TARGET}}`/`{{ROOT}}` 显示替换为可读示例；`updatePill`：改为 `N 个任务运行中`。
- `renderTabs` / `updateTabElapsed`：标签增加中文状态 `.tstate`；`.tmeta` 仍显示耗时。
- 终端：`renderOut` / `appendOut` 改为逐行 `.term-line` 渲染（行号 + 文本 + 语法着色/查找 `<mark>`），移除旧 `buildOutFragment`；`syncRunbar` / `closeTab` 控制 `#termEnd`；`openFind`/`closeFind` 切换查找按钮 `is-on`。
- 设置：`syncSettingsUI`/`bindSettingsControls` 增加 `setLineNumbers` 与 range `--pct` 同步；`termLineHeight` 步长改为 0.01 以完整保存 1.78。

## 截图（真实应用，Firefox headless；Tauri 为 Xvfb 实拍）

| 场景 | 改前（a957ecf 暗色） | 改后（Lavender Mist） |
|---|---|---|
| 1440×900 主界面（curl 真实输出，含收藏/最近/折叠分类） | `lavender-before-main.png` | `lavender-after-main.png`（README `docs/images/toolkit-main.png`） |
| 1366×768 | `lavender-before-1366x768.png` | `lavender-after-1366x768.png` |
| 1280×720 / 1024×640 | 旧 `after-1280x720.png` / `after-1024x640.png` | `lavender-after-1280x720.png` / `lavender-after-1024x640.png` |
| 小窗 960×600 | `lavender-before-960x600.png` | `lavender-after-960x600.png`（README `docs/images/toolkit-responsive-960x600.png`） |
| 设置对话框（终端组 + 显示行号） | `lavender-before-settings.png` | `lavender-after-settings.png`（README `docs/images/toolkit-settings.png`）+ `lavender-after-960-settings.png` |
| 多任务（3 标签：2 完成 + 1 运行中，pill 1 个任务运行中） | `lavender-before-task.png` | `lavender-after-task.png`（README `docs/images/toolkit-tabs.png`） |
| 历史抽屉（搜索 `curl`） | `lavender-before-history.png` | `lavender-after-history.png`（README `docs/images/toolkit-history.png`） |
| CyberChef vendor 缺失降级 | 旧 `toolkit-chef.png` | `lavender-after-chef.png`（README `docs/images/toolkit-chef.png`） |
| 查找高亮（`login` 5 个匹配） | — | `lavender-after-find.png` |
| 错误态（无效 cwd 400 + Toast + 终端状态） | — | `lavender-after-error.png` |
| Tauri 桌面窗口（Xvfb，真实 curl 执行） | 旧 `tauri-desktop.png` | `docs/images/tauri-desktop.png` |

改前参照来自旧版 a957ecf 的 `lowcontrast-after-*.png`（已复制为 `lavender-before-*.png`）；改后截图全部来自实施后的真实 `target/release/ctf-toolkit` + Firefox/WebKit，不是设计稿。

## ui-art-direction 第 8 节四轮验收

### 第一轮 · 整体审查

- 真实页面已从暗色高密度面板切换为 A 稿：奶白纸面、侧栏安静、工具题为衬线、终端淡紫纸块与行号；无渐变背景、无发光、无玻璃拟态、无卡片堆叠、无 Dashboard 统计模块。
- 视觉焦点是工具标题 + 终端；信息密度中高，留白与发丝线建立层次；配色符合「低对比/越淡越好」。
- 发现：初次真实渲染时配置区在 1440×900 下把「附加参数」文本域挤到折叠线下；URL 占位符直接显示 `{{TARGET}}` 显得像模板泄漏；终端没有真实运行时大块空纸面（截图需以真实 curl 输出为准，不用假数据）。已分别进入后续修复。

### 第二轮 · 细节审查

- 对齐/间距：侧栏/顶栏/配置/输出四区对齐；字段标签、badge、flag、hint、presets 均 4/8/12/16/24；按钮与输入 34–36px 高。
- 圆角/边框：输入无框填充、focus 才出现 accent 边；终端/弹窗/抽屉发丝线 1px；无重描边。
- 字体层级：衬线 28px 工具题 / 12px 描述 / 11.5px 标签 / 12px 终端（1.78 行高）/ 10–10.5px 元信息；`Noto Serif CJK SC` 回退正常；等宽终端与数字对齐。
- 交互状态（Firefox 实测）：键盘 Tab 焦点 `:focus-visible` 为真，outline `rgb(120,102,143) solid 2px`、offset 2px；输入 focus 白底 + 雾紫边 + `0 0 0 3px rgba(120,102,143,.16)`；禁用按钮 opacity 0.38；自定义 checkbox 勾选为雾紫底白勾；滑杆轨道/拇指为 token 色（非原生白轨）；`prefers-reduced-motion` 与「减少动效」将过渡/动画压到 0.001ms。
- 发现：终端后端状态行带前置换行，逐行渲染时行号落在空行、状态文字另起一条无编号行；「终端行高」滑杆 step 0.05 会把 1.78 吸附为 1.8；`.term-line .no` 字号随终端字号过小需兜底（最终用 calc 保留相对缩放）。均已修复或记录。

### 第三轮 · 实际使用审查

- 真实工具：curl 请求本地 PHP 靶站（`/login.php` 带 `-i` 响应头，29 行输出）流式回显并触发语法着色/行号；shell 多目标 3 任务并行（alpha/beta/gamma），2 完成 + 1 运行中，标签独立切换、输出不串台，`1 个任务运行中` pill 与 stopAll 生效；`sleep 20` 单任务停止后状态 `已停止 · 退出码 -15`、标签点 killed；`exit 3` 失败、无效 cwd 触发 run 400 Toast + 红色状态；停止全部/清空均弹确认框（取消保留、确认执行）。
- 终端/查找/复制/导出：查找 `login` 命中 5 个匹配，Enter/Shift+Enter 在标记间移动，Esc 关闭并清除；复制输出首行为 `HTTP/1.1 200 OK`、不含行号、含真实状态尾行；导出成功写入 `~/ctf/evidence/curl/...log`；换行关闭时 `outwrap` 出现横向滚动（scrollWidth 1161 > clientWidth 792），换行开启恢复；上滚暂停时新增行保持 scrollTop 0 并显示「回到底部」，回底恢复跟底；清空后 `#out` 为空并显示中文空状态提示。
- 历史：打开时重拉 `/api/state`（300 条），搜索 `curl` 过滤，分页 50→100，点击回放成 done 标签；回放输出可用查找/复制/导出。
- 设置：字号 16px / 行高 1.78 / 系统等宽 / 舒适密度 / 显示行号关闭 → 即时生效；刷新后 localStorage 恢复（body `no-line-numbers`、density=comfortable、termFont=system、font-size 14px）；重置偏好恢复默认（12px / 1.78 / 行号开 / compact / jetbrains / 收藏与最近清空）。
- 收藏/最近/分类/侧栏：点击收藏出现「收藏」分组；选择工具进「最近使用」；分类折叠/展开、侧栏折叠/展开与 tooltip 文案（展开侧栏/折叠侧栏）正常；960 自动折叠为图标栏并可点搜索框展开。
- 尺寸：1440×900（config 681/681 无滚动；终端 646px）、1366×768（终端 514px，配置可滚动）、1280×720（终端 466px）、1024×640（终端 428px，侧栏自动折叠）、960×600（终端 388px，侧栏自动折叠）、1920×1080（终端 826px）；全部 `scrollWidth == innerWidth`，无横向溢出；960 截图为 `lavender-after-960x600.png`。
- 计算样式实测：body bg `rgb(252,250,253)` / fg `rgb(57,51,64)`；终端底 `rgb(247,242,250)` / 正文 `rgb(67,58,80)`；主按钮 `rgb(120,102,143)` / 白字 `rgb(255,253,255)`；输入底 `rgb(245,240,249)`。
- Tauri：`GDK_BACKEND=x11` + Xvfb 启动本 worktree release 二进制，窗口 1440×900 加载新 UI；xdotool 在真实 Tauri 窗口里点击目标框输入 `http://127.0.0.1:8898/login.php` 并 Ctrl+Enter 运行，输出 22 行并截图 `docs/images/tauri-desktop.png`；第二个实例打印 `ctf-toolkit 已在运行（单实例锁）` 后退出 0；`xdotool windowclose` 后进程退出，无新增 WebKit 孤儿进程。

### 第四轮 · 主动改进（改前证据在 `lavender-review-before-*.png`）

| # | 发现的问题 | 修复 | 二次截图确认 |
|---|---|---|---|
| 1 | 1440×900 下配置区内容溢出，「附加参数」文本域被底栏截断，需滚动才能看到 | 收紧 config 头部/滚动区/字段间距；预设标签与 chips 同一行；≤12 字短 hint（「一行一个」）内联到标签行；文本域固定 54px（附加 46px）；复测 config scrollHeight == clientHeight（1440 下 681/681，无滚动） | `lavender-review-before-layout.png` → `lavender-after-main.png`（1440 完整显示） |
| 2 | 960×600 下工作目录 `~/ctf/evidence` 被输入框裁成 `~/ctf/eviden`，目标框也偏挤 | ≤1040px 将 `.cwd-field` 固定为 186px、缩小输入字号 10.5px；基础宽度 max 240px；960 下 XML/URL 与 cwd 均完整可见 | `lavender-review-before-cwd.png` → `lavender-after-960x600.png` |
| 3 | 后端追加的 `\n[退出码 0] done · 耗时 …s` 在逐行渲染中显示为「空行号 29 + 下方无编号状态行」 | 渲染时去掉行首换行（复制/导出仍保留原文），行号归属状态行，并用 `.term-sep` 增加 7px 上间距；实测最后一行 `no=29` + `txt=[退出码 0] done · 耗时 0.0s` | `lavender-review-before-statusline.png` → `lavender-after-main.png`、`lavender-after-find.png` |
| 4 | 初始/未填目标时 URL 输入占位符直接显示模板变量 `{{TARGET}}` | 仅显示层把 `{{TARGET}}` 替换为 `http://target:8080`、`{{ROOT}}` 替换为「仓库根目录」；`preview()` 与后端拼装规则未改 | DOM 实测初始化占位符为 `http://target:8080`（`lavender-after-960x600.png` 可见目标框提示） |
| 5 | 「终端行高」滑杆 step=0.05 把默认 1.78 吸附成 1.8，标签 1.78 与滑块/读数不一致 | step 改 0.01，`--pct` 随 `syncSettingsUI` 与 input 同步；设置态读取 value 1.78、label 1.78、pct 68.6% | `lavender-after-settings.png` |
| 6 | 错误态下长 cwd（`/no/such/dir/ctf`）在顶栏被裁切 | `.cwd-field` 基础宽度提升为 flex 220px / max 240px，小窗固定 186px；长路径在同宽错误截图中完整显示 | `lavender-after-error.png` |

补充验证：行号 DOM 改造后重新测试查找/复制/导出/换行/跟底/回到底部/清空/丢弃 4050 行输出，全部通过；复制内容不含行号，导出由后端写原始日志；`node --check web/app.js` 通过。

### 实际执行的检查（本轮最终状态）

- `node --check web/app.js`：OK
- `cargo fmt --all -- --check`：OK
- `cargo clippy --workspace --all-targets -- -D warnings`：`No issues found`
- `cargo test --workspace`：64 passed（8 suites）
- `cargo build --release`：通过
- `python3 selftest/smoke.py --ci`：2/2 通过
- Firefox 真实后端交互：curl/shell 流式输出、多目标多标签输出隔离、停止单任务/停止全部确认（取消与确认）、exit 3 失败态、无效 cwd 400 Toast、历史 50→100 分页 + 搜索 + 回放、查找 5 匹配 + Enter/Shift+Enter/Esc、复制命令/输出（不含行号）、导出到磁盘、清空确认（取消/确认）、收藏/最近/分类折叠/侧栏折叠（含刷新持久化）、设置各分组即时生效 + 刷新恢复 + 重置、行号开关、换行关闭横向滚动、自动滚动暂停/回到底部、4050 行丢行测试、CyberChef vendor 缺失降级、960/1024/1280/1366/1440/1920 无横向溢出、键盘 Ctrl+Enter/Ctrl+K/Ctrl+F/Esc。
- 静态检查：`web/style.css` `:root` 之外无裸 hex/rgba；无外链/CDN/网络字体；`web/app.js` 仍为单个 classic script，无构建步骤。

### 仍无法截图 / 未验证项（如实说明）

- **`LXGW WenKai` 真实字体**：本机未安装，A 稿与截图显示 `Noto Serif CJK SC` 回退；实际用户安装文楷后标题会更接近手写/笔记本气质，需在目标机复看字重与行宽。
- **hover / active 动态截图**：验证了 `:focus-visible` 计算样式、disabled opacity、输入 focus 环与 token 对照，未逐张截取鼠标 hover 过程图。
- **Tauri WebKitGTK 交互态**：Tauri 仅实拍窗口加载、真实输入目标运行 curl、单实例锁与关窗清理；hover/tooltip/range 绘制与动画在 Firefox 验证，WebKitGTK 视觉差异未逐项截图。
- **中文 IME 候选框**：headless Firefox 无输入法，仅验证文本渲染与布局。
- **真实 CyberChef iframe 内容**：vendor 未拉取，仅截图并验证了缺失降级态；拉取真实 vendor 后的 iframe 加载与样式仍沿用既有路径，未截图。
- **1920×1080 与 1024×640 改后截图**：本轮校验了 1920 无横向溢出（终端 826px）并保存了 1024 改后图；1920 未单存截图。
- **长时间人因与动效观感**：靠实测对比度、静态截图与交互脚本；未做长时间阅读/录屏评审。
