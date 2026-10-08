# 归档

托盘右键「归档并清空」把编辑区文字存成归档文件夹下的独立 `.txt`，写入成功后才清空草稿。默认文件夹是 `%APPDATA%\com.iclae.draft\archive`，可用「设置归档文件夹…」改成自定义目录，「恢复默认归档文件夹」改回默认。自定义目录缺失时归档失败并保留草稿，不创建目录也不回退默认目录。

## Sub-features

- `archive-clear`：文件名 `YYYY-MM-DD_HH-MM-SS[-N].txt`，内容与归档前草稿一致，`scratch.text` 与编辑区清空，其余偏好不变；窗口显示或隐藏时都可用。
- `archive-open`：「打开归档文件夹」在 Explorer 打开有效目录；自定义目录缺失时不开窗口也不创建目录。
- `archive-set`：「设置归档文件夹…」打开文件夹选择器，选中后 `scratch.archiveDir` 为该路径，菜单项为 `设置归档文件夹…（<路径>）`，过长从中间用「…」截短，「恢复默认归档文件夹」可用。
- `archive-reset`：「恢复默认归档文件夹」清空 `archiveDir`，菜单项为 `设置归档文件夹…（默认）`，恢复项置灰。
- `archive-unavailable`：自定义目录不存在时归档失败，隐藏的窗口被显示，提示 `归档失败，草稿已保留。归档文件夹不可用：<路径>`，草稿保留，目录未被重建，默认目录无新文件。
- `archive-menu`：右键菜单含「归档并清空」「打开归档文件夹」「设置归档文件夹…」「恢复默认归档文件夹」，文案与启用状态和 `scratch.archiveDir` 一致（由 `tray-menu` 检查）。

## How to get to it (user POV)

在任务栏通知区域右键「草稿」图标。写几行文字后选「归档并清空」，编辑区清空；选「打开归档文件夹」查看文件；选「设置归档文件夹…」在系统选择器里挑文件夹；选「恢复默认归档文件夹」回到默认位置。空白草稿不归档也不清空。没有应用内归档浏览界面。

## Driving it with draft-uia

Preconditions: baseline 与 doctor 通过。归档文件会写进真实用户 `%APPDATA%\com.iclae.draft\archive` 或本 run 目录内的自定义目录；每个新文件的路径和 SHA256 记入 `run.json` 的 `archives`，cleanup `-RestoreScratch` 只删除这些文件。自定义目录一律放在本 run 的 `$runDir` 内，`archive-set` 拒绝其他路径。

```powershell
$custom = Join-Path ".\.cursor\skills\verify-draft\artifacts\$r" 'archive-custom'
$custom = [System.IO.Path]::GetFullPath($custom)
```

- **默认目录归档。** `& $h -Action drive -RunId $r -Step save-text`，再 `& $h -Action drive -RunId $r -Step archive-clear`。before 记录有效目录文件，真实右键「归档并清空」后恰好新增一个符合命名的 `.txt`，内容（CRLF 归一为 LF）与归档前 `scratch.text` 一致，`scratch.text` 为空、编辑区读回空，alwaysOnTop/autostart/globalShortcut/archiveDir 不变。`actions.jsonl` 的 `observed` 记录归档路径与窗口是否可见。
- **隐藏时归档。** 再 `save-text`，`& $h -Action drive -RunId $r -Step hide-escape`，再 `archive-clear`。窗口隐藏时 UIA 读不到编辑区，`editorEmpty` 记为 `not-read-window-hidden`；随后 `tray-left` 并读回编辑区为空，才算编辑区已清空。
- **打开归档文件夹。** `& $h -Action drive -RunId $r -Step archive-open`。点击前先快照 `Shell.Application` 的 Explorer 窗口，出现路径等于有效目录的新窗口即通过，保存 `archive-open-explorer` 证据后只关闭这个新窗口。有效目录已在 Explorer 中打开时拒绝执行，不替用户关窗口。
- **设置自定义目录。** `& $h -Action drive -RunId $r -Step archive-set -ArchiveDir $custom`。助手在 `$runDir` 内按需创建该目录，点击「设置归档文件夹…」，等待本 run app PID 的选择器，经 ValuePattern 写入「文件夹:」输入框并 Invoke「选择文件夹」。通过条件为 `scratch.archiveDir` 等于该路径、菜单项为 `设置归档文件夹…（<显示路径>）`、恢复项可用。显示路径按产品规则截断：超过 36 字符时前 18 个字符 + `…` + 后 17 个字符。
- **自定义目录归档与打开。** 再 `save-text`，`archive-clear`，`archive-open`。文件出现在自定义目录，默认目录文件数不变，Explorer 打开自定义目录。
- **目录不可用。** `& $h -Action drive -RunId $r -Step archive-unavailable`。助手把自定义目录改名为 `<dir>.gone-<时间>`，Escape 隐藏窗口，真实点击「归档并清空」，断言窗口重新可见、UIA 提示以 `归档失败，草稿已保留。归档文件夹不可用：` 开头、`scratch.text` 不变、原目录未被重建、默认目录无新文件，最后改回目录名。步骤结束时目录已改回，所以缺失目录下的 `archive-open` 要单独做：在 `$runDir` 内用 `Move-Item` 把自定义目录改名，运行 `archive-open`（应无新窗口、目录仍不存在），再改回。
- **恢复默认。** `& $h -Action drive -RunId $r -Step archive-reset`。`archiveDir` 为空，设置项为 `设置归档文件夹…（默认）`，恢复项置灰。再 `save-text`、`archive-clear`，文件回到默认目录。
- **菜单。** `& $h -Action drive -RunId $r -Step tray-menu`。中间截图含四个归档项，设置项文案与启用状态和 scratch 对应。
- **重启保持。** 设置自定义目录后 `& $h -Action drive -RunId $r -Step restart`，`archiveDir` 不变，菜单仍显示该路径。
- **证明。** `& $h -Action evidence -RunId $r -Label archive-proof`。核对每个步骤的 before/after、菜单截图、归档文件路径与 `run.json` 的 `archives`。cleanup 后默认目录里本 run 的文件应已删除，自定义目录留在 artifacts 作证据。

## Gotchas

- 归档文件写在用户真实 APPDATA（默认目录）。`run.json` 的 `archives` 记录路径和 SHA256；`cleanup -RestoreScratch` 在恢复 scratch 后逐个核对，文件存在且哈希一致才删除，缺失或被改动则保留并在 `actions.jsonl` 记 `archive-cleanup`。不会删除其他文件或目录，默认目录本身和自定义目录都保留。断言失败前文件一出现就记账，失败的 run 同样可清理。
- 记账只覆盖本助手观察到的新文件。归档步骤之外手动产生的归档不会被删除。
- 同一秒重复归档文件名追加 `-2`、`-3`；`archive-clear` 要求恰好新增 1 个文件，多出来即失败。
- 草稿为空白时产品不归档，`archive-clear` 在前置条件处直接失败，先跑 `save-text`。保存延迟未落盘时也会失败，等 `save-text` 完成再归档。
- 文件夹选择器由系统渲染。UIA 名称随系统语言为「文件夹:」/「Folder:」与「选择文件夹」/「Select Folder」，必须在本 run app PID 下各找到唯一一个；找不到或不唯一则失败并保留树，不用坐标或键盘猜测，也不使用应用内部命令。选择器未暴露 ValuePattern 或 InvokePattern 时记未验证。取消选择器不改变设置，本助手未覆盖取消路径。
- Explorer 匹配用 `Shell.Application` 的文件夹路径做不区分大小写比较，去掉末尾反斜杠。符号链接、盘符映射或 8.3 短名使路径不等时会失败而不是猜测。Windows 11 的标签页共用窗口句柄，目标在已有窗口的新标签页打开时助手不关闭，失败并以截图为证。
- 默认目录不存在时「打开归档文件夹」会由产品创建它；自定义目录缺失时必须不创建。`archive-open` 在后一情况只断言无新窗口且目录仍不存在。
- 失败提示靠 UIA Name 前缀匹配 `role=alert` 的 `#error`。WebView2 若不暴露其文本，步骤失败，以失败证据截图判读并记提示文字未验证，不能用 scratch 或日志代替。
- 窗口被显示是失败路径的独立断言。隐藏状态点「归档并清空」后窗口可见只证明失败时有显示，成功时不显示窗口不在本步骤断言。
- `archive-unavailable` 的改名与还原都在 `$runDir` 内，不触碰用户文件夹；中途失败时 finally 仍尝试改回，改回失败会报错并保留带 `.gone-` 的目录。
- 路径长度按 UTF-16 单元计，产品按 Unicode 字符计；含增补平面字符的路径截断结果可能不同，不影响常规路径。
