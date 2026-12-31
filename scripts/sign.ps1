#Requires -Version 7.2
param([Parameter(Mandatory)][string]$File)
$ErrorActionPreference = 'Stop'
$tool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$tool) { throw 'Install Windows SDK signing tools.' }
if ($env:LOWKEY_SIGN_MODE -eq 'development') {
    # Disposable certificate, never trusted or added to a Windows certificate store.
    & $tool.FullName sign /fd SHA256 /f $env:LOWKEY_TEST_PFX $File
    if ($LASTEXITCODE) { throw "Test signing failed for $File" }
    $signature = Get-AuthenticodeSignature -LiteralPath $File
    if ($signature.SignerCertificate.Thumbprint -ne $env:LOWKEY_SIGN_THUMBPRINT -or
        $signature.Status -notin 'UnknownError','NotTrusted','Valid') { throw 'Invalid test signature' }
} elseif ($env:LOWKEY_SIGN_MODE -eq 'trusted') {
    $thumb = $env:LOWKEY_SIGN_THUMBPRINT
    if ($thumb -notmatch '^[0-9A-Fa-f]{40}$') { throw 'Set LOWKEY_SIGN_THUMBPRINT to a CurrentUser\My code signing certificate' }
    & $tool.FullName sign /sha1 $thumb /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $File
    if ($LASTEXITCODE) { throw "Signing failed for $File" }
    & $tool.FullName verify /pa /all /tw $File
    if ($LASTEXITCODE) { throw "Signature verification failed for $File" }
    $signature = Get-AuthenticodeSignature -LiteralPath $File
    if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate -or $signature.SignerCertificate.Thumbprint -ne $thumb) {
        throw "Expected trusted timestamped signature on $File"
    }
} else { throw 'Unknown signing mode' }
