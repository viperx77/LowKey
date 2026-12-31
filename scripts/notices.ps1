param([string]$Manifest,[string]$Destination,[string]$Cache)
$ErrorActionPreference = 'Stop'
$metadata = cargo metadata --offline --locked --manifest-path $Manifest --format-version 1 --filter-platform x86_64-pc-windows-msvc
if ($LASTEXITCODE) { throw "Missing Cargo metadata for $Manifest" }
$packages = ($metadata | ConvertFrom-Json).packages
$text = [Text.StringBuilder]::new()
[void]$text.AppendLine("Unmodified registry sources including MPL-2.0 libraries are available at the exact crates.io URLs below.")
foreach ($package in ($packages | Sort-Object name,version)) {
    if (!$package.source -and $package.name -ne 'charon-audio') { continue }
    $name = $package.name
    $version = $package.version
    [void]$text.AppendLine("`n----- $name $version ($($package.license)) -----")
    if ($package.source) {
        [void]$text.AppendLine("https://crates.io/api/v1/crates/$name/$version/download")
    } else {
        [void]$text.AppendLine("Modified for LowKey CUDA. See gpu/vendor/charon-audio in the corresponding release source.")
    }
    $files = Get-ChildItem -LiteralPath (Split-Path $package.manifest_path) -File |
        Where-Object Name -Match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE|COPYRIGHT)'
    if (!$files) {
        switch ($name) {
            'number_prefix' { $files = Get-Item "$Cache/number-prefix-license.txt" }
            'crc-catalog' { $files = Get-Item "$PSScriptRoot/../gpu/vendor/charon-audio/LICENSE-APACHE" }
            default { throw "Review missing license for $name $version" }
        }
    }
    foreach ($file in $files) { [void]$text.AppendLine([IO.File]::ReadAllText($file.FullName)) }
}
[IO.File]::WriteAllText($Destination,$text.ToString())
