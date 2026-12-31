#Requires -Version 7.2
param([string]$Stage,[string]$Tag,[ValidateSet('unsigned','development','trusted')][string]$Mode)
$ErrorActionPreference = 'Stop'
$env:LOWKEY_SIGN_MODE = $Mode
$key = $null
$imported = $null
try {
    if ($Mode -eq 'development') {
        $key = [Security.Cryptography.RSA]::Create(2048)
        $request = [Security.Cryptography.X509Certificates.CertificateRequest]::new(
            'CN=LowKey DEVELOPMENT ONLY', $key, 'SHA256', [Security.Cryptography.RSASignaturePadding]::Pkcs1)
        $oids = [Security.Cryptography.OidCollection]::new()
        [void]$oids.Add([Security.Cryptography.Oid]::new('1.3.6.1.5.5.7.3.3'))
        $request.CertificateExtensions.Add([Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension]::new($oids,$true))
        $cert = $request.CreateSelfSigned([datetimeoffset]::Now.AddMinutes(-5),[datetimeoffset]::Now.AddDays(1))
        $env:LOWKEY_TEST_PFX = Join-Path ([IO.Path]::GetTempPath()) ("lowkey-test-" + [guid]::NewGuid() + ".pfx")
        [IO.File]::WriteAllBytes($env:LOWKEY_TEST_PFX,$cert.Export('Pfx'))
        $env:LOWKEY_SIGN_THUMBPRINT = $cert.Thumbprint
        Write-Warning 'Development signatures are untrusted. Never publish this output.'
    }
    if ($Mode -eq 'trusted' -and $env:LOWKEY_PFX_BASE64) {
        if (!$env:GITHUB_ACTIONS -or !$env:LOWKEY_PFX_PASSWORD) { throw 'PFX import requires a disposable GitHub runner and password' }
        $bytes = [Convert]::FromBase64String($env:LOWKEY_PFX_BASE64)
        $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new($bytes,$env:LOWKEY_PFX_PASSWORD,'UserKeySet, PersistKeySet')
        $env:LOWKEY_PFX_BASE64 = $env:LOWKEY_PFX_PASSWORD = $null
        if (!$cert.HasPrivateKey -or $cert.Thumbprint -ne $env:LOWKEY_SIGN_THUMBPRINT) { throw 'Signing identity mismatch' }
        $store = [Security.Cryptography.X509Certificates.X509Store]::new('My','CurrentUser')
        $store.Open('ReadWrite')
        try {
            if (Test-Path "Cert:\CurrentUser\My\$($cert.Thumbprint)") { throw 'Certificate already exists' }
            $store.Add($cert)
            $imported = $cert.Thumbprint
        } finally { $store.Close() }
    }
    if ($Mode -ne 'unsigned') {
        & "$PSScriptRoot/sign.ps1" -File "$Stage/standard/LowKey.exe"
        & "$PSScriptRoot/sign.ps1" -File "$Stage/addon/gpu/lowkey-cuda.exe"
    }
    & "$PSScriptRoot/installer.ps1" -Stage "$Stage/standard" -Destination $Stage -Tag $Tag
} finally {
    if ($key) {
        $key.Dispose()
        if ($env:LOWKEY_TEST_PFX) { Remove-Item -LiteralPath $env:LOWKEY_TEST_PFX -Force }
        $env:LOWKEY_TEST_PFX = $env:LOWKEY_SIGN_THUMBPRINT = $null
    }
    if ($imported) { Remove-Item -LiteralPath "Cert:\CurrentUser\My\$imported" -DeleteKey }
    $env:LOWKEY_SIGN_MODE = $null
}
