[CmdletBinding()]
param([string]$Cache = "$PSScriptRoot/../target/distribution/cache", [switch]$DecoderOnly)
$ErrorActionPreference = 'Stop'
$manifest = Get-Content "$PSScriptRoot/../dependencies.json" -Raw | ConvertFrom-Json
New-Item -ItemType Directory -Force -Path $Cache | Out-Null
foreach ($item in $manifest.PSObject.Properties) {
    $name = $item.Name
    if (($name -eq 'vgmstream-win64.zip') -ne $DecoderOnly.IsPresent) { continue }
    $info = $item.Value
    if ($name -notmatch '^[A-Za-z0-9][A-Za-z0-9_.-]+$' -or $info.sha256 -notmatch '^[a-f0-9]{64}$') {
        throw "Invalid dependency entry $name"
    }
    $file = Join-Path $Cache $name
    if ((Test-Path -LiteralPath $file) -and (Get-FileHash -LiteralPath $file).Hash -eq $info.sha256) { continue }
    Write-Host "Fetching $name"
    $part = "$file.$([guid]::NewGuid()).part"
    curl.exe --fail --silent --show-error --location --proto '=https' --retry 3 --connect-timeout 30 --max-time 900 --output $part $info.url
    if ($LASTEXITCODE -or (Get-FileHash -LiteralPath $part).Hash -ne $info.sha256) {
        throw "Failed download or SHA-256 mismatch for $name"
    }
    Move-Item -LiteralPath $part -Destination $file -Force
}
