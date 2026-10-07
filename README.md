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
| 本地保存 | 输入停止 250 毫秒后保存；草稿、置顶、开机自启与召唤热键偏好写入应用数据目录的 `scratch.json`，重启后恢复。旧文件的自启与热键默认为关闭。保存先写临时文件再替换，避免写到一半损坏；若启动时 `scratch.json` 解析失败，会把它改名为 `scratch.json.corrupt-<毫秒时间戳>` 保留，并以空草稿启动，日志会提示备份位置。 |
| 关窗 | 关闭按钮或 Escape 隐藏窗口，进程继续运行，可通过托盘恢复窗口。完全退出请用托盘右键菜单的「退出」。 |
| 托盘左键 | Windows/macOS 单击直接显示、取消最小化并聚焦编辑区，不弹出菜单；窗口已显示时仍保持显示。 |
| 托盘右键 | 菜单提供「显示」、「归档并清空」、「打开归档文件夹」、「设置归档文件夹…」、「恢复默认归档文件夹」、可勾选的「开机自启」、「设置召唤热键」、「清除召唤热键」和「退出」。 |
| 归档并清空 | 仅在托盘右键菜单。把编辑区当前文字存为归档目录下独立的 `.txt` 文件，文件名为本地时间 `YYYY-MM-DD_HH-MM-SS.txt`，同一秒重复归档追加 `-2`、`-3`，不会覆盖已有归档；归档写入成功后才清空草稿。空白草稿不归档也不清空。失败时草稿保留，窗口（若已隐藏会先显示）提示「归档失败，草稿已保留。」加后端原因，例如「归档文件夹不可用：D:\Notes」；重试可能产生重复归档，但不会丢文字。 |
| 打开归档文件夹 | 仅在托盘右键菜单。用系统默认方式打开当前归档目录；默认目录不存在时先创建，自定义目录不存在时不创建，只写入日志。打开失败只写入日志。归档文件可用任意文本编辑器查看，应用内没有归档浏览界面。 |
| 设置归档文件夹… | 仅在托盘右键菜单。打开系统文件夹选择器，选中后保存到 `scratch.json` 的 `archiveDir`，空字符串表示默认目录。菜单项显示当前目录，例如「设置归档文件夹…（默认）」或「设置归档文件夹…（D:\Notes）」，过长的路径从中间用「…」截短。取消选择不改变设置；保存失败保留原设置，菜单项带「（设置失败，请重试）」，详情写入日志。更改目录不会移动已有归档，旧归档留在原处。 |
| 恢复默认归档文件夹 | 仅在托盘右键菜单。清空 `archiveDir`，改回应用数据目录下的 `archive/`；已是默认时该项置灰。已有归档不移动。 |
| 自定义目录不可用 | 自定义目录不存在、盘符未挂载或不可写时，归档失败并保留草稿，窗口提示原因。应用不会改用默认目录，也不会创建缺失的自定义目录（在未挂载的挂载点上创建会悄悄写到错误的磁盘）。默认目录仍会按需自动创建。 |
| 开机自启 | 仅在托盘右键菜单设置，默认关闭。勾选状态保存并在启动时恢复系统注册。设置失败时菜单项显示「设置失败，请重试」，勾选保持原偏好，详情写入日志；编辑区上方没有自启控件或错误条。 |
| 原生菜单栏 | 移除 File、Edit、View 整条应用菜单，macOS 默认菜单也关闭；编辑区沿用系统剪贴板快捷键。 |

草稿文件位置：

- macOS：`~/Library/Application Support/com.iclae.draft/scratch.json`
- Windows：`%APPDATA%\com.iclae.draft\scratch.json`
- Linux：`~/.local/share/com.iclae.draft/scratch.json`

归档文件夹位于同一应用数据目录下的 `archive/`：

- macOS：`~/Library/Application Support/com.iclae.draft/archive/`
- Windows：`%APPDATA%\com.iclae.draft\archive\`
- Linux：`~/.local/share/com.iclae.draft/archive/`

## 验证界面与回归

1. 启动应用：文字、placeholder 和错误反馈均为中文，底部没有固定热键提示，输入区上方没有控件，没有原生菜单栏。输入多行文字，确认右下角置顶图标不遮挡内容；在编辑区检查复制、剪切、粘贴、全选快捷键（Windows/Linux 用 Ctrl，macOS 用 Cmd）。
2. 在 Windows/macOS 单击托盘图标：窗口显示并聚焦，无左键菜单；窗口已显示或最小化时重复检查。右键应看到「显示」「归档并清空」「打开归档文件夹」「设置归档文件夹…」「恢复默认归档文件夹」（已是默认时置灰）「开机自启」「设置召唤热键」「清除召唤热键」「退出」。Linux 使用右键「显示」。
3. 输入文字，等待至少 250 毫秒；点击置顶图标，检查高亮、按下状态及中文提示「置顶」/「取消置顶」。确认 `scratch.json` 的文字和 `alwaysOnTop` 正确。重启后文字和置顶状态应恢复。
4. 通过托盘菜单开启、关闭自启，检查勾选及 `scratch.json` 的 `autostart`，文字、置顶和热键偏好应保留。若设置失败，应在托盘看到中文错误提示，输入区不增加自启提示条。退出再启动，菜单勾选应恢复。
5. 输入几行文字后点托盘「归档并清空」：编辑区清空，`archive/` 下出现按时间命名的 `.txt`，内容与归档前一致，`scratch.json` 的 `text` 为空；点「打开归档文件夹」应在系统文件管理器中打开该目录。空白草稿不应产生文件。
   5a. 点托盘「设置归档文件夹…」选一个已有文件夹：菜单项显示该路径，`scratch.json` 的 `archiveDir` 为该路径，「恢复默认归档文件夹」可点。再归档一次，文件出现在该文件夹，旧归档仍在原默认目录；「打开归档文件夹」打开新目录。取消选择器不应改变任何内容。
   5b. 把上述文件夹改名或删除（或卸载其所在磁盘），隐藏窗口后点「归档并清空」：窗口应弹出，显示「归档失败，草稿已保留。归档文件夹不可用：<路径>」，草稿文字仍在，默认目录没有新文件，缺失的文件夹没有被重新创建；「打开归档文件夹」不创建它。
   5c. 点「恢复默认归档文件夹」：菜单项回到「（默认）」，该项置灰，`archiveDir` 为空，再归档文件回到默认 `archive/`。
6. 关窗应隐藏但不退出；未设置召唤热键时 Ctrl/Cmd+Shift+空格不应唤起草稿。托盘「设置召唤热键」后按下空闲组合应写入 `globalShortcut` 并切换显示；冲突组合应失败并保留原值。Escape 仍隐藏，托盘左键或右键「显示」应恢复窗口。托盘「退出」应结束进程并移除图标。

`npm test` 使用 Node.js 内置测试运行器验证置顶切换、失败反馈、草稿恢复/保存、Escape 隐藏和托盘热键捕获文案、归档请求的清空与失败保留，使用 Rust 测试验证旧文件兼容、文字、置顶、自启、召唤热键的保存读取、损坏文件备份，以及归档文件的命名与不覆盖、自定义目录缺失时报错且不创建、归档目录菜单文案与长路径截断。这些测试不代替 Windows/macOS 的真实托盘、全局热键和剪贴板实测。

## 自启与平台注意

自启指**用户登录后启动**，不是登录前开机启动。真实登录验证应使用安装在固定路径的应用：开启后退出、注销再登录检查启动；关闭后重复检查不启动。开发模式注册的是开发可执行文件，移动或删除前应关闭自启。本次不交付打包或签名产物。

- **macOS 12+**：保持最低版本 12.0。自启插件固定为 2.5.1，使用 LaunchAgent，注册文件为 `~/Library/LaunchAgents/draft.plist`，不依赖 macOS 13+ 的 SMAppService。系统策略可能阻止后台启动。
- **Windows**：检查 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 的 `draft` 项；提权运行时也检查 `HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run`。开启和关闭应使用相同权限。任务管理器或管理员策略可能影响登录启动；全屏独占程序和部分提权窗口可能影响置顶。
- **Linux**：自启注册通常位于 `~/.config/autostart/draft.desktop`。需要支持 XDG 自启的桌面会话。托盘需要 AppIndicator 库及支持的面板或扩展；Tauri 在 Linux 不提供托盘点击事件，也不支持关闭左键菜单，因此需右键选择「显示」。Wayland 可能限制置顶，X11 更适合验证。无头冒烟测试不能证明真实托盘图标可见或登录后启动。

## 图标来源与许可

右下角置顶图标内嵌于 `src/index.html`，采用 [Bootstrap Icons 的 pin-angle](https://icons.getbootstrap.com/icons/pin-angle/)，来源为 Bootstrap Authors，按 [MIT 许可](https://github.com/twbs/icons/blob/main/LICENSE)使用。仅调整尺寸和无障碍属性，图形路径保留原样；无需新增依赖或联网加载。版权与完整许可原文见 [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES)。

## Agent skills

项目级工程技能来自 [backnotprop/pstack](https://github.com/backnotprop/pstack)（见 `PSTACK-VENDOR.md`），供 Cursor / Claude Code / Codex 等从仓库加载。应用本机验证技能在 `.cursor/skills/verify-draft/`。
