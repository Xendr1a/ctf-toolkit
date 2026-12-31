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
