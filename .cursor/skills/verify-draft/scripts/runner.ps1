param([Parameter(Mandatory)][string]$RunDir, [Parameter(Mandatory)][int]$Session)
. "$PSScriptRoot/common.ps1"
Set-Location $script:Repo
$records = @((Get-Identity (Get-CimInstance Win32_Process -Filter "ProcessId=$PID")))
$ledger = Join-Path $RunDir "tree-$Session.json"
Write-Json $ledger $records
try {
    $child = Start-Process -FilePath $env:ComSpec -ArgumentList '/d /s /c "npm start"' -WorkingDirectory $script:Repo -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $RunDir "launch-$Session.stdout.txt") -RedirectStandardError (Join-Path $RunDir "launch-$Session.stderr.txt")
    $records += Get-Identity (Get-CimInstance Win32_Process -Filter "ProcessId=$($child.Id)")
    while (-not (Test-Path (Join-Path $RunDir 'stop-tracking'))) {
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
        Write-Json $ledger $records
        Start-Sleep -Milliseconds 100
    }
} catch {
    $_ | Out-String | Set-Content (Join-Path $RunDir "runner-$Session.error.txt") -Encoding UTF8
    throw
}
