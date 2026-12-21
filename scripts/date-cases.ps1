#Requires -Version 5.1
<#
Makes one file for each way that a file can arrive on a drive, to see what its two created dates
say afterwards. See the Stage 4 Report in updatelogs/UPDATELOGV2.md.

    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\date-cases.ps1 C:\dates D:\dates

Both folders must not exist yet. The second one must be on another drive. The script only writes to
these two folders, and does not need admin. Then, in an admin terminal, look at the dates with

    target\release\examples\probe.exe C: dates dates

Every original is made first, at the "start". Those named `old-...` then get dates in 2020, as if
they came from an archive. Some seconds later, each is copied, moved and so on, at the "action".
#>
param([Parameter(Mandatory)][string]$Here, [Parameter(Mandatory)][string]$Other)

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
$old = New-Object DateTime 2020, 1, 1, 12, 0, 0, ([DateTimeKind]::Utc)
foreach ($folder in $Here, $Other) {
    if (Test-Path -LiteralPath $folder) { throw "$folder exists already." }
    [void](New-Item -ItemType Directory $folder)
}
$from = (New-Item -ItemType Directory "$Here\from").FullName
$to = (New-Item -ItemType Directory "$Here\to").FullName
$tar = "$env:SystemRoot\System32\tar.exe" # Not one that came with another program.
$archive = (New-Item -ItemType Directory "$Other\archive").FullName

function New-Original([string]$Path, [switch]$Old) {
    [IO.File]::WriteAllText($Path, 'made-up test data ' * 500)
    if ($Old) {
        [IO.File]::SetCreationTimeUtc($Path, $script:old)
        [IO.File]::SetLastWriteTimeUtc($Path, $script:old)
    }
}
function Wait-For([string]$Path) {
    foreach ($try in 1..100) {
        if (Test-Path -LiteralPath $Path) { Start-Sleep -Milliseconds 300; return }
        Start-Sleep -Milliseconds 100
    }
    throw "$Path did not appear."
}

Write-Host ('start   {0:yyyy-MM-dd HH:mm:ss}' -f [DateTime]::UtcNow)
foreach ($name in 'copy-explorer', 'copy-cmd', 'copy-robocopy') { New-Original "$from\$name" -Old }
foreach ($name in 'move', 'rename', 'link', 'replace', 'rename-over', 'recreate') {
    New-Original "$to\new-$name"
    New-Original "$to\old-$name" -Old
}
New-Original "$to\new-grown"
[void](New-Item -ItemType Directory "$to\unpacked", "$to\moved", "$to\explorer", "$to\tar-zip", "$to\tar-tar", "$to\expand")
New-Original "$to\unpacked\in-a-renamed-folder" -Old
foreach ($name in 'from-other-explorer', 'from-other-cmd') { New-Original "$Other\$name" -Old }
New-Original "$archive\in-archive" -Old
& $tar -a -cf "$Other\a.zip" -C $archive in-archive
& $tar -cf "$Other\a.tar" -C $archive in-archive
Start-Sleep -Seconds 10 # So that the two times are easy to tell apart.

Write-Host ('action  {0:yyyy-MM-dd HH:mm:ss}' -f [DateTime]::UtcNow)
$shell = New-Object -ComObject Shell.Application
$quiet = 4 + 16 + 1024 # No progress window, yes to all, no error window.
$shell.NameSpace($to).CopyHere("$from\copy-explorer", $quiet); Wait-For "$to\copy-explorer"
cmd.exe /c copy "$from\copy-cmd" "$to\copy-cmd" | Out-Null
robocopy.exe $from $to copy-robocopy /COPY:DAT | Out-Null

& "$env:SystemRoot\System32\curl.exe" -s -R -o "$to\download-curl" ("file:///" + "$from\copy-cmd".Replace('\', '/'))
& "$env:SystemRoot\System32\curl.exe" -s -o "$to\download.part" ("file:///" + "$from\copy-cmd".Replace('\', '/'))
[IO.File]::Move("$to\download.part", "$to\download-renamed-when-done")

$shell.NameSpace("$to\explorer").CopyHere($shell.NameSpace("$Other\a.zip").Items(), $quiet); Wait-For "$to\explorer\in-archive"
& $tar -xf "$Other\a.zip" -C "$to\tar-zip"
& $tar -xf "$Other\a.tar" -C "$to\tar-tar"
Expand-Archive "$Other\a.zip" "$to\expand"
[IO.Directory]::Move("$to\unpacked", "$to\unpacked-and-renamed")

$shell.NameSpace($to).MoveHere("$Other\from-other-explorer", $quiet); Wait-For "$to\from-other-explorer"
cmd.exe /c move "$Other\from-other-cmd" "$to\from-other-cmd" | Out-Null

foreach ($age in 'new', 'old') {
    [IO.File]::Move("$to\$age-move", "$to\moved\$age-move")
    [IO.File]::Move("$to\$age-rename", "$to\$age-renamed")
    cmd.exe /c mklink /H "$to\$age-link-second-name" "$to\$age-link" | Out-Null
    # Three ways in which programs save a file.
    New-Original "$to\$age-replace.tmp"
    [IO.File]::Replace("$to\$age-replace.tmp", "$to\$age-replace", [NullString]::Value)
    New-Original "$to\$age-rename-over.tmp"
    cmd.exe /c move /Y "$to\$age-rename-over.tmp" "$to\$age-rename-over" | Out-Null
    [IO.File]::Delete("$to\$age-recreate")
    New-Original "$to\$age-recreate"
}
[IO.File]::AppendAllText("$to\new-grown", 'more')
Write-Host ('end     {0:yyyy-MM-dd HH:mm:ss}' -f [DateTime]::UtcNow)
