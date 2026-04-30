param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$Command
)

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

if (-not $Command -or $Command.Count -eq 0) {
    return
}

if ($Command.Count -eq 1) {
    & $Command[0]
}
else {
    & $Command[0] $Command[1..($Command.Count - 1)]
}
exit $LASTEXITCODE
