# draft（草稿）

简洁的桌面草稿应用：一个浮动输入面，支持置顶和本地保存，可选托盘配置的召唤热键，不同步到云端。使用 Tauri 2 与原生 HTML/CSS/JS，无界面框架。

## 安装

从 [Releases](https://github.com/iclae/draft/releases) 下载最新版本。安装包**未签名、未公证**，首次打开系统会拦截，需要手动放行一次。

| 系统 | 文件 | 说明 |
| --- | --- | --- |
| macOS 12+（Intel 与 Apple Silicon 通用） | `draft_<版本>_universal.dmg` | 打开 dmg，把 `draft.app` 拖到「应用程序」。 |
| Windows 10/11 x64 | `draft_<版本>_x64-setup.exe` | 当前用户安装到 `%LOCALAPPDATA%\draft`，不需要管理员权限。（0.2.0 及以前的 Release 另有 `.msi`，之后不再提供。） |

每个 Release 附 `SHA256SUMS.txt`（0.2.0 之后），可用 `shasum -a 256 -c SHA256SUMS.txt` 核对下载。

**macOS 首次打开**：先把 `draft.app` 拖进「应用程序」，再在「应用程序」里**右键（或按住 Control 点按）`draft` →「打开」→ 在弹窗里点「打开」**。之后直接双击即可。若提示「已损坏」或右键仍打不开，在终端执行：

```bash
xattr -dr com.apple.quarantine /Applications/draft.app
```

不要直接在 dmg 里或「下载」文件夹里运行：未放行的应用会被系统随机挪到临时路径运行（App Translocation），重启后路径失效。应用检测到从这类临时位置（路径含 `/AppTranslocation/`，或在 `/Volumes/<卷>/draft.app`）运行时，托盘「开机自启」不会开启，窗口提示「当前从临时位置运行，无法开启开机自启。请把 draft 拖到「应用程序」后从那里重新打开。」。从「应用程序」正常打开时，若已开启的自启项指向别的路径（例如之前从临时位置注册的），启动时会自动改指向当前位置。

**Windows 首次运行**：SmartScreen 显示「Windows 已保护你的电脑」时，点「更多信息」→「仍要运行」。

应用启动后只显示草稿小窗和托盘图标（macOS 在菜单栏），关窗不会退出，退出请用托盘右键「退出」。

**卸载**：先在托盘菜单关闭「开机自启」再卸载，否则会留下指向旧路径的自启项（macOS `~/Library/LaunchAgents/draft.plist`，Windows 注册表 `Run` 下的 `draft`）。macOS 把 `/Applications/draft.app` 移到废纸篓；Windows 在「设置 → 应用」里卸载。草稿与归档在应用数据目录（见下文），卸载不会删除。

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
| 召唤热键 | 默认关闭，不自动注册 `CommandOrControl+Shift+Space`。托盘右键「设置召唤热键」后在窗口按下组合键捕获；已设置时该项显示当前组合，Windows/Linux 例如「设置召唤热键（Ctrl+Shift+D）」，macOS 用系统符号例如「设置召唤热键（⇧⌘D）」「设置召唤热键（⌥Z）」（只影响显示，`scratch.json` 仍保存 `CommandOrControl+Shift+D` 这类组合）；清空后恢复「设置召唤热键」。「清除召唤热键」取消注册。非空偏好写入 `scratch.json` 的 `globalShortcut`，启动时才注册；按下时显示/隐藏切换。注册失败保留原组合，托盘项带「注册失败，请重试」，详情写入日志。窗口底部不显示固定热键提示。 |
| 字体大小 | 只调整编辑区文字，状态栏与窗口标题不变，行高保持 1.45。macOS 按 ⌘= / ⌘+ 放大、⌘- 缩小、⌘0 恢复默认，Windows 用 Ctrl 加同样的键，小键盘 + / - / 0 也可以；捕获召唤热键时不响应。字号在 12、13、14、15、16、18、20、24、28、32 px 之间逐档切换，默认 15，到两端不再变化。托盘右键「字体大小（15）」子菜单显示当前字号，提供「放大」「缩小」「恢复默认」，已到上限/下限/默认时对应项置灰；菜单中的组合键只是提示，不注册全局热键。设置写入 `scratch.json` 的 `fontSize`，旧文件默认 15，手改成档位外的数值会在启动时吸附到最近的档位。WebView 自带的缩放热键保持关闭。 |
| 本地保存 | 输入停止 250 毫秒后保存；草稿、置顶、字体大小、开机自启与召唤热键偏好写入应用数据目录的 `scratch.json`，重启后恢复。旧文件的自启与热键默认为关闭。保存先写临时文件再替换，避免写到一半损坏；若启动时 `scratch.json` 解析失败，会把它改名为 `scratch.json.corrupt-<毫秒时间戳>` 保留，并以空草稿启动，日志会提示备份位置。 |
| 关窗 | 关闭按钮或 Escape 隐藏窗口，进程继续运行，可通过托盘恢复窗口。完全退出请用托盘右键菜单的「退出」。 |
| 托盘左键 | Windows/macOS 单击直接显示、取消最小化并聚焦编辑区，不弹出菜单；窗口已显示时仍保持显示。 |
| 托盘右键 | 菜单提供「显示」、「归档并清空」、「打开归档文件夹」、「设置归档文件夹…」、「恢复默认归档文件夹」、「字体大小（当前字号）」子菜单、可勾选的「开机自启」、「设置召唤热键」、「清除召唤热键」和「退出」。 |
| 归档并清空 | 仅在托盘右键菜单。把编辑区当前文字存为归档目录下独立的 `.txt` 文件，文件名为本地时间 `YYYY-MM-DD_HH-MM-SS.txt`，同一秒重复归档追加 `-2`、`-3`，不会覆盖已有归档；归档写入成功后才清空草稿。空白草稿不归档也不清空。失败时草稿保留，窗口（若已隐藏会先显示）提示「归档失败，草稿已保留。」加后端原因，例如「归档文件夹不可用：D:\Notes」；重试可能产生重复归档，但不会丢文字。 |
| 打开归档文件夹 | 仅在托盘右键菜单。用系统默认方式打开当前归档目录；默认目录不存在时先创建，自定义目录不存在时不创建，只写入日志。打开失败只写入日志。归档文件可用任意文本编辑器查看，应用内没有归档浏览界面。 |
| 设置归档文件夹… | 仅在托盘右键菜单。打开系统文件夹选择器，选中后保存到 `scratch.json` 的 `archiveDir`，空字符串表示默认目录。菜单项显示当前目录，例如「设置归档文件夹…（默认）」或「设置归档文件夹…（D:\Notes）」，过长的路径从中间用「…」截短。取消选择不改变设置；保存失败保留原设置，菜单项带「（设置失败，请重试）」，详情写入日志。更改目录不会移动已有归档，旧归档留在原处。 |
| 恢复默认归档文件夹 | 仅在托盘右键菜单。清空 `archiveDir`，改回应用数据目录下的 `archive/`；已是默认时该项置灰。已有归档不移动。 |
| 自定义目录不可用 | 自定义目录不存在、盘符未挂载或不可写时，归档失败并保留草稿，窗口提示原因。应用不会改用默认目录，也不会创建缺失的自定义目录（在未挂载的挂载点上创建会悄悄写到错误的磁盘）。默认目录仍会按需自动创建。 |
| 开机自启 | 仅在托盘右键菜单设置，默认关闭。勾选状态保存并在启动时恢复系统注册。设置失败时菜单项显示「设置失败，请重试」，勾选保持原偏好，详情写入日志；编辑区上方没有自启控件或错误条。 |
| 原生菜单栏 | Windows/Linux 窗口没有菜单栏。macOS 不用默认菜单（无文件、显示、窗口菜单），只保留顶部菜单栏的应用菜单（关于、隐藏、退出 ⌘Q）和「编辑」菜单（撤销、重做、剪切、拷贝、粘贴、全选）；macOS 的 ⌘Z/⌘⇧Z/⌘X/⌘C/⌘V/⌘A 依赖这个「编辑」菜单才能在编辑区生效。编辑区沿用系统剪贴板快捷键。 |

草稿文件位置：

- macOS：`~/Library/Application Support/com.iclae.draft/scratch.json`
- Windows：`%APPDATA%\com.iclae.draft\scratch.json`
- Linux：`~/.local/share/com.iclae.draft/scratch.json`

归档文件夹位于同一应用数据目录下的 `archive/`：

- macOS：`~/Library/Application Support/com.iclae.draft/archive/`
- Windows：`%APPDATA%\com.iclae.draft\archive\`
- Linux：`~/.local/share/com.iclae.draft/archive/`

## 验证界面与回归

1. 启动应用：文字、placeholder 和错误反馈均为中文，底部没有固定热键提示，输入区上方没有控件，Windows/Linux 窗口没有菜单栏（macOS 顶部菜单栏只有应用菜单和「编辑」）。输入多行文字，确认右下角置顶图标不遮挡内容；在编辑区检查复制、剪切、粘贴、全选、撤销、重做快捷键（Windows/Linux 用 Ctrl，macOS 用 Cmd），macOS 安装版也要检查。
2. 在 Windows/macOS 单击托盘图标：窗口显示并聚焦，无左键菜单；窗口已显示或最小化时重复检查。右键应看到「显示」「归档并清空」「打开归档文件夹」「设置归档文件夹…」「恢复默认归档文件夹」（已是默认时置灰）「开机自启」「设置召唤热键」「清除召唤热键」「退出」。Linux 使用右键「显示」。
3. 输入文字，等待至少 250 毫秒；点击置顶图标，检查高亮、按下状态及中文提示「置顶」/「取消置顶」。确认 `scratch.json` 的文字和 `alwaysOnTop` 正确。重启后文字和置顶状态应恢复。
4. 通过托盘菜单开启、关闭自启，检查勾选及 `scratch.json` 的 `autostart`，文字、置顶和热键偏好应保留。若设置失败，应在托盘看到中文错误提示，输入区不增加自启提示条。退出再启动，菜单勾选应恢复。
5. 输入几行文字后点托盘「归档并清空」：编辑区清空，`archive/` 下出现按时间命名的 `.txt`，内容与归档前一致，`scratch.json` 的 `text` 为空；点「打开归档文件夹」应在系统文件管理器中打开该目录。空白草稿不应产生文件。
   5a. 点托盘「设置归档文件夹…」选一个已有文件夹：菜单项显示该路径，`scratch.json` 的 `archiveDir` 为该路径，「恢复默认归档文件夹」可点。再归档一次，文件出现在该文件夹，旧归档仍在原默认目录；「打开归档文件夹」打开新目录。取消选择器不应改变任何内容。
   5b. 把上述文件夹改名或删除（或卸载其所在磁盘），隐藏窗口后点「归档并清空」：窗口应弹出，显示「归档失败，草稿已保留。归档文件夹不可用：<路径>」，草稿文字仍在，默认目录没有新文件，缺失的文件夹没有被重新创建；「打开归档文件夹」不创建它。
   5c. 点「恢复默认归档文件夹」：菜单项回到「（默认）」，该项置灰，`archiveDir` 为空，再归档文件回到默认 `archive/`。
6. 关窗应隐藏但不退出；未设置召唤热键时 Ctrl/Cmd+Shift+空格不应唤起草稿。托盘「设置召唤热键」后按下空闲组合应写入 `globalShortcut` 并切换显示；冲突组合应失败并保留原值。Escape 仍隐藏，托盘左键或右键「显示」应恢复窗口。托盘「退出」应结束进程并移除图标。

`npm test` 使用 Node.js 内置测试运行器验证置顶切换、失败反馈、草稿恢复/保存、Escape 隐藏和托盘热键捕获文案、归档请求的清空与失败保留，在临时仓库里验证提交前文件大小检查的拦截与放行，使用 Rust 测试验证旧文件兼容、文字、置顶、自启、召唤热键的保存读取、损坏文件备份，以及归档文件的命名与不覆盖、自定义目录缺失时报错且不创建、归档目录菜单文案与长路径截断。这些测试不代替 Windows/macOS 的真实托盘、全局热键和剪贴板实测。

## 自启与平台注意

自启指**用户登录后启动**，不是登录前开机启动。真实登录验证应使用安装在固定路径的应用：开启后退出、注销再登录检查启动；关闭后重复检查不启动。开发模式注册的是开发可执行文件，移动或删除前应关闭自启。安装包注册的是安装位置的可执行文件（macOS `/Applications/draft.app/Contents/MacOS/draft`，Windows 安装目录下的 `draft.exe`），移动应用或从开发版切到安装版后，在托盘里关闭再开启一次「开机自启」即可更新路径。

- **macOS 12+**：保持最低版本 12.0。自启插件固定为 2.5.1，使用 LaunchAgent，注册文件为 `~/Library/LaunchAgents/draft.plist`，不依赖 macOS 13+ 的 SMAppService。安装包通过 `src-tauri/Info.plist` 声明中文本地化（`CFBundleDevelopmentRegion` 为 `zh_CN`，`CFBundleLocalizations` 含 `zh-Hans`），系统文件夹选择器等原生面板随系统语言显示中文。从临时位置运行时拒绝开启自启，且不改写已有注册；从固定位置启动时，若注册的路径与当前可执行文件不同会重新注册。系统策略可能阻止后台启动。
- **Windows**：检查 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 的 `draft` 项；提权运行时也检查 `HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run`。开启和关闭应使用相同权限。任务管理器或管理员策略可能影响登录启动；全屏独占程序和部分提权窗口可能影响置顶。
- **Linux**：自启注册通常位于 `~/.config/autostart/draft.desktop`。需要支持 XDG 自启的桌面会话。托盘需要 AppIndicator 库及支持的面板或扩展；Tauri 在 Linux 不提供托盘点击事件，也不支持关闭左键菜单，因此需右键选择「显示」。Wayland 可能限制置顶，X11 更适合验证。无头冒烟测试不能证明真实托盘图标可见或登录后启动。

## 提交前检查（文件大小）

`pre-commit` 钩子会拦下估算超过 5000 token 的文件（token = 字节数 ÷ 4，约 20,000 字节），免得单个文件大到 agent 读不完。只查本次暂存的新增、修改、重命名文件，量的是暂存内容，删除不受影响。被拦时会列出文件、估算 token 数，并说明怎么拆分。

- **安装**：`npm install`（或 `npm ci`）时 `prepare` 会运行 `scripts/install-git-hooks.cjs`，把本仓库的 `core.hooksPath` 设为 `.githooks`。也可以手动执行 `git config core.hooksPath .githooks`。脚本只用 Node 内置模块，Windows（Git for Windows）、macOS、Linux 都能用。
- **原有钩子**：设了 `core.hooksPath` 后 git 不再运行全局 `core.hooksPath` 或 `.git/hooks` 里的钩子，所以 `.githooks/pre-commit` 和 `commit-msg` 跑完自己的部分后会接着运行原本生效的同名钩子。
- **全量检查**：`npm run check:tokens` 按同样规则检查索引里的全部文件，并提示白名单里哪些行已经可以删。
- **紧急跳过**：`git commit --no-verify`。
- **维护**：规则都在根目录的 [`.token-limit-ignore`](.token-limit-ignore)。`[ignore]` 段用类似 `.gitignore` 的写法，只放不是 agent 手写的文件（lockfile、生成代码、vendored 的 pstack skills、图片字体等二进制）；git 判定为二进制的文件总是跳过。`[allowlist]` 段是过渡期白名单，写精确路径，放的是加检查时已经超限的手写文件（`README.md`、`src-tauri/src/lib.rs`、`.cursor/skills/verify-draft/scripts/control.ps1`），拆到上限以内后删掉对应行，不要往里加新文件。

## 打包与发布

安装包在本地构建，不再用 GitHub Actions（私有仓库免费分钟数有限，macOS runner 按 10 倍计费）。脚本在 [`scripts/release-local/`](scripts/release-local/)，分工如下：

| 步骤 | 在哪运行 | 做什么 |
| --- | --- | --- |
| `bundle-source.sh` | 有网络的 Linux（box） | 把当前提交打成离线源码包 `draft-src-<版本>-<提交>.tar.xz`（不带 Rust 约 70 MB）：`git archive` 源码、`cargo vendor` 的全部 Rust 依赖和指向它的 `src-tauri/.cargo/config.toml`（`offline = true`）、含 macOS 版 Tauri CLI 的 `node_modules`。加 `--with-rust` 时再附带官方 Rust 工具链安装包（版本见 [`scripts/release-local/rust-version`](scripts/release-local/rust-version)，`x86_64-apple-darwin` 主机的 rustc/cargo + x86_64、aarch64 两个 macOS 标准库，约 130 MB），只有 Mac 上还没有这个版本时才需要。 |
| `build-mac.sh` | Mac，**不联网** | 在解开的源码包里构建 `--target universal-apple-darwin`。Rust 用缓存目录 `~/.cache/draft-release/rust-<版本>/` 里的官方工具链；缓存里没有时，把源码包自带的工具链装进去，以后各版本复用。两者都没有就报错并提示用 `--with-rust` 重新打包。不改系统、不碰 rustup/MacPorts。cargo 的编译结果也放在 `~/.cache/draft-release/target/` 跨版本复用：依赖先同步到固定位置 `~/.cache/draft-release/vendor/`，否则每个源码包路径不同会全部重编。`--fresh-target` 可改为在源码包里从头编译。随后做与原工作流相同的检查（两个架构、`LSMinimumSystemVersion` 与两个架构的 `minos` 都是 12.0、`zh_CN`/`zh-Hans` 本地化、ad-hoc 签名、`codesign --verify`、`hdiutil verify`），产出 `draft_<版本>_universal.dmg` 和 `draft_<版本>_universal.app.tar.gz`。 |
| `build-windows.sh` | Linux（box） | 按 [Tauri 2 交叉编译指南](https://v2.tauri.app/distribute/windows-installer/#build-windows-apps-on-linux-and-macos)用 `cargo-xwin` 产出 NSIS `draft_<版本>_x64-setup.exe`，检查它是 NSIS 安装程序且内含 x64 `draft.exe`。`.msi` 依赖 WiX，只能在 Windows 上构建，因此不再提供。 |
| `publish.sh` | box | 为标签 `v<版本>` 创建（或复用）**草稿** Release，上传三个安装包和 `SHA256SUMS.txt` 并核对大小；只有加 `--publish` 才改为正式发布并设为 latest。不会改动已公开的 Release。 |

box 一次性准备（Debian/Ubuntu）：

```bash
sudo apt install nsis lld llvm clang 7zip jq xz-utils
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin   # 首次构建时会下载 MSVC CRT 与 Windows SDK
```

Mac 只需要 Xcode（或 Command Line Tools）和 Node.js。Rust 第一次由源码包带过去（`bundle-source.sh --with-rust`），装进 `~/.cache/draft-release/` 后，以后的源码包就不用再带；升级 Rust 时修改 `scripts/release-local/rust-version`，再用 `--with-rust` 打一次包。缓存目录可用环境变量 `DRAFT_RELEASE_CACHE` 改，删掉它即可完全清理。

**发布新版本**：

1. 同时修改版本号：`package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`（`package-lock.json` 与 `Cargo.lock` 里的 `draft` 也一起改），运行 `npm test`（会检查三处一致），提交并合入 `master`。
2. 在 box 上更新 `master`，打标签并推送（推送标签不再触发任何工作流）：

   ```bash
   git switch master && git pull
   git tag v0.3.0 && git push origin v0.3.0
   ```

3. box 上打源码包并构建 Windows 安装包：

   ```bash
   scripts/release-local/bundle-source.sh      # 产出 dist/release-local/draft-src-<版本>-<提交>.tar.xz（Mac 还没有缓存的 Rust 时加 --with-rust）
   scripts/release-local/build-windows.sh      # 产出 dist/release-local/draft_<版本>_x64-setup.exe
   ```

4. 把源码包拷到 Mac（例如 `~/draft-build/`），解开后离线构建，再把 `out/` 里的 dmg 和 `.app.tar.gz` 拷回 box 的 `dist/release-local/`：

   ```bash
   tar -xf draft-src-<版本>-<提交>.tar.xz
   draft-src-<版本>-<提交>/scripts/release-local/build-mac.sh --out ~/draft-build/out
   ```

5. box 上上传到草稿 Release，检查无误后再公开：

   ```bash
   export GH_TOKEN=...                         # 有 repo 权限的 token
   scripts/release-local/publish.sh            # 只创建/更新草稿
   scripts/release-local/publish.sh --publish  # 确认后公开
   ```

演练上传可用 `publish.sh --tag v<版本>-test --test`（需先推送该临时标签，只建草稿，不允许 `--publish`），用完在 GitHub 上删除草稿和标签。

[`.github/workflows/release.yml`](.github/workflows/release.yml) 只保留手动「Run workflow」作为备用：在 GitHub 上构建两端安装包作为 artifacts，不创建 Release，同样消耗 Actions 分钟数。PR 和 `master` 仍由 [`.github/workflows/ci.yml`](.github/workflows/ci.yml) 在 Linux 上跑 `npm test`。不做 Developer ID 签名、公证、SmartScreen 信誉或自动更新。

开发时也可以直接在对应系统上运行 `npm run build`，产物在 `src-tauri/target/release/bundle/`。

## 图标来源与许可

右下角置顶图标内嵌于 `src/index.html`，采用 [Bootstrap Icons 的 pin-angle](https://icons.getbootstrap.com/icons/pin-angle/)，来源为 Bootstrap Authors，按 [MIT 许可](https://github.com/twbs/icons/blob/main/LICENSE)使用。仅调整尺寸和无障碍属性，图形路径保留原样；无需新增依赖或联网加载。版权与完整许可原文见 [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES)。

## Agent skills

项目级工程技能来自 [backnotprop/pstack](https://github.com/backnotprop/pstack)（见 `PSTACK-VENDOR.md`），供 Cursor / Claude Code / Codex 等从仓库加载。应用本机验证技能在 `.cursor/skills/verify-draft/`。
