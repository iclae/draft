[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$failed = $false
foreach ($file in Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*.ps1') {
    $tokens = $null
    $parseErrors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$parseErrors)
    if ($parseErrors.Count) {
        $failed = $true
        foreach ($problem in $parseErrors) {
            Write-Output "$($file.Name):$($problem.Extent.StartLineNumber): $($problem.Message)"
        }
    } else { Write-Output "$($file.Name)：语法通过" }
}
if ($failed) { throw 'PowerShell 语法检查失败。' }
