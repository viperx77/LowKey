#Requires -Version 7.2
param([Parameter(Mandatory)][string]$Directory,[Parameter(Mandatory)][string]$Tag)
$ErrorActionPreference = 'Stop'
$dest = Join-Path ([IO.Path]::GetTempPath()) "LowKey release $([guid]::NewGuid())"
$hashes = Get-Content -LiteralPath "$Directory/SHA256SUMS.txt"
$setup = "LowKey-$Tag-setup-x64.exe"
if ($hashes.Count -ne 3 -or $hashes -notcontains "$((Get-FileHash "$Directory/$setup").Hash)  $setup") { throw 'Missing or incorrect installer checksum' }
try {
    foreach ($part in 'win-x64','cuda-addon') {
        $name = "LowKey-$Tag-$part.zip"
        $zip = "$Directory/$name"
        if ($hashes -notcontains "$((Get-FileHash -LiteralPath $zip).Hash)  $name") { throw "Bad checksum for $name" }
        [IO.Compression.ZipFile]::ExtractToDirectory($zip,$dest)
    }
    foreach ($path in 'LowKey.json','Library','Guides','References','Rocksmith','.git','backups') {
        if (Test-Path -LiteralPath "$dest/$path") { throw "Unexpected personal path: $path" }
    }
    foreach ($path in 'LowKey.exe','DirectML.dll','htdemucs.onnx','assets/A Minor Scale.mp3','LowKey.example.json','licenses/rust.txt',
        'gpu/core.onnx','gpu/onnxruntime.dll','gpu/onnxruntime_providers_shared.dll','gpu/onnxruntime_providers_cuda.dll','gpu/licenses/rust.txt') {
        if (!(Test-Path -LiteralPath "$dest/$path" -PathType Leaf)) { throw "Missing $path" }
    }
    if ((& "$dest/gpu/lowkey-cuda.exe" --version) -cne "LowKey CUDA $($Tag.Substring(1))") { throw 'Unexpected CUDA version' }
    if ((& "$dest/LowKey.exe" --version) -cne "LowKey $($Tag.Substring(1))") { throw 'Unexpected app version' }
    node "$PSScriptRoot/smoke.cjs" $dest --import
    if ($LASTEXITCODE) { throw 'Packaged application smoke test failed' }
} finally {
    if (Test-Path -LiteralPath $dest) {
        $root = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
        $resolved = (Resolve-Path -LiteralPath $dest).Path
        if ($resolved -eq $dest -and $resolved.StartsWith($root) -and (Split-Path $resolved -Leaf) -match '^LowKey release [a-f0-9-]{36}$') {
            Remove-Item -LiteralPath $resolved -Recurse -Force
        }
    }
}
