Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw '此助手只能在 Windows 交互桌面执行。' }
$script:SkillRoot = Split-Path $PSScriptRoot -Parent
$script:Repo = (Resolve-Path (Join-Path $script:SkillRoot '../../..')).Path
$script:Scratch = Join-Path $env:APPDATA 'com.iclae.draft\scratch.json'
function Write-Json($Path, $Value) {
    $temp = "$Path.$PID.tmp"
    $Value | ConvertTo-Json -Depth 15 | Set-Content -LiteralPath $temp -Encoding UTF8
    Move-Item -LiteralPath $temp -Destination $Path -Force
}
function Read-Json($Path) {
    for ($attempt = 0; $attempt -lt 5; $attempt++) {
        try { return (Get-Content -LiteralPath $Path -Raw -Encoding UTF8 | ConvertFrom-Json) }
        catch {
            if ($attempt -eq 4) { throw }
            Start-Sleep -Milliseconds 50
        }
    }
}
function Get-Identity($Process) {
    [pscustomobject]@{ pid = [int]$Process.ProcessId; parent = [int]$Process.ParentProcessId
        created = $Process.CreationDate.ToUniversalTime().ToString('o')
        executable = $Process.ExecutablePath; command = $Process.CommandLine }
}
function Same-Process($Record, $Process) {
    $null -ne $Process -and $Record.pid -eq $Process.ProcessId -and
    $Record.created -eq $Process.CreationDate.ToUniversalTime().ToString('o') -and
    $Record.executable -eq $Process.ExecutablePath
}
function Get-Ledger($RunDir) {
    $records = @()
    foreach ($file in @(Get-ChildItem -LiteralPath $RunDir -Filter 'tree-*.json')) {
        $records += @(Read-Json $file.FullName)
    }
    $manifest = Read-Json (Join-Path $RunDir 'run.json')
    $records += @($manifest.runners)
    @($records | Sort-Object pid, created -Unique)
}
function Get-Owned($RunDir) {
    $records = @(Get-Ledger $RunDir)
    @(Get-CimInstance Win32_Process | Where-Object {
        $process = $_
        @($records | Where-Object { Same-Process $_ $process }).Count -gt 0
    })
}
function Assert-NoForeign($RunDir) {
    $owned = @()
    if ($RunDir -and (Test-Path (Join-Path $RunDir 'run.json'))) { $owned = @(Get-Owned $RunDir | ForEach-Object { $_.ProcessId }) }
    $foreign = @(Get-CimInstance Win32_Process | Where-Object {
        ($_.Name -match '^(draft|tauri|tauri-cli)(\.exe)?$' -or
         ($_.Name -match '^(node|cmd|cargo)(\.exe)?$' -and $_.CommandLine -match '(?i)(@tauri-apps[\\/]cli|\btauri\s+dev\b|\bcargo\s+run\b.*draft)')) -and
        $_.ProcessId -notin $owned
    })
    # 编译尚未产生 draft.exe 时，也不能接管另一个助手的启动会话。
    foreach ($file in @(Get-ChildItem (Join-Path $script:SkillRoot 'artifacts') -Filter run.json -Recurse)) {
        if ($RunDir -and $file.Directory.FullName -eq $RunDir) { continue }
        foreach ($record in @((Read-Json $file.FullName).runners)) {
            $process = Get-CimInstance Win32_Process -Filter "ProcessId=$($record.pid)"
            if (Same-Process $record $process) { $foreign += $process }
        }
    }
    if ($foreign.Count) { throw "拒绝驱动外部 draft/tauri 会话，PID：$($foreign.ProcessId -join ',')" }
}
function Stop-Owned($RunDir) {
    # 先停止账本写入，再按 PID + 创建时间 + 路径核对；证据和账本均保留。
    New-Item -ItemType File -Path (Join-Path $RunDir 'stop-tracking') -Force | Out-Null
    Start-Sleep -Milliseconds 500
    $records = @(Get-Ledger $RunDir)
    $all = @(Get-CimInstance Win32_Process)
    do {
        $added = $false
        foreach ($process in $all) {
            if (@($records | Where-Object { Same-Process $_ $process }).Count) { continue }
            $parent = $all | Where-Object ProcessId -EQ $process.ParentProcessId | Select-Object -First 1
            if ($null -ne $parent -and $process.CreationDate -ge $parent.CreationDate -and @($records | Where-Object { Same-Process $_ $parent }).Count) {
                $records += Get-Identity $process
                $added = $true
            }
        }
    } while ($added)
    Write-Json (Join-Path $RunDir 'tree-cleanup.json') $records
    $records = @($records | Sort-Object created -Descending)
    foreach ($record in $records) {
        $process = Get-CimInstance Win32_Process -Filter "ProcessId=$($record.pid)"
        if (Same-Process $record $process) { Stop-Process -Id $record.pid -Force -ErrorAction SilentlyContinue }
    }
    Start-Sleep -Milliseconds 500
    if (@(Get-Owned $RunDir).Count) { throw '本 run 进程仍存活；保留证据，尚未恢复草稿。' }
}
