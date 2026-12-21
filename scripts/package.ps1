#Requires -Version 5.1
<#
Builds the three programs and packs them for a release, into target\package:

    whatfilled-<tag>-windows-x64-setup.exe   the installer, for all users, in Program Files
    whatfilled-<tag>-windows-x64.zip         the same programs, for those who install nothing
    SHA256SUMS.txt

It needs tauri-cli, in the version below, for the installer.

    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package.ps1

Without -Tag, it is the version in Cargo.toml. A tag must be that version, such as v0.1.0, and can
have an addition for a trial, such as v0.1.0-rc.1. .github\workflows\release.yml uses this too.
#>
param([string]$Tag)

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
$tauriVersion = '2.13.1' # The same in .github\workflows\release.yml, and scripts\licences\installer.
Set-Location (Split-Path $PSScriptRoot)

function Invoke-Cargo([string[]]$Arguments) {
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) { throw "cargo $($Arguments -join ' ') failed" }
}

# The packages that end up in these programs: without those that are only for tests or for building.
function Get-Used([string[]]$Packages, $Metadata) {
    $names = $Packages | ForEach-Object { '-p', $_ }
    $tree = Invoke-Cargo (@('tree', '--locked', '--target', $target, '-e', 'normal,no-proc-macro', '--prefix', 'none', '--format', '{p}') + $names)
    $used = $tree | Where-Object { $_ } | ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    $Metadata.packages | Where-Object { $_.source -and $used -contains "$($_.name) v$($_.version)" }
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

# The licence of everything that ends up in the programs: our dependencies, and Rust's own library.
foreach ($package in Get-Used 'whatfilled-cli', 'whatfilled-helper' $metadata) {
    $folder = Split-Path $package.manifest_path
    $licence = @(Get-ChildItem $folder -File | Where-Object { $_.Name -match '^licen[sc]e-mit' })
    if ($licence.Count -ne 1) { throw "No MIT licence found for $($package.name)." }
    Copy-Item $licence[0].FullName "$files\licences\$($package.name).txt"
}
$rust = (& rustc --print sysroot) + '\share\doc\rust\COPYRIGHT-library.html'
Copy-Item $rust "$files\licences\rust-standard-library.html"

# The window is built in its own workspace, so nothing of it can get into the other two programs.
Push-Location ui
$metadata = (Invoke-Cargo 'metadata', '--format-version', '1', '--locked', '--filter-platform', $target) | ConvertFrom-Json
$window = $metadata.packages | Where-Object { $_.name -eq 'whatfilled-window' }
if ("v$($window.version)" -ne $version) { throw "The window has version $($window.version), and the command $version." }
[void](New-Item -ItemType Directory "$files\licences\window")
foreach ($package in Get-Used 'whatfilled-window' $metadata) {
    # The text that we found for a package that comes without one, or with somebody else's code.
    $texts = @(Get-Item "$PSScriptRoot\licences\$($package.name).txt" -ErrorAction SilentlyContinue)
    if (-not $texts) {
        $texts = @(Get-ChildItem (Split-Path $package.manifest_path) -File | Where-Object { $_.Name -match '^(un)?licen[sc]e|^copy|^notice' })
        # With a choice, MIT is enough.
        $mit = @($texts | Where-Object { $_.Name -match '^licen[sc]e-mit' })
        if ($mit -and $package.license -notmatch ' AND ') { $texts = $mit }
    }
    if (-not $texts) { throw "No licence found for $($package.name)." }
    $name = "$($package.name)-$($package.version)"
    # MPL-2.0 asks to say where the source is. The others don't mind.
    $all = @("$name, $($package.license)", "Source: https://crates.io/crates/$($package.name)/$($package.version)")
    $all += $texts | ForEach-Object { ''; [IO.File]::ReadAllText($_.FullName).Trim() }
    [IO.File]::WriteAllText("$files\licences\window\$name.txt", ($all -join "`n") + "`n")
}

# The window and the installer, from Tauri's bundler (app\tauri.conf.json, app\installer.nsh). The
# installer gets the other two programs and the same licences as the zip. They are named here, and not
# in tauri.conf.json, because tauri-build copies them on every build, and they only exist here.
$tauri = try { & cargo tauri --version 2>$null } catch { $null }
if ($tauri -ne "tauri-cli $tauriVersion") {
    throw "This needs tauri-cli $tauriVersion, not '$tauri': cargo install tauri-cli --version $tauriVersion --locked"
}
$sidecars = (New-Item -ItemType Directory "$out\sidecars").FullName
foreach ($name in 'whatfilled', 'whatfilled-helper') { Copy-Item "$files\$name.exe" "$sidecars\$name-$target.exe" }
$slash = { param($path) $path -replace '\\', '/' }
$bundle = @{ bundle = @{
    externalBin = @("$(& $slash $sidecars)/whatfilled", "$(& $slash $sidecars)/whatfilled-helper")
    resources = [ordered]@{
        "$(& $slash $files)/LICENSE.txt" = 'LICENSE.txt'
        "$(& $slash $files)/LIMITS.md" = 'LIMITS.md'
        "$(& $slash $files)/licences/" = 'licences/'
        # NSIS and Tauri's parts of it, which are in uninstall.exe. Only the installer has them.
        "$(& $slash $PSScriptRoot)/licences/installer/" = 'licences/installer/'
    }
} }
[IO.File]::WriteAllText("$out\bundle.json", ($bundle | ConvertTo-Json -Depth 5))
Invoke-Cargo 'tauri', 'build', '--ci', '--target', $target, '--bundles', 'nsis', '--config', "$out\bundle.json", '--', '--locked'
Copy-Item "target\$target\release\whatfilled-window.exe" $files
$made = @(Get-ChildItem "target\$target\release\bundle\nsis\*-setup.exe")
if ($made.Count -ne 1) { throw "Tauri made $($made.Count) installers." }
$setup = "whatfilled-$Tag-windows-x64-setup.exe"
Copy-Item $made[0].FullName "$out\$setup"
Remove-Item -Recurse $sidecars, "$out\bundle.json"
Pop-Location

$zip = "whatfilled-$Tag-windows-x64.zip"
Compress-Archive "$files\*" "$out\$zip"
$sums = foreach ($name in $setup, $zip) { "$((Get-FileHash "$out\$name" -Algorithm SHA256).Hash.ToLower())  $name" }
[IO.File]::WriteAllText("$out\SHA256SUMS.txt", ($sums -join "`n") + "`n")

"$(@(Get-ChildItem "$files\licences\window").Count) licences for the window, not listed here:"
Get-ChildItem $files -Recurse -File | Where-Object { $_.Directory.Name -ne 'window' } | ForEach-Object { '{0,10:n0}  {1}' -f $_.Length, $_.FullName.Substring($files.Length + 1) }
foreach ($name in $setup, $zip) { '{0,10:n0}  {1}' -f (Get-Item "$out\$name").Length, $name }
$sums
Remove-Item -Recurse $files
