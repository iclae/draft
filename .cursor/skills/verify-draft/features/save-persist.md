# 保存与恢复

在中文编辑区输入多行文字，停止输入 250 毫秒后自动本地保存；关闭并重新启动后，文字和置顶、自启偏好保留。

## Sub-features

- `save-text`：真实输入产生自动保存，无手动保存按钮。
- `save-preferences`：文字保存不改变 alwaysOnTop/autostart/globalShortcut；置顶切换不丢文字。
- `save-restart`：重新启动后从编辑区读回文字和置顶状态。

## How to get to it (user POV)

通过托盘显示草稿，点击中文编辑区并输入或粘贴文字。等待后通过托盘「退出」，再次启动草稿即可看到恢复内容。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过，窗口可见；原草稿已经 launch 备份。此路径覆盖写入的文字，结束使用 cleanup -RestoreScratch 恢复。

- **多行输入。** ``& $h -Action drive -RunId $r -Step save-text -Text "本轮草稿第一行`r`n第二行：中文保存"``；或直接运行 `& $h -Action drive -RunId $r -Step save-text` 使用助手默认两行。助手通过 Ctrl+A、粘贴输入，等待至少 600 毫秒再轮询，UI 与 scratch.text 一致，alwaysOnTop/autostart/globalShortcut 不变。
- **置顶后文字保留。** `& $h -Action drive -RunId $r -Step pin-toggle`。scratch 的文字仍与刚才相同，只有 alwaysOnTop 改变。
- **退出并重启。** `& $h -Action drive -RunId $r -Step restart`。中间证据记录 app 已退出；新 session 的 UIA ValuePattern/TextPattern 读回相同文字，名称、原生置顶与 scratch 匹配，autostart 与 globalShortcut 不变。
- **证明。** `& $h -Action evidence -RunId $r -Label save-persist-proof`。核对 save-text、pin-toggle、restart 各证据，不能只读最终 JSON。

## Gotchas

- Windows textarea 与文件可能使用不同换行，助手只将 CRLF 归一为 LF 后比较，其余文字须精确相等。
- 250 毫秒是停止输入后的延迟；600 毫秒等待加有界轮询只证明最终保存，不证明恰好在 250 毫秒触发。
- 持久化位置是用户 APPDATA；不覆盖环境变量隔离 npm，不用直接改 JSON 当作输入。
- 粘贴恢复剪贴板；无法聚焦或读回 UI 文本就失败，不能仅凭文件猜测已恢复。
