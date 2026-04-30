$ErrorActionPreference = 'Stop'

# Article V.1/V.3 — No secret in source. Key loaded from Windows Credential Manager only.
$cred = Get-StoredCredential -Target 'autarch-os/VENICE_API_KEY' -ErrorAction SilentlyContinue
if (-not $cred) {
    Write-Error '[AUTARCH V.3] Credential not found in Windows Credential Manager (autarch-os/VENICE_API_KEY). Run scripts/setup-credentials.ps1 to register it.'
    exit 2
}
$key = $cred.GetNetworkCredential().Password

$payload = @{
    model = 'venice-uncensored'
    messages = @(
        @{ role = 'user'; content = 'Ping from accordion-be: validate key (server-side test)' }
    )
}

$body = $payload | ConvertTo-Json -Depth 6

try {
    $resp = Invoke-RestMethod -Uri 'https://api.venice.ai/api/v1/chat/completions' -Method Post -Headers @{ Authorization = "Bearer $key"; 'Content-Type' = 'application/json' } -Body $body -ErrorAction Stop
    $resp | ConvertTo-Json -Depth 6
} catch {
    Write-Error $_.Exception.Message
    exit 3
}
