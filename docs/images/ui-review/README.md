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
