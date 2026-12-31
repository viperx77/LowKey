#Requires -Version 7.2
[CmdletBinding()]
param([string]$Tag)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    foreach ($file in Get-ChildItem $PSScriptRoot -Filter *.ps1) {
        $errors = $null
        [void][System.Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$null,[ref]$errors)
        if ($errors.Count) { throw "Syntax error in $file - $($errors.Message)" }
    }
    $version = (cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json).packages[0].version
    if (!$version -or ($Tag -and $Tag -cne "v$version")) { throw "Expected tag v$version, received $Tag" }
    foreach ($manifest in 'Cargo.toml','gpu/Cargo.toml') {
        cargo build --release --locked --manifest-path $manifest
        if ($LASTEXITCODE) { throw "Build failed for $manifest" }
    }
    if ((& ./target/release/lowkey.exe --version) -cne "LowKey $version" -or
        (& ./gpu/target/release/lowkey-cuda.exe --version) -cne "LowKey CUDA $version" -or
        (Get-Item target/release/lowkey.exe).VersionInfo.ProductVersion -cne $version) {
        throw 'Executable versions must match Cargo.toml'
    }
    cargo test --release --locked
    if ($LASTEXITCODE) { throw 'Rust tests failed' }
    foreach ($test in Get-ChildItem tests -Filter *.cjs) {
        node $test.FullName
        if ($LASTEXITCODE) { throw "$test failed" }
    }
    Push-Location scripts
    try {
        npm.cmd ci --ignore-scripts --no-audit --no-fund
        if ($LASTEXITCODE) { throw 'Browser test dependency installation failed' }
    } finally { Pop-Location }
    node scripts/smoke.cjs target/release
    if ($LASTEXITCODE) { throw 'Browser smoke test failed' }
} finally { Pop-Location }
