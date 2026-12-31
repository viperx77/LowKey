#Requires -Version 7.2
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
$Installer = (Resolve-Path -LiteralPath $Installer).Path
if (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\LowKey.BassPractice_is1') {
    throw 'Use a test account without an existing LowKey installer registration.'
}
$root = Join-Path ([IO.Path]::GetTempPath()) "LowKey install $([guid]::NewGuid())"
$signature = (Get-AuthenticodeSignature -LiteralPath $Installer).SignerCertificate.Thumbprint
function Invoke-SetupProcess([string]$Path,[string]$Options) {
    $p = Start-Process -WindowStyle Hidden -FilePath $Path -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $Options" -Wait -PassThru
    if ($p.ExitCode) { throw "Setup returned $($p.ExitCode)" }
}
try {
    Invoke-SetupProcess $Installer "/NOICONS /TASKS=`"`" /DIR=`"$root`""
    foreach ($file in 'LowKey.exe','DirectML.dll','htdemucs.onnx','unins000.exe','assets/A Minor Scale.mp3') {
        if (!(Test-Path -LiteralPath "$root\$file" -PathType Leaf)) { throw "Missing installed file $file" }
    }
    if (Test-Path "$env:SystemRoot/System32/nvcuda.dll") {
        foreach ($file in 'lowkey-cuda.exe','core.onnx','onnxruntime.dll','onnxruntime_providers_cuda.dll','onnxruntime_providers_shared.dll') {
            if (!(Test-Path -LiteralPath "$root/gpu/$file")) { throw "Missing GPU component $file" }
        }
    }
    foreach ($file in 'LowKey.exe','unins000.exe') {
        if ($signature -ne (Get-AuthenticodeSignature -LiteralPath "$root\$file").SignerCertificate.Thumbprint) {
            throw "Signature mismatch on $file"
        }
    }
    if (Test-Path -LiteralPath "$root/LowKey.json") { throw 'Unexpected first-run configuration' }
    if ((& "$root/LowKey.exe" --version) -notmatch '^LowKey \d+\.\d+\.\d+') { throw 'Launch failed' }
    New-Item -ItemType Directory -Path "$root/Library" | Out-Null
    Set-Content "$root/Library/test.track" 'keep'
    Set-Content "$root/LowKey.json" '{}'
    Invoke-SetupProcess $Installer "/NOICONS /TASKS=`"`" /DIR=`"$root`""
    if ((Get-Content "$root/Library/test.track") -ne 'keep' -or (Get-Content "$root/LowKey.json") -ne '{}') {
        throw 'Upgrade changed user files'
    }
    Invoke-SetupProcess "$root/unins000.exe" ''
    if ((Test-Path "$root/LowKey.exe") -or (Get-Content "$root/Library/test.track") -ne 'keep' -or (Get-Content "$root/LowKey.json") -ne '{}') {
        throw 'Uninstall failed or changed user files'
    }
    Write-Host 'Installer, signature consistency, upgrade and removal passed'
} finally {
    if (Test-Path -LiteralPath "$root/unins000.exe") { Invoke-SetupProcess "$root/unins000.exe" '' }
    if ((Test-Path -LiteralPath $root) -and (Resolve-Path -LiteralPath $root).Path -eq $root -and
        (Split-Path $root -Leaf) -match '^LowKey install [0-9a-f-]{36}$' -and
        (Split-Path $root) -eq [IO.Path]::GetTempPath().TrimEnd('\')) {
        Remove-Item -LiteralPath $root -Recurse -Force
    }
}
