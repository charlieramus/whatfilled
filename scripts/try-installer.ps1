#Requires -Version 5.1
<#
Installs WhatFilled silently, checks what the installer wrote, starts the window from there,
uninstalls it silently, and checks that nothing of it is left. Needs admin, as the installer does.
Used by .github\workflows\release.yml.

    scripts\try-installer.ps1 -Setup whatfilled-v0.6.0-windows-x64-setup.exe
    scripts\try-installer.ps1 -Setup ... -Read C     the window also reads a drive

It writes numbers and the names of its own files only, and no names from a drive.
#>
param([Parameter(Mandatory)][string]$Setup, [string]$Read)

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'

$folder = Join-Path $env:ProgramFiles 'WhatFilled'
$shortcut = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\WhatFilled.lnk'
$desktop = Join-Path $env:PUBLIC 'Desktop\WhatFilled.lnk'
$entry = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\WhatFilled'
$maker = 'HKLM:\Software\Charlie Ramus'
$left = { @($folder, $shortcut, $desktop, $entry, $maker) | Where-Object { Test-Path $_ } }
if (& $left) { throw "Already there: $(& $left)" }

function Measure-Step([string]$What, [scriptblock]$Step) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    & $Step
    Write-Host "$What in $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
}

Measure-Step 'installed' {
    $installer = Start-Process (Resolve-Path $Setup) -ArgumentList '/S' -Wait -PassThru
    if ($installer.ExitCode -ne 0) { throw "The installer ended with $($installer.ExitCode)." }
}
foreach ($name in 'whatfilled-window.exe', 'whatfilled.exe', 'whatfilled-helper.exe', 'uninstall.exe', 'LICENSE.txt', 'LIMITS.md', 'licences') {
    if (-not (Test-Path (Join-Path $folder $name))) { throw "Not installed: $name" }
}
$written = @(Get-ChildItem $folder -Recurse -File)
"$($written.Count) files, $('{0:n0}' -f ($written | Measure-Object Length -Sum).Sum) bytes, in $folder"
$written | Where-Object { $_.Directory.FullName -eq $folder } | ForEach-Object { '{0,12:n0}  {1}' -f $_.Length, $_.Name }

if (-not (Test-Path $shortcut)) { throw 'No entry in the Start menu.' }
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
if ($link -ne (Join-Path $folder 'whatfilled-window.exe')) { throw "The Start menu entry leads to $link." }
if (Test-Path $desktop) { throw 'There is a shortcut on the desktop.' }
$version = (Get-ItemProperty $entry).DisplayVersion
"in the Start menu, and in the list of programs as version $version"

$window = Join-Path $PSScriptRoot 'try-window.ps1'
if ($Read) { & $window -Folder $folder -Read $Read } else { & $window -Folder $folder }

# The uninstaller copies itself away and returns at once, so this waits until it is done.
Measure-Step 'uninstalled' {
    $uninstaller = Start-Process (Join-Path $folder 'uninstall.exe') -ArgumentList '/S' -Wait -PassThru
    if ($uninstaller.ExitCode -ne 0) { throw "The uninstaller ended with $($uninstaller.ExitCode)." }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ((& $left) -and $clock.Elapsed.TotalSeconds -lt 60) { Start-Sleep -Milliseconds 200 }
}
if (& $left) { throw "Left after uninstalling: $(& $left)" }
'nothing left in Program Files, the Start menu, the desktop or the registry'
