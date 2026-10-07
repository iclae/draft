. "$PSScriptRoot/common.ps1"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
if (-not ('DraftNative' -as [type])) {
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class DraftNative {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc p, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
    public static IntPtr[] Windows(int pid) {
        var result = new List<IntPtr>();
        EnumWindows((h,l) => { uint p; GetWindowThreadProcessId(h,out p);
            var s = new StringBuilder(512); GetWindowText(h,s,512);
            if(p == pid && s.ToString() == "草稿") result.Add(h); return true; }, IntPtr.Zero);
        return result.ToArray();
    }
}
'@
}
[void][DraftNative]::SetProcessDPIAware()
function Wait-Until([scriptblock]$Check, [string]$Message, [int]$Seconds = 15) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    do {
        $value = & $Check
        if ($value) { return $value }
        Start-Sleep -Milliseconds 150
    } while ((Get-Date) -lt $deadline)
    throw $Message
}
function Get-App($RunDir, [switch]$AllowExited) {
    $apps = @(Get-Owned $RunDir | Where-Object { $_.Name -eq 'draft.exe' })
    if ($AllowExited -and $apps.Count -eq 0) { return $null }
    if ($apps.Count -ne 1) { throw "需要唯一的本 run draft.exe，实际 $($apps.Count) 个。" }
    $expected = Join-Path $script:Repo 'src-tauri\target\debug\draft.exe'
    if ($apps[0].ExecutablePath -ne $expected) { throw "可执行文件路径不符：$($apps[0].ExecutablePath)" }
    $handles = @([DraftNative]::Windows($apps[0].ProcessId))
    if ($handles.Count -ne 1) { throw '需要唯一的「草稿」窗口，包括隐藏窗口。' }
    [pscustomobject]@{ process = $apps[0]; handle = $handles[0] }
}
function Get-WindowRoot($App) { [System.Windows.Automation.AutomationElement]::FromHandle($App.handle) }
function Find-Control($Root, [string]$Id, [string[]]$Names) {
    $all = $Root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    $matches = @($all | Where-Object { $_.Current.AutomationId -eq $Id -and -not $_.Current.IsOffscreen })
    if (-not $matches.Count) { $matches = @($all | Where-Object { $_.Current.Name -in $Names -and -not $_.Current.IsOffscreen }) }
    if ($matches.Count -ne 1) { throw "UIA 控件 $Id/$($Names -join '/') 不唯一或不可见；保留树并报告阻塞。" }
    $matches[0]
}
function Focus-App($App) {
    if (-not [DraftNative]::IsWindowVisible($App.handle) -or [DraftNative]::IsIconic($App.handle)) { throw '窗口隐藏或最小化；先用托盘显示。' }
    [void][DraftNative]::SetForegroundWindow($App.handle)
    [void](Wait-Until { [DraftNative]::GetForegroundWindow() -eq $App.handle } '无法获得前台焦点，拒绝发送键盘输入。')
}
function Click-Element($Element, [switch]$Right) {
    if ($Element.Current.IsOffscreen -or -not $Element.Current.IsEnabled) { throw '目标不可见或禁用。' }
    $rect = $Element.Current.BoundingRectangle
    if ($rect.IsEmpty -or $rect.Width -le 0 -or $rect.Height -le 0) { throw '目标没有可点击边界。' }
    [void][DraftNative]::SetCursorPos([int]($rect.X + $rect.Width / 2), [int]($rect.Y + $rect.Height / 2))
    if ($Right) { $down = 8; $up = 16 } else { $down = 2; $up = 4 }
    [DraftNative]::mouse_event($down,0,0,0,[UIntPtr]::Zero)
    [DraftNative]::mouse_event($up,0,0,0,[UIntPtr]::Zero)
}
function Get-TrayIcon {
    $shellPids = @(Get-Process explorer -ErrorAction Stop | ForEach-Object Id)
    $desktop = [System.Windows.Automation.AutomationElement]::RootElement
    $tops = $desktop.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)
    $items = @()
    foreach ($top in $tops) {
        if ($top.Current.ProcessId -in $shellPids) {
            $items += @($top.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition))
        }
    }
    $icons = @($items | Where-Object { $_.Current.Name -eq '草稿' -and -not $_.Current.IsOffscreen })
    if ($icons.Count -eq 1) { return $icons[0] }
    if ($icons.Count -gt 1) { throw '多个同名托盘图标；拒绝猜测。' }
    $overflow = @($items | Where-Object {
        $_.Current.Name -in @('显示隐藏的图标','Show hidden icons','隐藏图标菜单','Hidden icon menu') -and
        $_.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button -and -not $_.Current.IsOffscreen
    })
    if ($overflow.Count -ne 1) { throw '未找到唯一「草稿」托盘图标或隐藏图标按钮；检查已保存的桌面 UIA 树。' }
    Click-Element $overflow[0]
    Start-Sleep -Milliseconds 400
    $tops = $desktop.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)
    $icons = @()
    foreach ($top in $tops) {
        if ($top.Current.ProcessId -in $shellPids) {
            $icons += @($top.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition) | Where-Object { $_.Current.Name -eq '草稿' -and -not $_.Current.IsOffscreen })
        }
    }
    if ($icons.Count -ne 1) { throw '展开隐藏图标后仍未找到唯一「草稿」；拒绝坐标猜测。' }
    $icons[0]
}
function Get-AppMenus($App) {
    $condition = New-Object System.Windows.Automation.AndCondition -ArgumentList @(
        (New-Object System.Windows.Automation.PropertyCondition -ArgumentList @([System.Windows.Automation.AutomationElement]::ProcessIdProperty, [int]$App.process.ProcessId)),
        (New-Object System.Windows.Automation.PropertyCondition -ArgumentList @([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::MenuItem)))
    @([System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition) | Where-Object { -not $_.Current.IsOffscreen })
}
function ConvertTo-SendKeys([string]$Shortcut) {
    if (-not $Shortcut) { throw '需要 Shortcut。' }
    $modifiers = ''
    $main = $null
    foreach ($part in @($Shortcut -split '\+')) {
        switch -Regex ($part) {
            '^(CommandOrControl|Control|Ctrl)$' { $modifiers += '^' }
            '^(Command|Cmd|Super|Meta|Win)$' { $modifiers += '^' }
            '^Alt$' { $modifiers += '%' }
            '^Shift$' { $modifiers += '+' }
            '^Space$' { $main = ' ' }
            '^Esc(ape)?$' { $main = '{ESC}' }
            '^Tab$' { $main = '{TAB}' }
            '^Enter$' { $main = '{ENTER}' }
            '^Delete$' { $main = '{DEL}' }
            '^Backspace$' { $main = '{BACKSPACE}' }
            '^(Up|Down|Left|Right)$' { $main = "{$part}" }
            '^F\d{1,2}$' { $main = "{$part}" }
            '^[A-Za-z0-9]$' { $main = $part.ToLower() }
            default { throw "无法把 $Shortcut 转为 SendKeys。" }
        }
    }
    if ($null -eq $main) { throw "Shortcut 缺少主键：$Shortcut" }
    $modifiers + $main
}
function ConvertTo-MenuShortcut([string]$Shortcut) {
    if (-not $Shortcut) { return '' }
    ((($Shortcut -replace 'CommandOrControl','Ctrl') -replace 'Command','Cmd') -replace 'Control','Ctrl')
}
function Find-HotkeySetItem($Menus) {
    $found = @($Menus | Where-Object { $_.Current.Name -like '设置召唤热键*' })
    if ($found.Count -ne 1) { throw '菜单缺少唯一「设置召唤热键」。' }
    $found[0]
}
function Find-ArchiveSetItem($Menus) {
    $found = @($Menus | Where-Object { $_.Current.Name -like '设置归档文件夹…*' })
    if ($found.Count -ne 1) { throw '菜单缺少唯一「设置归档文件夹…」。' }
    $found[0]
}
function Open-TrayMenu($App) {
    Click-Element (Get-TrayIcon) -Right
    $menus = @(Wait-Until { $found = @(Get-AppMenus $App); if ($found.Count) { $found } } '托盘右键菜单未出现。')
    foreach ($name in @('显示','归档并清空','打开归档文件夹','恢复默认归档文件夹','开机自启','清除召唤热键','退出')) {
        if (@($menus | Where-Object { $_.Current.Name -eq $name }).Count -ne 1) { throw "菜单缺少唯一「$name」，也可能自启恢复失败；记录失败提示。" }
    }
    [void](Find-HotkeySetItem $menus)
    [void](Find-ArchiveSetItem $menus)
    $menus
}
function Get-EditorText($App) {
    $editor = Find-Control (Get-WindowRoot $App) 'editor' @('草稿内容')
    $pattern = $null
    if ($editor.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) { return $pattern.Current.Value }
    if ($editor.TryGetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern, [ref]$pattern)) { return $pattern.DocumentRange.GetText(-1) }
    throw '编辑器未暴露 ValuePattern/TextPattern，无法证明文字恢复。'
}
function Read-Scratch {
    if (-not (Test-Path $script:Scratch)) { return [pscustomobject]@{ text = ''; alwaysOnTop = $true; autostart = $false; globalShortcut = ''; archiveDir = '' } }
    $state = Read-Json $script:Scratch
    # 与 store.rs 的旧文件默认值保持一致；损坏的 JSON 仍作为失败证据报告。
    if (-not $state.PSObject.Properties['autostart']) { $state | Add-Member -NotePropertyName autostart -NotePropertyValue $false }
    if (-not $state.PSObject.Properties['alwaysOnTop']) { $state | Add-Member -NotePropertyName alwaysOnTop -NotePropertyValue $true }
    if (-not $state.PSObject.Properties['text']) { $state | Add-Member -NotePropertyName text -NotePropertyValue '' }
    if (-not $state.PSObject.Properties['globalShortcut']) { $state | Add-Member -NotePropertyName globalShortcut -NotePropertyValue '' }
    if (-not $state.PSObject.Properties['archiveDir']) { $state | Add-Member -NotePropertyName archiveDir -NotePropertyValue '' }
    $state
}
function Get-ArchiveDir($Scratch = (Read-Scratch)) {
    $custom = ([string]$Scratch.archiveDir).Trim()
    if ($custom) { return $custom }
    Join-Path $env:APPDATA 'com.iclae.draft\archive'
}
function ConvertTo-ArchiveSetLabel([string]$Custom) {
    $custom = $Custom.Trim()
    $max = 36
    if (-not $custom) { $shown = '默认' }
    elseif ($custom.Length -le $max) { $shown = $custom }
    else {
        $head = [int][math]::Floor($max / 2)
        $tail = $max - 1 - $head
        $shown = $custom.Substring(0, $head) + '…' + $custom.Substring($custom.Length - $tail)
    }
    "设置归档文件夹…（$shown）"
}
function Get-ArchiveFiles([string]$Dir) {
    if (-not (Test-Path -LiteralPath $Dir -PathType Container)) { return @() }
    @(Get-ChildItem -LiteralPath $Dir -Filter '*.txt' -File | ForEach-Object FullName)
}
function Get-PrefSignature($Scratch) {
    "$($Scratch.alwaysOnTop)|$($Scratch.autostart)|$($Scratch.globalShortcut)|$($Scratch.archiveDir)"
}
function Normalize-FolderPath([string]$Path) {
    try { $Path = [System.IO.Path]::GetFullPath($Path) } catch { }
    $Path.TrimEnd('\')
}
function Test-UnderDirectory([string]$Path, [string]$Root) {
    (Normalize-FolderPath $Path).StartsWith((Normalize-FolderPath $Root) + '\', [System.StringComparison]::OrdinalIgnoreCase)
}
function Get-ExplorerFolders {
    $shell = New-Object -ComObject Shell.Application
    $result = @()
    foreach ($window in @($shell.Windows())) {
        try {
            $path = [string]$window.Document.Folder.Self.Path
            if ($path) { $result += [pscustomobject]@{ hwnd = [int64]$window.HWND; path = $path; window = $window } }
        } catch { }
    }
    $result
}
function Get-FolderPicker($App) {
    $byApp = New-Object System.Windows.Automation.PropertyCondition -ArgumentList @([System.Windows.Automation.AutomationElement]::ProcessIdProperty, [int]$App.process.ProcessId)
    $found = @()
    foreach ($top in @([System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $byApp))) {
        if ($top.Current.NativeWindowHandle -eq [int64]$App.handle -or $top.Current.IsOffscreen) { continue }
        $all = @($top.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition))
        $edits = @($all | Where-Object { $_.Current.ControlType -eq [System.Windows.Automation.ControlType]::Edit -and $_.Current.Name -match '^(文件夹|Folder)\s*[:：]?$' })
        $buttons = @($all | Where-Object { $_.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button -and $_.Current.Name -match '^(选择文件夹|Select Folder)(\(.\))?$' })
        if ($edits.Count -eq 1 -and $buttons.Count -eq 1) { $found += [pscustomobject]@{ window = $top; edit = $edits[0]; button = $buttons[0] } }
    }
    if ($found.Count -eq 1) { $found[0] }
}
function Assert-Pin($App, [bool]$Expected) {
    $button = Find-Control (Get-WindowRoot $App) 'alwaysOnTop' @('置顶','取消置顶')
    $label = if ($Expected) { '取消置顶' } else { '置顶' }
    $topmost = ([DraftNative]::GetWindowLong($App.handle, -20) -band 8) -ne 0
    $button.Current.Name -eq $label -and $button.Current.IsEnabled -and $topmost -eq $Expected -and
    (Read-Scratch).alwaysOnTop -eq $Expected
}
function Save-Evidence($RunDir, [string]$Label) {
    $stamp = (Get-Date).ToString('yyyyMMdd-HHmmss-fff') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,6)
    $prefix = Join-Path $RunDir "$stamp-$Label"
    $apps = @(Get-Owned $RunDir | Where-Object Name -EQ 'draft.exe')
    $windows = @()
    foreach ($app in $apps) {
        foreach ($handle in @([DraftNative]::Windows($app.ProcessId))) {
            $windows += [pscustomobject]@{ pid = $app.ProcessId; handle = $handle.ToInt64(); title = '草稿'
                visible = [DraftNative]::IsWindowVisible($handle); minimized = [DraftNative]::IsIconic($handle)
                topmost = (([DraftNative]::GetWindowLong($handle,-20) -band 8) -ne 0) }
        }
    }
    Write-Json "$prefix.state.json" @{ time = (Get-Date).ToString('o'); windows = $windows; owned = @(Get-Owned $RunDir | ForEach-Object { Get-Identity $_ }); scratchExists = (Test-Path $script:Scratch) }
    if (Test-Path $script:Scratch) { Copy-Item -LiteralPath $script:Scratch -Destination "$prefix.scratch.json" }
    $tree = @()
    $desktop = [System.Windows.Automation.AutomationElement]::RootElement
    $shellPids = @(Get-Process explorer -ErrorAction SilentlyContinue | ForEach-Object Id)
    $appIds = @($apps | ForEach-Object { $_.ProcessId })
    foreach ($top in $desktop.FindAll([System.Windows.Automation.TreeScope]::Children,[System.Windows.Automation.Condition]::TrueCondition)) {
        if ($top.Current.ProcessId -notin $appIds -and $top.Current.ProcessId -notin $shellPids) { continue }
        foreach ($element in @($top) + @($top.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition))) {
            try {
                $current = $element.Current
                $toggle = $null; $toggleValue = $null
                if ($element.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern,[ref]$toggle)) { $toggleValue = $toggle.Current.ToggleState.ToString() }
                $tree += [pscustomobject]@{ name = $current.Name; id = $current.AutomationId; type = $current.ControlType.ProgrammaticName
                    pid = $current.ProcessId; offscreen = $current.IsOffscreen; enabled = $current.IsEnabled
                    focused = $current.HasKeyboardFocus; itemStatus = $current.ItemStatus; toggle = $toggleValue; rect = $current.BoundingRectangle.ToString() }
            } catch { $tree += @{ unavailable = $_.Exception.Message } }
        }
    }
    Write-Json "$prefix.uia.json" $tree
    $bounds = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size)
        $bitmap.Save("$prefix.png",[System.Drawing.Imaging.ImageFormat]::Png)
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
    $prefix
}
