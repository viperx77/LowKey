#Requires -Version 7.2
param([string]$Stage,[string]$Destination,[string]$Tag)
$ErrorActionPreference = 'Stop'
$compiler = "$PSScriptRoot\..\target\inno6\ISCC.exe"
if (!(Test-Path $compiler)) {
    $compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    if (!(Test-Path $compiler)) { throw 'Install Inno Setup 6 to build the Windows installer.' }
}
$flags = @('/Qp',"/DStage=$Stage","/DDest=$Destination","/DVersion=$($Tag.Substring(1))","/DTag=$Tag")
if ($env:LOWKEY_SIGN_MODE -ne 'unsigned') {
    $flags += '/DSigning'
    $flags += '/Slowkey=$q' + "$PSHOME\pwsh.exe" + '$q -NoProfile -File $q' + "$PSScriptRoot\sign.ps1" + '$q -File $f'
}
& $compiler @flags "$PSScriptRoot\LowKey.iss"
if ($LASTEXITCODE) { throw 'Installer compilation failed' }
