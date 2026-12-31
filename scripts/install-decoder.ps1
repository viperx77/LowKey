# Optional local install. Run from a portable LowKey folder.
$ErrorActionPreference = 'Stop'
$dest = Join-Path (Split-Path $PSScriptRoot) 'vgm'
if (Test-Path -LiteralPath $dest) { throw "Already present: $dest. Move the existing decoder aside to replace it." }
$cache = Join-Path ([IO.Path]::GetTempPath()) 'LowKey-decoder'
& "$PSScriptRoot/get-dependencies.ps1" -DecoderOnly -Cache $cache
Expand-Archive -LiteralPath "$cache/vgmstream-win64.zip" -DestinationPath $dest
if (!(Test-Path "$dest/vgmstream-cli.exe")) { throw 'Missing vgmstream CLI' }
Write-Host "Installed vgmstream r2168 in $dest"
