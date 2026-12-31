#Requires -Version 7.2
[CmdletBinding()]
param([string]$Tag,[ValidateSet('unsigned','development','trusted')][string]$Signing='unsigned')
$pfx = $env:LOWKEY_PFX_BASE64
$password = $env:LOWKEY_PFX_PASSWORD
$env:LOWKEY_PFX_BASE64 = $env:LOWKEY_PFX_PASSWORD = $null
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    $version = (cargo metadata --locked --format-version 1 --no-deps | ConvertFrom-Json).packages[0].version
    if (!$Tag) { $Tag = "v$version" }
    if ($Tag -cne "v$version" -or $Tag -cnotmatch '^v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.-]+)?$') {
        throw "Tag must match v$version"
    }
    & ./scripts/build.ps1 -Tag $Tag
    $work = Join-Path $PWD 'target/distribution'
    $cache = "$work/cache"
    & ./scripts/get-dependencies.ps1 -Cache $cache
    # Stage into empty directories. No globs from the working installation.
    $stage = "$work/stage-$([guid]::NewGuid())"
    $app = "$stage/standard"
    $gpu = "$stage/addon/gpu"
    $out = if ($Signing -eq 'development') { "$work/dev-$Tag" } else { "$work/$Tag" }
    New-Item -ItemType Directory -Force -Path $out,"$app/assets","$app/docs/images","$app/licenses/directml","$app/scripts","$gpu/licenses" | Out-Null
    Copy-Item target/release/lowkey.exe "$app/LowKey.exe"
    Copy-Item "$cache/htdemucs.onnx",LICENSE,README.md,THIRD-PARTY.md,LowKey.example.json,dependencies.json,CHANGELOG.md -Destination $app
    $readme = (Get-Content "$app/README.md" -Raw).Replace('(OFL.txt)','(licenses/OFL.txt)').Replace('(pdfjs/LICENSE)','(licenses/pdfjs.txt)').Replace('(gpu/vendor/',"(https://github.com/viperx77/LowKey/blob/$Tag/gpu/vendor/")
    Set-Content -Path "$app/README.md" -Value $readme -Encoding utf8
    Copy-Item 'assets/A Minor Scale.mp3' "$app/assets/"
    Copy-Item docs/practice-guide.md "$app/docs/"
    foreach ($pic in 'import','settings','library','practice','tab','technique') { Copy-Item "docs/images/$pic.png" "$app/docs/images/" }
    Copy-Item scripts/install-decoder.ps1,scripts/get-dependencies.ps1 "$app/scripts/"
    Copy-Item OFL.txt,"$cache/demucs-license.txt","$cache/ort-license.txt","$cache/ort-notices.txt" "$app/licenses/"
    Copy-Item pdfjs/LICENSE "$app/licenses/pdfjs.txt"
    & ./scripts/notices.ps1 Cargo.toml "$app/licenses/rust.txt" $cache
    & ./scripts/notices.ps1 gpu/Cargo.toml "$gpu/licenses/rust.txt" $cache
    tar.exe -xf "$cache/directml.zip" -C $stage bin/x64-win/DirectML.dll LICENSE.txt LICENSE-CODE.txt ThirdPartyNotices.txt
    if ($LASTEXITCODE) { throw 'DirectML extraction failed' }
    if ((Get-FileHash "$stage/bin/x64-win/DirectML.dll").Hash -ne (Get-FileHash target/release/DirectML.dll).Hash) {
        throw 'DirectML dependency differs from the build. Review the pinned NuGet package.'
    }
    Copy-Item "$stage/bin/x64-win/DirectML.dll" $app
    Copy-Item "$stage/LICENSE.txt","$stage/LICENSE-CODE.txt","$stage/ThirdPartyNotices.txt" "$app/licenses/directml/"
    $ort = 'onnxruntime-win-x64-gpu-1.18.0'
    tar.exe -xf "$cache/onnxruntime-win-x64-gpu-cuda12-1.18.0.zip" -C $stage "$ort/LICENSE" "$ort/ThirdPartyNotices.txt" "$ort/lib/onnxruntime.dll" "$ort/lib/onnxruntime_providers_cuda.dll" "$ort/lib/onnxruntime_providers_shared.dll"
    if ($LASTEXITCODE) { throw 'CUDA runtime extraction failed' }
    Copy-Item gpu/target/release/lowkey-cuda.exe,"$cache/core.onnx","$stage/$ort/lib/*.dll" $gpu
    Copy-Item "$stage/$ort/LICENSE","$stage/$ort/ThirdPartyNotices.txt","$cache/demucs-license.txt" "$gpu/licenses/"
    $env:LOWKEY_PFX_BASE64 = $pfx
    $env:LOWKEY_PFX_PASSWORD = $password
    try { & ./scripts/sign-package.ps1 -Stage $stage -Tag $Tag -Mode $Signing }
    finally { $env:LOWKEY_PFX_BASE64 = $env:LOWKEY_PFX_PASSWORD = $null }
    $setup = "LowKey-$Tag-setup-x64.exe"
    $results = @("$((Get-FileHash "$stage/$setup").Hash.ToLowerInvariant())  $setup")
    foreach ($part in 'win-x64','cuda-addon') {
        $src = if ($part -eq 'win-x64') { $app } else { "$stage/addon" }
        $name = "LowKey-$Tag-$part.zip"
        $zip = "$stage/$name"
        [IO.Compression.ZipFile]::CreateFromDirectory($src,$zip,[IO.Compression.CompressionLevel]::Fastest,$false)
        $results += "$((Get-FileHash $zip).Hash.ToLowerInvariant())  $name"
    }
    $results | Set-Content "$stage/SHA256SUMS.txt" -Encoding ascii
    & ./scripts/test-release.ps1 -Directory $stage -Tag $Tag
    foreach ($name in $setup,"LowKey-$Tag-win-x64.zip","LowKey-$Tag-cuda-addon.zip",'SHA256SUMS.txt') {
        Move-Item -LiteralPath "$stage/$name" -Destination "$out/$name" -Force
    }
    # Remove only the unique staging directory created for this invocation.
    $resolved = (Resolve-Path -LiteralPath $stage).Path
    if ((Split-Path $resolved) -eq [IO.Path]::GetFullPath($work) -and (Split-Path $resolved -Leaf) -match '^stage-[0-9a-f-]{36}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
    Write-Host "Verified release files in $out"
} finally { Pop-Location }
