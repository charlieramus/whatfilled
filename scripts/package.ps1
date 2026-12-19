#Requires -Version 5.1
<#
Builds both programs and packs them for a release, into target\package:

    whatfilled-<tag>-windows-x64.zip
    SHA256SUMS.txt

    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package.ps1

Without -Tag, it is the version in Cargo.toml. A tag must be that version, such as v0.1.0, and can
have an addition for a trial, such as v0.1.0-rc.1. .github\workflows\release.yml uses this too.
#>
param([string]$Tag)

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
Set-Location (Split-Path $PSScriptRoot)

function Invoke-Cargo([string[]]$Arguments) {
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) { throw "cargo $($Arguments -join ' ') failed" }
}

$metadata = (Invoke-Cargo 'metadata', '--format-version', '1', '--locked', '--filter-platform', $target) | ConvertFrom-Json
$command = $metadata.packages | Where-Object { $_.name -eq 'whatfilled-cli' }
$version = "v$($command.version)"
if (-not $Tag) { $Tag = $version }
if ($Tag -ne $version -and $Tag -notmatch ('^' + [regex]::Escape($version) + '-[0-9A-Za-z.]+$')) {
    throw "The tag is $Tag, but the version in Cargo.toml is $version."
}

$out = Join-Path $PWD 'target\package'
if (Test-Path $out) { Remove-Item -Recurse $out }
$files = (New-Item -ItemType Directory "$out\files").FullName
[void](New-Item -ItemType Directory "$files\licences")

Invoke-Cargo 'build', '--release', '--locked', '--target', $target, '-p', 'whatfilled-cli', '-p', 'whatfilled-helper', '--bins'
Copy-Item "target\$target\release\whatfilled.exe", "target\$target\release\whatfilled-helper.exe", 'LICENSE', 'LIMITS.md' $files
Rename-Item "$files\LICENSE" 'LICENSE.txt' # So that a double click opens it.

# The licence of everything that ends up in the programs: our dependencies, without those that are
# only for tests, and Rust's own library.
$used = Invoke-Cargo 'tree', '--locked', '--target', $target, '-p', 'whatfilled-cli', '-p', 'whatfilled-helper', '-e', 'normal', '--prefix', 'none', '--format', '{p}'
$used = $used | Where-Object { $_ } | ForEach-Object { ($_ -split ' ')[0] } | Sort-Object -Unique
foreach ($package in $metadata.packages | Where-Object { $_.source -and $used -contains $_.name }) {
    $folder = Split-Path $package.manifest_path
    $licence = @(Get-ChildItem $folder -File | Where-Object { $_.Name -match '^licen[sc]e-mit' })
    if ($licence.Count -ne 1) { throw "No MIT licence found for $($package.name)." }
    Copy-Item $licence[0].FullName "$files\licences\$($package.name).txt"
}
$rust = (& rustc --print sysroot) + '\share\doc\rust\COPYRIGHT-library.html'
Copy-Item $rust "$files\licences\rust-standard-library.html"

$zip = "whatfilled-$Tag-windows-x64.zip"
Compress-Archive "$files\*" "$out\$zip"
$hash = (Get-FileHash "$out\$zip" -Algorithm SHA256).Hash.ToLower()
[IO.File]::WriteAllText("$out\SHA256SUMS.txt", "$hash  $zip`n")

Get-ChildItem $files -Recurse -File | ForEach-Object { '{0,10:n0}  {1}' -f $_.Length, $_.FullName.Substring($files.Length + 1) }
'{0,10:n0}  {1}' -f (Get-Item "$out\$zip").Length, $zip
"$hash  $zip"
Remove-Item -Recurse $files
