[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('launch','doctor','drive','evidence','cleanup')][string]$Action,
    [ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9_-]{0,79}$')][string]$RunId,
    [ValidateSet('pin-toggle','tray-left','tray-menu','tray-show','minimize','save-text','restart','hide-escape','hide-close','legacy-hotkey','hotkey-set','hotkey-press','hotkey-conflict','hotkey-clear','archive-clear','archive-open','archive-set','archive-reset','archive-unavailable','tray-quit')][string]$Step,
    [string]$Text = "草稿回归第一行`r`n第二行：中文保存与置顶",
    [string]$Shortcut = 'CommandOrControl+Shift+D',
    [string]$ArchiveDir,
    [ValidatePattern('^[a-zA-Z0-9_-]+$')][string]$Label = 'evidence',
    [switch]$RestoreScratch
)
. "$PSScriptRoot/uia.ps1"
if (-not $RunId) {
    if ($Action -ne 'launch') { throw '必须传入 launch 输出的 RunId。' }
    $RunId = (Get-Date).ToString('yyyyMMdd-HHmmss') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,8)
}
$runDir = Join-Path $script:SkillRoot "artifacts\$RunId"
$manifestPath = Join-Path $runDir 'run.json'
function Write-Action([string]$Phase, $Detail) {
    @{ time = (Get-Date).ToString('o'); action = $Action; step = $Step; phase = $Phase; detail = $Detail } |
        ConvertTo-Json -Depth 8 -Compress | Add-Content (Join-Path $runDir 'actions.jsonl') -Encoding UTF8
}
function Start-Session {
    Assert-NoForeign $runDir
    $manifest = Read-Json $manifestPath
    $session = @($manifest.runners).Count + 1
    $stop = Join-Path $runDir 'stop-tracking'
    if (Test-Path $stop) { Remove-Item -LiteralPath $stop }
    $runnerScript = Join-Path $PSScriptRoot 'runner.ps1'
    $runner = Start-Process -FilePath 'powershell.exe' -ArgumentList "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File `"$runnerScript`" -RunDir `"$runDir`" -Session $session" -WindowStyle Hidden -PassThru
    $identity = Get-Identity (Get-CimInstance Win32_Process -Filter "ProcessId=$($runner.Id)")
    $manifest.runners = @($manifest.runners) + @($identity)
    Write-Json $manifestPath $manifest
    [void](Wait-Until {
        $apps = @(Get-Owned $runDir | Where-Object Name -EQ 'draft.exe')
        if ($apps.Count -eq 1 -and @([DraftNative]::Windows($apps[0].ProcessId)).Count -eq 1) {
            $app = Get-App $runDir
            if ([DraftNative]::IsWindowVisible($app.handle)) {
                try {
                    $pin = Find-Control (Get-WindowRoot $app) 'alwaysOnTop' @('置顶','取消置顶')
                    if ($pin.Current.IsEnabled) { return $true }
                } catch { }
            }
        }
    } '启动或 WebView2 就绪超时；检查 launch 日志。' 180)
}
function Doctor([switch]$AllowExited) {
    Assert-NoForeign $runDir
    $manifest = Read-Json $manifestPath
    $revision = (& git -C $script:Repo rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0 -or $revision -ne $manifest.revision -or $manifest.repo -ne $script:Repo) { throw '仓库路径或 HEAD 与 launch 不一致。' }
    if ((& git -C $script:Repo status --porcelain -- src src-tauri package.json package-lock.json)) { throw '产品源码或依赖文件有未提交变化，无法证明当前构建版本。' }
    $app = Get-App $runDir -AllowExited:$AllowExited
    $scratch = if (Test-Path $script:Scratch) { Read-Scratch } else { $null }
    $chord = if ($scratch) { [string]$scratch.globalShortcut } else { '' }
    $status = @{ revision = $revision; repo = $script:Repo; scratch = $script:Scratch
        app = if ($app) { Get-Identity $app.process } else { $null }
        visible = if ($app) { [DraftNative]::IsWindowVisible($app.handle) } else { $false }
        globalShortcut = $chord; summonRegistered = [bool]$chord }
    Write-Json (Join-Path $runDir 'doctor.json') $status
    $status
}
function Add-ManifestArchive([string]$Path) {
    # 文件一出现就记账：之后任何断言失败，cleanup 仍能只删除本 run 创建的归档。
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
    $manifest = Read-Json $manifestPath
    $entry = [pscustomobject]@{ path = $Path; sha256 = $hash; time = (Get-Date).ToString('o') }
    if ($manifest.PSObject.Properties['archives']) { $manifest.archives = @($manifest.archives) + @($entry) }
    else { $manifest | Add-Member -NotePropertyName archives -NotePropertyValue @($entry) }
    Write-Json $manifestPath $manifest
}
function Remove-RecordedArchives {
    $manifest = Read-Json $manifestPath
    if (-not $manifest.PSObject.Properties['archives']) { return }
    foreach ($entry in @($manifest.archives)) {
        $path = [string]$entry.path
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { Write-Action 'archive-cleanup' @{ path = $path; result = 'missing' }; continue }
        $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        if ($hash -ne $entry.sha256) { Write-Action 'archive-cleanup' @{ path = $path; result = 'hash-mismatch-kept' }; continue }
        Remove-Item -LiteralPath $path
        Write-Action 'archive-cleanup' @{ path = $path; result = 'deleted' }
    }
}
function Read-ArchiveText([string]$Path) {
    ([System.IO.File]::ReadAllText($Path, (New-Object System.Text.UTF8Encoding($false)))).Replace("`r`n","`n")
}
function Get-AlertTexts($App) {
    $all = (Get-WindowRoot $App).FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    @($all | Where-Object { $_.Current.Name -like '归档失败，草稿已保留。*' -and -not $_.Current.IsOffscreen } | ForEach-Object { $_.Current.Name })
}
function Tray-Show([switch]$Menu) {
    $app = Get-App $runDir
    if ($Menu) {
        $menus = @(Open-TrayMenu $app)
        [void](Save-Evidence $runDir 'tray-menu-before-show')
        Click-Element ($menus | Where-Object { $_.Current.Name -eq '显示' })
    } else { Click-Element (Get-TrayIcon) }
    [void](Wait-Until { [DraftNative]::IsWindowVisible($app.handle) -and -not [DraftNative]::IsIconic($app.handle) -and [DraftNative]::GetForegroundWindow() -eq $app.handle } '托盘显示后窗口未显示、取消最小化或聚焦。')
    [void](Wait-Until {
        $editor = Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')
        $editor.Current.HasKeyboardFocus
    } '托盘显示后编辑区未聚焦。')
    if (-not $Menu -and @(Get-AppMenus $app).Count) { throw '托盘左键错误地打开了菜单。' }
}
function Tray-Quit {
    $app = Get-App $runDir
    $menus = @(Open-TrayMenu $app)
    [void](Save-Evidence $runDir 'tray-menu-before-quit')
    Write-Action 'input' '右键草稿托盘，左键点击退出'
    Click-Element ($menus | Where-Object { $_.Current.Name -eq '退出' })
    [void](Wait-Until { @(Get-Owned $runDir | Where-Object Name -EQ 'draft.exe').Count -eq 0 } '托盘退出后 draft.exe 仍存活。')
}
if ($Action -eq 'launch') {
    if (Test-Path $runDir) { throw 'RunId 已存在；不覆盖证据。' }
    Assert-NoForeign $null
    if (-not [Environment]::UserInteractive -or [System.Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0) { throw '需要已解锁的 Windows 用户桌面，不能从 Session 0 驱动。' }
    if ($env:DRAFT_SMOKE -eq '1') { throw 'DRAFT_SMOKE=1 会自动退出；请用普通开发会话。' }
    $nodeVersion = (& node --version).Trim()
    if ($LASTEXITCODE -ne 0 -or [version]($nodeVersion.TrimStart('v')) -lt [version]'20.0') { throw '需要 Node 20+。' }
    $rustVersion = & rustc --version
    if ($LASTEXITCODE -ne 0) { throw '需要 Rust 工具链。' }
    Get-Command npm.cmd, cargo, git | Out-Null
    if (-not (Test-Path (Join-Path $script:Repo 'node_modules\@tauri-apps\cli'))) { throw '先在仓库运行 npm ci。' }
    $revision = (& git -C $script:Repo rev-parse HEAD).Trim()
    if ($LASTEXITCODE -ne 0) { throw '读取仓库 HEAD 失败。' }
    if ((& git -C $script:Repo status --porcelain -- src src-tauri package.json package-lock.json)) { throw '先提交产品源码或依赖变化再启动验证。' }
    New-Item -ItemType Directory -Path $runDir | Out-Null
    $scratchExisted = Test-Path $script:Scratch
    if ($scratchExisted) { Copy-Item -LiteralPath $script:Scratch -Destination (Join-Path $runDir 'scratch.before.json') }
    Write-Json $manifestPath @{ runId = $RunId; repo = $script:Repo; revision = $revision; node = $nodeVersion
        rust = $rustVersion; scratch = $script:Scratch; scratchExisted = $scratchExisted; runners = @() }
} elseif (-not (Test-Path $manifestPath)) { throw '找不到本 run 账本；禁止驱动或清理未知实例。' }
try {
    Write-Action 'begin' @{ runId = $RunId; text = if ($Step -eq 'save-text') { $Text } else { $null } }
    switch ($Action) {
        'launch' {
            Start-Session
            [void](Doctor)
            [void](Save-Evidence $runDir 'launch-ready')
            Write-Output "RunId=$RunId"
            Write-Output "Artifacts=$runDir"
        }
        'doctor' { Doctor }
        'evidence' { Save-Evidence $runDir $Label }
        'drive' {
            if (-not $Step) { throw 'drive 需要 Step。' }
            [void](Doctor)
            [void](Save-Evidence $runDir "$Step-before")
            $app = Get-App $runDir
            switch ($Step) {
                'pin-toggle' {
                    Focus-App $app
                    $button = Find-Control (Get-WindowRoot $app) 'alwaysOnTop' @('置顶','取消置顶')
                    $before = $button.Current.Name -eq '取消置顶'
                    $expected = -not $before
                    $state = Read-Scratch
                    Write-Action 'input' @{ selector = '#alwaysOnTop / 置顶 / 取消置顶'; from = $before; to = $expected }
                    Click-Element $button
                    [void](Wait-Until { Assert-Pin $app $expected } '置顶名称、原生 topmost 或 scratch.json 未同步。')
                    $after = Read-Scratch
                    if ($after.text -ne $state.text -or $after.autostart -ne $state.autostart -or [string]$after.globalShortcut -ne [string]$state.globalShortcut -or [string]$after.archiveDir -ne [string]$state.archiveDir) { throw '置顶切换破坏了文字、自启或热键偏好。' }
                }
                'tray-left' { Tray-Show }
                'tray-show' { Tray-Show -Menu }
                'tray-menu' {
                    $menus = @(Open-TrayMenu $app)
                    $hotkeySet = Find-HotkeySetItem $menus
                    if ($hotkeySet.Current.Name -match '注册失败') { throw '召唤热键菜单处于失败文案，不能当作正常菜单通过。' }
                    $chord = [string](Read-Scratch).globalShortcut
                    if (-not $chord) {
                        if ($hotkeySet.Current.Name -ne '设置召唤热键') { throw '未设置热键时托盘项应为「设置召唤热键」。' }
                    } else {
                        $display = ConvertTo-MenuShortcut $chord
                        if ($hotkeySet.Current.Name -ne "设置召唤热键（$display）") { throw "已设置热键时托盘项应为「设置召唤热键（$display）」。" }
                    }
                    $custom = [string](Read-Scratch).archiveDir
                    $archiveSet = Find-ArchiveSetItem $menus
                    if ($archiveSet.Current.Name -match '设置失败') { throw '归档文件夹菜单处于失败文案，不能当作正常菜单通过。' }
                    $expectedLabel = ConvertTo-ArchiveSetLabel $custom
                    if ($archiveSet.Current.Name -ne $expectedLabel) { throw "归档文件夹托盘项应为「$expectedLabel」，实际「$($archiveSet.Current.Name)」。" }
                    $archiveReset = $menus | Where-Object { $_.Current.Name -eq '恢复默认归档文件夹' }
                    $expectEnabled = [bool]$custom.Trim()
                    if ($archiveReset.Current.IsEnabled -ne $expectEnabled) { throw "「恢复默认归档文件夹」启用状态应为 $expectEnabled。" }
                    [void](Save-Evidence $runDir 'tray-menu-open')
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                'minimize' {
                    Focus-App $app
                    $root = Get-WindowRoot $app
                    $pattern = $root.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern)
                    $pattern.SetWindowVisualState([System.Windows.Automation.WindowVisualState]::Minimized)
                    [void](Wait-Until { [DraftNative]::IsIconic($app.handle) } '窗口未最小化。')
                }
                'save-text' {
                    Focus-App $app
                    $editor = Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')
                    $state = Read-Scratch
                    $clipboard = [System.Windows.Forms.Clipboard]::GetDataObject()
                    try {
                        $editor.SetFocus()
                        [void](Wait-Until { $editor.Current.HasKeyboardFocus } '编辑器无法获取焦点。')
                        [System.Windows.Forms.Clipboard]::SetText($Text)
                        [System.Windows.Forms.SendKeys]::SendWait('^a')
                        [System.Windows.Forms.SendKeys]::SendWait('^v')
                        Start-Sleep -Milliseconds 600
                        [void](Wait-Until { (Read-Scratch).text.Replace("`r`n","`n") -eq $Text.Replace("`r`n","`n") } '停止输入后文字未保存。')
                        if ((Get-EditorText $app).Replace("`r`n","`n") -ne $Text.Replace("`r`n","`n")) { throw '编辑器显示文字与输入不符。' }
                        $after = Read-Scratch
                        if ($after.alwaysOnTop -ne $state.alwaysOnTop -or $after.autostart -ne $state.autostart -or [string]$after.globalShortcut -ne [string]$state.globalShortcut -or [string]$after.archiveDir -ne [string]$state.archiveDir) { throw '文字保存破坏偏好。' }
                    } finally {
                        if ($null -ne $clipboard) { [System.Windows.Forms.Clipboard]::SetDataObject($clipboard,$true) }
                        else { [System.Windows.Forms.Clipboard]::Clear() }
                    }
                }
                'restart' {
                    $state = Read-Scratch
                    Tray-Quit
                    [void](Save-Evidence $runDir 'restart-exited')
                    Stop-Owned $runDir
                    Start-Session
                    $app = Get-App $runDir
                    [void](Wait-Until { (Get-EditorText $app).Replace("`r`n","`n") -eq $state.text.Replace("`r`n","`n") } '重启后未恢复文字。')
                    $after = Read-Scratch
                    if (-not (Assert-Pin $app ([bool]$state.alwaysOnTop)) -or $after.autostart -ne $state.autostart -or [string]$after.globalShortcut -ne [string]$state.globalShortcut -or [string]$after.archiveDir -ne [string]$state.archiveDir) { throw '重启后偏好不一致。' }
                }
                'hide-escape' {
                    Focus-App $app
                    (Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')).SetFocus()
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                    [void](Wait-Until { -not [DraftNative]::IsWindowVisible($app.handle) } 'Escape 未隐藏窗口。')
                    [void](Get-App $runDir)
                }
                'hide-close' {
                    Focus-App $app
                    $root = Get-WindowRoot $app
                    $close = Find-Control $root 'Close' @('关闭','Close')
                    Click-Element $close
                    [void](Wait-Until { -not [DraftNative]::IsWindowVisible($app.handle) } '关闭按钮未隐藏窗口。')
                    [void](Get-App $runDir)
                }
                'hotkey-set' {
                    $menus = @(Open-TrayMenu $app)
                    Write-Action 'input' @{ selector = '设置召唤热键'; shortcut = $Shortcut }
                    Click-Element (Find-HotkeySetItem $menus)
                    [void](Wait-Until { [DraftNative]::IsWindowVisible($app.handle) -and [DraftNative]::GetForegroundWindow() -eq $app.handle } '设置召唤热键后窗口未显示或聚焦。')
                    [void](Wait-Until {
                        $editor = Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')
                        $editor.Current.HasKeyboardFocus
                    } '设置召唤热键后编辑区未聚焦。')
                    [System.Windows.Forms.SendKeys]::SendWait((ConvertTo-SendKeys $Shortcut))
                    [void](Wait-Until { [string](Read-Scratch).globalShortcut -eq $Shortcut } '捕获后 scratch.globalShortcut 未更新。')
                    $menus = @(Open-TrayMenu $app)
                    $display = ConvertTo-MenuShortcut $Shortcut
                    if ((Find-HotkeySetItem $menus).Current.Name -ne "设置召唤热键（$display）") { throw "捕获后托盘项未显示「设置召唤热键（$display）」。" }
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                'hotkey-press' {
                    $chord = [string](Read-Scratch).globalShortcut
                    if (-not $chord) { throw '未设置召唤热键，无法按下。' }
                    $beforeVisible = [DraftNative]::IsWindowVisible($app.handle)
                    Write-Action 'input' @{ shortcut = $chord; fromVisible = $beforeVisible }
                    if ($beforeVisible) {
                        Focus-App $app
                    } else {
                        $console = [System.Diagnostics.Process]::GetCurrentProcess().MainWindowHandle
                        if ($console -eq [IntPtr]::Zero) { throw '当前终端没有可核对的原生控制台句柄；该入口记为未验证。' }
                        [void][DraftNative]::SetForegroundWindow($console)
                        if ([DraftNative]::GetForegroundWindow() -ne $console) { throw '控制台未获取焦点。' }
                    }
                    [System.Windows.Forms.SendKeys]::SendWait((ConvertTo-SendKeys $chord))
                    if ($beforeVisible) {
                        [void](Wait-Until { -not [DraftNative]::IsWindowVisible($app.handle) } '召唤热键未隐藏窗口。')
                        [void](Get-App $runDir)
                    } else {
                        [void](Wait-Until { [DraftNative]::IsWindowVisible($app.handle) -and -not [DraftNative]::IsIconic($app.handle) -and [DraftNative]::GetForegroundWindow() -eq $app.handle } '召唤热键未显示或聚焦窗口。')
                        [void](Wait-Until {
                            $editor = Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')
                            $editor.Current.HasKeyboardFocus
                        } '召唤热键显示后编辑区未聚焦。')
                    }
                }
                'hotkey-conflict' {
                    $conflict = if ($PSBoundParameters.ContainsKey('Shortcut')) { $Shortcut } else { 'CommandOrControl+Shift+Escape' }
                    $previous = [string](Read-Scratch).globalShortcut
                    $menus = @(Open-TrayMenu $app)
                    Write-Action 'input' @{ selector = '设置召唤热键'; shortcut = $conflict; expect = 'conflict' }
                    Click-Element (Find-HotkeySetItem $menus)
                    [void](Wait-Until { [DraftNative]::IsWindowVisible($app.handle) -and [DraftNative]::GetForegroundWindow() -eq $app.handle } '冲突捕获前窗口未聚焦。')
                    [System.Windows.Forms.SendKeys]::SendWait((ConvertTo-SendKeys $conflict))
                    Start-Sleep -Milliseconds 800
                    if ([string](Read-Scratch).globalShortcut -ne $previous) { throw '冲突热键覆盖了原快捷键。' }
                    $menus = @(Open-TrayMenu $app)
                    $failed = Find-HotkeySetItem $menus
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                    if ($failed.Current.Name -notmatch '注册失败') { throw '冲突后未见中文失败托盘文案；若该组合在本机可注册，记未验证并改用占用组合。' }
                }
                'hotkey-clear' {
                    $menus = @(Open-TrayMenu $app)
                    Write-Action 'input' '右键草稿托盘，左键点击清除召唤热键'
                    Click-Element ($menus | Where-Object { $_.Current.Name -eq '清除召唤热键' })
                    [void](Wait-Until { -not [string](Read-Scratch).globalShortcut } '清除后 globalShortcut 仍非空。')
                    $menus = @(Open-TrayMenu $app)
                    if ((Find-HotkeySetItem $menus).Current.Name -ne '设置召唤热键') { throw '清除后托盘项应为「设置召唤热键」。' }
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                'legacy-hotkey' {
                    if ([DraftNative]::IsWindowVisible($app.handle)) { throw '先隐藏窗口再验证旧热键。' }
                    # 将键盘输入限定在本 run 的 PowerShell 控制台，避免送入其他应用。
                    $console = [System.Diagnostics.Process]::GetCurrentProcess().MainWindowHandle
                    if ($console -eq [IntPtr]::Zero) { throw '当前终端没有可核对的原生控制台句柄；该入口记为未验证。' }
                    [void][DraftNative]::SetForegroundWindow($console)
                    if ([DraftNative]::GetForegroundWindow() -ne $console) { throw '控制台未获取焦点。' }
                    [System.Windows.Forms.SendKeys]::SendWait('^+ ')
                    Start-Sleep -Milliseconds 800
                    if ([DraftNative]::IsWindowVisible($app.handle)) { throw '旧全局热键错误地显示了窗口。' }
                }
                'archive-clear' {
                    $state = Read-Scratch
                    $expected = ([string]$state.text).Replace("`r`n","`n")
                    if (-not $expected.Trim()) { throw 'archive-clear 需要非空草稿；先运行 save-text。' }
                    $dir = Get-ArchiveDir $state
                    if (([string]$state.archiveDir).Trim() -and -not (Test-Path -LiteralPath $dir -PathType Container)) { throw "自定义归档文件夹不存在：$dir；这是 archive-unavailable 的场景。" }
                    $wasVisible = [DraftNative]::IsWindowVisible($app.handle)
                    if ($wasVisible -and (Get-EditorText $app).Replace("`r`n","`n") -ne $expected) { throw '编辑区文字与 scratch.text 不一致（保存未落盘），先等待保存。' }
                    $before = @(Get-ArchiveFiles $dir)
                    $menus = @(Open-TrayMenu $app)
                    [void](Save-Evidence $runDir 'tray-menu-before-archive')
                    Write-Action 'input' @{ selector = '归档并清空'; dir = $dir; windowVisible = $wasVisible }
                    Click-Element ($menus | Where-Object { $_.Current.Name -eq '归档并清空' })
                    $created = @(Wait-Until { $new = @(Get-ArchiveFiles $dir | Where-Object { $_ -notin $before }); if ($new.Count) { $new } } '归档后目录没有出现新的 .txt。')
                    Start-Sleep -Milliseconds 600
                    $created = @(Get-ArchiveFiles $dir | Where-Object { $_ -notin $before })
                    foreach ($file in $created) { Add-ManifestArchive $file }
                    if ($created.Count -ne 1) { throw "应恰好新增 1 个归档文件，实际 $($created.Count)：$($created -join '; ')" }
                    $file = $created[0]
                    if ((Split-Path $file -Leaf) -notmatch '^\d{4}-\d{2}-\d{2}_\d{2}-\d{2}-\d{2}(-\d+)?\.txt$') { throw "归档文件名不符合 YYYY-MM-DD_HH-MM-SS[-N].txt：$file" }
                    if ((Normalize-FolderPath (Split-Path $file -Parent)) -ine (Normalize-FolderPath $dir)) { throw "归档文件不在有效目录 $dir：$file" }
                    if ((Read-ArchiveText $file) -ne $expected) { throw '归档文件内容与归档前 scratch.text 不一致。' }
                    [void](Wait-Until { [string](Read-Scratch).text -eq '' } '归档后 scratch.text 未清空。')
                    $editorEmpty = 'not-read-window-hidden'
                    if ($wasVisible) {
                        [void](Wait-Until { (Get-EditorText $app) -eq '' } '归档后编辑区未清空。')
                        $editorEmpty = $true
                    }
                    $after = Read-Scratch
                    if ((Get-PrefSignature $after) -ne (Get-PrefSignature $state)) { throw '归档改变了置顶、自启、热键或归档文件夹偏好。' }
                    Write-Action 'observed' @{ archive = $file; windowVisible = $wasVisible; editorEmpty = $editorEmpty }
                }
                'archive-open' {
                    $state = Read-Scratch
                    $dir = Get-ArchiveDir $state
                    $custom = ([string]$state.archiveDir).Trim() -ne ''
                    $missing = $custom -and -not (Test-Path -LiteralPath $dir -PathType Container)
                    $want = Normalize-FolderPath $dir
                    $snapshot = @(Get-ExplorerFolders)
                    if (@($snapshot | Where-Object { (Normalize-FolderPath $_.path) -ieq $want }).Count) { throw "Explorer 已打开 $dir；先手动关闭该窗口再验证，助手不替用户关窗口。" }
                    $seen = @($snapshot | ForEach-Object { "$($_.hwnd)|$($_.path)" })
                    $menus = @(Open-TrayMenu $app)
                    [void](Save-Evidence $runDir 'tray-menu-before-open-archive')
                    Write-Action 'input' @{ selector = '打开归档文件夹'; dir = $dir; customMissing = $missing }
                    Click-Element ($menus | Where-Object { $_.Current.Name -eq '打开归档文件夹' })
                    $fresh = { @(Get-ExplorerFolders | Where-Object { "$($_.hwnd)|$($_.path)" -notin $seen }) }
                    if ($missing) {
                        Start-Sleep -Seconds 3
                        if (@(& $fresh).Count) { throw '自定义目录不存在，却打开了新的 Explorer 窗口。' }
                        if (Test-Path -LiteralPath $dir) { throw '打开归档文件夹创建了缺失的自定义目录。' }
                    } else {
                        $entry = Wait-Until { @(& $fresh | Where-Object { (Normalize-FolderPath $_.path) -ieq $want }) | Select-Object -First 1 } "未出现路径为 $dir 的新 Explorer 窗口。"
                        [void](Save-Evidence $runDir 'archive-open-explorer')
                        if (@($snapshot | Where-Object { $_.hwnd -eq $entry.hwnd }).Count) { throw 'Explorer 在已有窗口的标签页打开目标；不关闭用户窗口，请人工处理并以截图为证。' }
                        $entry.window.Quit()
                        [void](Wait-Until { @(Get-ExplorerFolders | Where-Object { $_.hwnd -eq $entry.hwnd }).Count -eq 0 } '新 Explorer 窗口未关闭。')
                    }
                }
                'archive-set' {
                    if (-not $ArchiveDir) { throw 'archive-set 需要 -ArchiveDir。' }
                    if (-not [System.IO.Path]::IsPathRooted($ArchiveDir)) { throw '-ArchiveDir 必须是绝对路径。' }
                    $target = Normalize-FolderPath $ArchiveDir
                    if (-not (Test-UnderDirectory $target $runDir)) { throw "-ArchiveDir 必须位于本 run 目录 $runDir 内，拒绝指向用户文件夹。" }
                    if (-not (Test-Path -LiteralPath $target -PathType Container)) { New-Item -ItemType Directory -Path $target | Out-Null }
                    $state = Read-Scratch
                    $menus = @(Open-TrayMenu $app)
                    [void](Save-Evidence $runDir 'tray-menu-before-archive-set')
                    Write-Action 'input' @{ selector = '设置归档文件夹…'; archiveDir = $target }
                    Click-Element (Find-ArchiveSetItem $menus)
                    $picker = Wait-Until { Get-FolderPicker $app } '未出现属于本 run app 的文件夹选择器（UIA 名称「文件夹:」/「Folder:」与「选择文件夹」/「Select Folder」）。'
                    try {
                        [void](Save-Evidence $runDir 'archive-picker-open')
                        $value = $null
                        if (-not $picker.edit.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$value)) { throw '文件夹输入框未暴露 ValuePattern。' }
                        $value.SetValue($target)
                        if ($value.Current.Value -ne $target) { throw '文件夹输入框读回值与设置值不符。' }
                        $invoke = $null
                        if (-not $picker.button.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) { throw '选择文件夹按钮未暴露 InvokePattern。' }
                        $invoke.Invoke()
                    } catch {
                        try { $picker.window.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close() } catch { }
                        throw
                    }
                    [void](Wait-Until { -not (Get-FolderPicker $app) } '选择文件夹后选择器未关闭。')
                    [void](Wait-Until { (Normalize-FolderPath ([string](Read-Scratch).archiveDir)) -ieq $target } 'scratch.archiveDir 未更新为所选路径。')
                    $after = Read-Scratch
                    if ($after.text -ne $state.text -or $after.alwaysOnTop -ne $state.alwaysOnTop -or $after.autostart -ne $state.autostart -or [string]$after.globalShortcut -ne [string]$state.globalShortcut) { throw '设置归档文件夹改变了文字、置顶、自启或热键。' }
                    $menus = @(Open-TrayMenu $app)
                    $expectedLabel = ConvertTo-ArchiveSetLabel ([string]$after.archiveDir)
                    $archiveSet = Find-ArchiveSetItem $menus
                    if ($archiveSet.Current.Name -ne $expectedLabel) { throw "设置项应为「$expectedLabel」，实际「$($archiveSet.Current.Name)」。" }
                    if (-not ($menus | Where-Object { $_.Current.Name -eq '恢复默认归档文件夹' }).Current.IsEnabled) { throw '设置自定义目录后「恢复默认归档文件夹」应可用。' }
                    [void](Save-Evidence $runDir 'tray-menu-archive-set')
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                'archive-reset' {
                    $state = Read-Scratch
                    if (-not ([string]$state.archiveDir).Trim()) { throw 'archive-reset 需要已设置自定义归档文件夹；先运行 archive-set。' }
                    $menus = @(Open-TrayMenu $app)
                    [void](Save-Evidence $runDir 'tray-menu-before-archive-reset')
                    Write-Action 'input' @{ selector = '恢复默认归档文件夹'; from = $state.archiveDir }
                    Click-Element ($menus | Where-Object { $_.Current.Name -eq '恢复默认归档文件夹' })
                    [void](Wait-Until { [string](Read-Scratch).archiveDir -eq '' } '恢复默认后 scratch.archiveDir 仍非空。')
                    $after = Read-Scratch
                    if ($after.text -ne $state.text -or $after.alwaysOnTop -ne $state.alwaysOnTop -or $after.autostart -ne $state.autostart -or [string]$after.globalShortcut -ne [string]$state.globalShortcut) { throw '恢复默认归档文件夹改变了文字、置顶、自启或热键。' }
                    $menus = @(Open-TrayMenu $app)
                    if ((Find-ArchiveSetItem $menus).Current.Name -ne '设置归档文件夹…（默认）') { throw '恢复默认后设置项应为「设置归档文件夹…（默认）」。' }
                    if (($menus | Where-Object { $_.Current.Name -eq '恢复默认归档文件夹' }).Current.IsEnabled) { throw '已是默认时「恢复默认归档文件夹」应置灰。' }
                    [void](Save-Evidence $runDir 'tray-menu-archive-reset')
                    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                }
                'archive-unavailable' {
                    $state = Read-Scratch
                    $dir = (Normalize-FolderPath ([string]$state.archiveDir))
                    if (-not $dir -or -not (Test-UnderDirectory $dir $runDir)) { throw "archive-unavailable 需要本 run 目录内的自定义归档文件夹；先运行 archive-set -ArchiveDir <$runDir 内路径>。" }
                    if (-not (Test-Path -LiteralPath $dir -PathType Container)) { throw "自定义归档文件夹不存在：$dir" }
                    $expected = ([string]$state.text).Replace("`r`n","`n")
                    if (-not $expected.Trim()) { throw 'archive-unavailable 需要非空草稿；先运行 save-text。' }
                    $defaultDir = Get-ArchiveDir ([pscustomobject]@{ archiveDir = '' })
                    $defaultBefore = @(Get-ArchiveFiles $defaultDir)
                    $gone = "$dir.gone-" + (Get-Date).ToString('yyyyMMdd-HHmmss')
                    Move-Item -LiteralPath $dir -Destination $gone
                    try {
                        Write-Action 'input' @{ renamed = $dir; to = $gone }
                        if ([DraftNative]::IsWindowVisible($app.handle)) {
                            Focus-App $app
                            (Find-Control (Get-WindowRoot $app) 'editor' @('草稿内容')).SetFocus()
                            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                            [void](Wait-Until { -not [DraftNative]::IsWindowVisible($app.handle) } 'Escape 未隐藏窗口。')
                            [void](Get-App $runDir)
                        }
                        $menus = @(Open-TrayMenu $app)
                        [void](Save-Evidence $runDir 'tray-menu-before-archive-unavailable')
                        Write-Action 'input' @{ selector = '归档并清空'; dir = $dir; windowVisible = $false }
                        Click-Element ($menus | Where-Object { $_.Current.Name -eq '归档并清空' })
                        [void](Wait-Until { [DraftNative]::IsWindowVisible($app.handle) } '归档失败后窗口未显示。')
                        $alerts = @(Wait-Until { $found = @(Get-AlertTexts $app); if ($found.Count) { $found } } 'UIA 未见归档失败提示；以截图为证并报告该项未验证。')
                        if ($alerts.Count -ne 1 -or -not $alerts[0].StartsWith('归档失败，草稿已保留。归档文件夹不可用：')) { throw "提示文字不符：$($alerts -join ' | ')" }
                        [void](Save-Evidence $runDir 'archive-unavailable-alert')
                        if ([string](Read-Scratch).text -ne [string]$state.text) { throw '归档失败后 scratch.text 被改动。' }
                        if (Test-Path -LiteralPath $dir) { throw '失败的归档重新创建了缺失的自定义目录。' }
                        if (@(Get-ArchiveFiles $defaultDir | Where-Object { $_ -notin $defaultBefore }).Count) { throw '失败的归档回退写入了默认目录。' }
                        if ((Get-EditorText $app).Replace("`r`n","`n") -ne $expected) { throw '归档失败后编辑区文字未保留。' }
                    } finally {
                        if (-not (Test-Path -LiteralPath $dir) -and (Test-Path -LiteralPath $gone)) { Move-Item -LiteralPath $gone -Destination $dir }
                    }
                    if (-not (Test-Path -LiteralPath $dir -PathType Container)) { throw "未能把 $gone 改回 $dir。" }
                }
                'tray-quit' { Tray-Quit }
            }
            [void](Save-Evidence $runDir "$Step-after")
        }
        'cleanup' {
            Stop-Owned $runDir
            if ($RestoreScratch) {
                Assert-NoForeign $runDir
                $manifest = Read-Json $manifestPath
                if ($manifest.scratchExisted) { Copy-Item (Join-Path $runDir 'scratch.before.json') -Destination $script:Scratch -Force }
                elseif (Test-Path $script:Scratch) { Remove-Item -LiteralPath $script:Scratch }
                Remove-RecordedArchives
            }
            [void](Save-Evidence $runDir 'cleanup-after')
            Write-Output "已清理本 run 进程；证据保留于 $runDir"
        }
    }
    Write-Action 'pass' @{ artifacts = $runDir }
} catch {
    Write-Action 'fail' $_.Exception.Message
    try { [void](Save-Evidence $runDir 'failure') } catch { $_ | Out-String | Add-Content (Join-Path $runDir 'evidence-error.txt') -Encoding UTF8 }
    if ($Action -eq 'launch' -or $Step -eq 'restart') { Stop-Owned $runDir }
    throw
}
