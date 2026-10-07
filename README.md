# draft（草稿）

简洁的桌面草稿应用：一个浮动输入面，支持置顶和本地保存，可选托盘配置的召唤热键，不同步到云端。使用 Tauri 2 与原生 HTML/CSS/JS，无界面框架。

## 运行

需要 Node.js 20+、Rust stable（建议 1.90+），以及 macOS 12+、Windows 10/11 或带 WebKitGTK 4.1 的 Linux 桌面。

Linux（Debian/Ubuntu）依赖：

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev patchelf libssl-dev libayatana-appindicator3-dev
```

```bash
npm install
npm start
```

首次运行会编译 Rust，后续启动更快。窗口启动后聚焦编辑区。运行 `npm test` 检查前端交互和草稿持久化；Linux 可运行 `npm run smoke` 检查窗口启动。

## 使用

| 功能 | 行为 |
| --- | --- |
| 中文界面 | 窗口标题、输入提示、错误反馈和托盘菜单均使用中文。 |
| 置顶 | 首次启动默认开启。右下角 pin 图标点击切换，高亮及 `aria-pressed` 表示当前状态，中文 `title` / `aria-label` 随状态显示「置顶」或「取消置顶」，偏好保存在 `scratch.json`。按钮位于编辑区外，不遮挡文字。 |
| 召唤热键 | 默认关闭，不自动注册 `CommandOrControl+Shift+Space`。托盘右键「设置召唤热键」后在窗口按下组合键捕获；已设置时该项显示当前组合，例如「设置召唤热键（Ctrl+Shift+D）」；清空后恢复「设置召唤热键」。「清除召唤热键」取消注册。非空偏好写入 `scratch.json` 的 `globalShortcut`，启动时才注册；按下时显示/隐藏切换。注册失败保留原组合，托盘项带「注册失败，请重试」，详情写入日志。窗口底部不显示固定热键提示。 |
| 本地保存 | 输入停止 250 毫秒后保存；草稿、置顶、开机自启与召唤热键偏好写入应用数据目录的 `scratch.json`，重启后恢复。旧文件的自启与热键默认为关闭。 |
| 关窗 | 关闭按钮或 Escape 隐藏窗口，进程继续运行，可通过托盘恢复窗口。完全退出请用托盘右键菜单的「退出」。 |
| 托盘左键 | Windows/macOS 单击直接显示、取消最小化并聚焦编辑区，不弹出菜单；窗口已显示时仍保持显示。 |
| 托盘右键 | 菜单提供「显示」、可勾选的「开机自启」、「设置召唤热键」、「清除召唤热键」和「退出」。 |
| 开机自启 | 仅在托盘右键菜单设置，默认关闭。勾选状态保存并在启动时恢复系统注册。设置失败时菜单项显示「设置失败，请重试」，勾选保持原偏好，详情写入日志；编辑区上方没有自启控件或错误条。 |
| 原生菜单栏 | 移除 File、Edit、View 整条应用菜单，macOS 默认菜单也关闭；编辑区沿用系统剪贴板快捷键。 |

草稿文件位置：

- macOS：`~/Library/Application Support/com.iclae.draft/scratch.json`
- Windows：`%APPDATA%\com.iclae.draft\scratch.json`
- Linux：`~/.local/share/com.iclae.draft/scratch.json`

## 验证界面与回归

1. 启动应用：文字、placeholder 和错误反馈均为中文，底部没有固定热键提示，输入区上方没有控件，没有原生菜单栏。输入多行文字，确认右下角置顶图标不遮挡内容；在编辑区检查复制、剪切、粘贴、全选快捷键（Windows/Linux 用 Ctrl，macOS 用 Cmd）。
2. 在 Windows/macOS 单击托盘图标：窗口显示并聚焦，无左键菜单；窗口已显示或最小化时重复检查。右键应看到「显示」「开机自启」「设置召唤热键」「清除召唤热键」「退出」。Linux 使用右键「显示」。
3. 输入文字，等待至少 250 毫秒；点击置顶图标，检查高亮、按下状态及中文提示「置顶」/「取消置顶」。确认 `scratch.json` 的文字和 `alwaysOnTop` 正确。重启后文字和置顶状态应恢复。
4. 通过托盘菜单开启、关闭自启，检查勾选及 `scratch.json` 的 `autostart`，文字、置顶和热键偏好应保留。若设置失败，应在托盘看到中文错误提示，输入区不增加自启提示条。退出再启动，菜单勾选应恢复。
5. 关窗应隐藏但不退出；未设置召唤热键时 Ctrl/Cmd+Shift+空格不应唤起草稿。托盘「设置召唤热键」后按下空闲组合应写入 `globalShortcut` 并切换显示；冲突组合应失败并保留原值。Escape 仍隐藏，托盘左键或右键「显示」应恢复窗口。托盘「退出」应结束进程并移除图标。

`npm test` 使用 Node.js 内置测试运行器验证置顶切换、失败反馈、草稿恢复/保存、Escape 隐藏和托盘热键捕获文案，使用 Rust 测试验证旧文件兼容及文字、置顶、自启、召唤热键的保存读取。这些测试不代替 Windows/macOS 的真实托盘、全局热键和剪贴板实测。

## 自启与平台注意

自启指**用户登录后启动**，不是登录前开机启动。真实登录验证应使用安装在固定路径的应用：开启后退出、注销再登录检查启动；关闭后重复检查不启动。开发模式注册的是开发可执行文件，移动或删除前应关闭自启。本次不交付打包或签名产物。

- **macOS 12+**：保持最低版本 12.0。自启插件固定为 2.5.1，使用 LaunchAgent，注册文件为 `~/Library/LaunchAgents/draft.plist`，不依赖 macOS 13+ 的 SMAppService。系统策略可能阻止后台启动。
- **Windows**：检查 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 的 `draft` 项；提权运行时也检查 `HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run`。开启和关闭应使用相同权限。任务管理器或管理员策略可能影响登录启动；全屏独占程序和部分提权窗口可能影响置顶。
- **Linux**：自启注册通常位于 `~/.config/autostart/draft.desktop`。需要支持 XDG 自启的桌面会话。托盘需要 AppIndicator 库及支持的面板或扩展；Tauri 在 Linux 不提供托盘点击事件，也不支持关闭左键菜单，因此需右键选择「显示」。Wayland 可能限制置顶，X11 更适合验证。无头冒烟测试不能证明真实托盘图标可见或登录后启动。

## 图标来源与许可

右下角置顶图标内嵌于 `src/index.html`，采用 [Bootstrap Icons 的 pin-angle](https://icons.getbootstrap.com/icons/pin-angle/)，来源为 Bootstrap Authors，按 [MIT 许可](https://github.com/twbs/icons/blob/main/LICENSE)使用。仅调整尺寸和无障碍属性，图形路径保留原样；无需新增依赖或联网加载。版权与完整许可原文见 [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES)。

## Agent skills

仓库内预置项目级 Agent Skills，检出后即可被 Claude Code、Codex 与 Cursor CLI 加载：

- **pstack**（[backnotprop/pstack](https://github.com/backnotprop/pstack) 多 harness 镜像，MIT，插件 0.15.9）：经 `npx skills add` 安装到 `.agents/skills/` 与 `.claude/skills/`，并复制到 `.codex/skills/`、`.cursor/skills/`。来源、锁文件与刷新方式见 [PSTACK-VENDOR.md](PSTACK-VENDOR.md)；署名在 [third_party/backnotprop-pstack](third_party/backnotprop-pstack)。
- **verify-draft**：仅在 `.cursor/skills/verify-draft/`，用于 Windows 上验证草稿窗口、托盘与持久化；不属于 pstack。

