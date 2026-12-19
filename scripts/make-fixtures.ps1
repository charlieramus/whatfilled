#Requires -Version 5.1
#Requires -RunAsAdministrator
<#
Makes the test volume in crates/ntfs/tests/fixtures:

    basic.ntfs.gz   a small NTFS volume, compressed
    basic.tsv       what Windows itself says is on it

Read this file before you run it. From an administrator PowerShell, in the repo folder:

    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\make-fixtures.ps1

What it touches:
  - It creates one 32 MB virtual disk file in a new folder under TEMP, and formats only that.
    Assert-OurDisk checks this before every step that writes to a disk, and stops the script
    if anything does not match.
  - It writes the two fixture files above. Nothing else in the repo changes.
  - It always detaches the virtual disk and deletes its file at the end, also after an error.

The files are made by New-FixtureFiles and the answers by Get-FixtureManifest, both in
fixture-files.ps1. The answers are taken after the disk is attached again as read-only, so
they describe exactly what is in the image.
#>

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'fixture-files.ps1')

$diskSize = 32MB
$name = 'basic'
$fixtures = Join-Path (Split-Path $PSScriptRoot) 'crates\ntfs\tests\fixtures'
$work = Join-Path ([IO.Path]::GetTempPath()) ('whatfilled-fixture-' + [guid]::NewGuid().ToString('N'))
$vhd = Join-Path $work 'fixture.vhd'

# Runs diskpart commands on our virtual disk file. `select vdisk` picks it by file name, never
# by disk number, so these commands cannot reach another disk.
function Invoke-VdiskCommand([string[]]$Commands) {
    $script = Join-Path $work 'diskpart.txt'
    [IO.File]::WriteAllLines($script, $Commands, [Text.Encoding]::Default)
    $output = & diskpart.exe /s $script
    if ($LASTEXITCODE -ne 0) { throw "diskpart failed on '$($Commands -join '; ')':`n$($output -join "`n")" }
}

# Returns the attached disk, but only if it is certain that it is the file we made.
function Assert-OurDisk([int[]]$DisksBefore) {
    $image = Get-DiskImage -ImagePath $vhd
    if (-not $image.Attached) { throw 'The virtual disk is not attached.' }
    $disk = @($image | Get-Disk)
    if ($disk.Count -ne 1) { throw "Expected one disk for $vhd, found $($disk.Count)." }
    $disk = $disk[0]
    $problems = @()
    if ($disk.Location -ne $vhd) { $problems += "its file is '$($disk.Location)'" }
    if ([string]$disk.BusType -ne 'File Backed Virtual') { $problems += "its type is '$($disk.BusType)'" }
    if ($disk.Size -ne $diskSize) { $problems += "its size is $($disk.Size)" }
    if ($disk.IsBoot -or $disk.IsSystem) { $problems += 'Windows runs from it' }
    if ($DisksBefore -contains $disk.Number) { $problems += 'it was there before we started' }
    if ($problems) { throw "Disk $($disk.Number) is not our virtual disk: $($problems -join ', ')." }
    $disk
}

# The \\?\Volume{...}\ name of the only partition. No drive letter is needed.
function Get-VolumeRoot($Disk) {
    foreach ($try in 1..50) {
        $root = @(Get-Partition -DiskNumber $Disk.Number | ForEach-Object { $_.AccessPaths } | Where-Object { $_ -like '\\?\Volume{*' })
        if ($root.Count -eq 1) { return $root[0] }
        Start-Sleep -Milliseconds 200
    }
    throw 'Windows did not show a volume on the virtual disk.'
}

# Text and account numbers that would identify this PC or its user.
function Get-PersonalPatterns {
    $user = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $sid = New-Object byte[] $user.BinaryLength
    $user.GetBinaryForm($sid, 0)
    # The part between the fixed start and the final account number identifies the PC.
    @{ What = 'account number'; Bytes = [byte[]]$sid[12..($sid.Length - 5)] }
    foreach ($text in $env:USERNAME, $env:COMPUTERNAME) {
        @{ What = "the name '$text'"; Bytes = [Text.Encoding]::Unicode.GetBytes($text) }
        @{ What = "the name '$text'"; Bytes = [Text.Encoding]::UTF8.GetBytes($text) }
    }
}

[void](New-Item -ItemType Directory -Path $work)
try {
    [FixtureTools]::UseNeutralOwner()
    [FixtureTools]::EnableBackupPrivilege()
    $before = @(Get-Disk | ForEach-Object { $_.Number })

    Write-Host "1/5 Creating $vhd"
    Invoke-VdiskCommand "create vdisk file=`"$vhd`" maximum=$($diskSize / 1MB) type=fixed"
    [FixtureTools]::ZeroNewVhd($vhd, $diskSize)
    Invoke-VdiskCommand "select vdisk file=`"$vhd`"", 'attach vdisk'

    Write-Host '2/5 Formatting it'
    $disk = Assert-OurDisk $before
    if ($disk.PartitionStyle -ne 'RAW' -or $disk.NumberOfPartitions -ne 0) { throw 'The new disk is not empty.' }
    Initialize-Disk -Number $disk.Number -PartitionStyle MBR
    $disk = Assert-OurDisk $before
    $partition = New-Partition -DiskNumber $disk.Number -UseMaximumSize
    $disk = Assert-OurDisk $before
    if ($partition.DiskNumber -ne $disk.Number) { throw 'The new partition is on another disk.' }
    [void](Format-Volume -Partition $partition -FileSystem NTFS -AllocationUnitSize 4096 -NewFileSystemLabel 'FIXTURE' -ShortFileNameSupport $true -Confirm:$false)

    Write-Host '3/5 Making the files'
    $root = Get-VolumeRoot (Assert-OurDisk $before)
    $facts = New-FixtureFiles $root
    Invoke-VdiskCommand "select vdisk file=`"$vhd`"", 'detach vdisk'

    Write-Host '4/5 Asking Windows what is there (attached as read-only)'
    Invoke-VdiskCommand "select vdisk file=`"$vhd`"", 'attach vdisk readonly'
    $disk = Assert-OurDisk $before
    $root = Get-VolumeRoot $disk
    $manifest = Get-FixtureManifest $root $facts

    # A second opinion from fsutil, which names the attribute list only if there is one.
    $many = @($facts.Cases.Keys | Where-Object { $facts.Cases[$_] -eq 'many-names' })[0]
    $layout = (& fsutil.exe file layout "$root$many") -join "`n"
    if ($layout -match 'ATTRIBUTE_LIST') { Write-Host '    fsutil: the many-names file has an attribute list' }
    else { Write-Warning 'fsutil did not confirm the attribute list of the many-names file.' }

    $partition = @(Get-Partition -DiskNumber $disk.Number)[0]
    $offset = [long]$partition.Offset
    $length = [int]$partition.Size
    Invoke-VdiskCommand "select vdisk file=`"$vhd`"", 'detach vdisk'

    Write-Host '5/5 Saving the volume'
    $image = [FixtureTools]::ReadRange($vhd, $offset, $length)
    if ([Text.Encoding]::ASCII.GetString($image, 3, 8) -ne 'NTFS    ') { throw 'The saved volume has no NTFS boot sector.' }
    foreach ($pattern in Get-PersonalPatterns) {
        if ([FixtureTools]::Contains($image, $pattern.Bytes)) { throw "The image contains $($pattern.What). Nothing was saved." }
    }
    [FixtureTools]::SaveCompressed((Join-Path $work 'image.gz'), $image)
    [void](New-Item -ItemType Directory -Force -Path $fixtures)
    Copy-Item (Join-Path $work 'image.gz') (Join-Path $fixtures "$name.ntfs.gz") -Force
    [IO.File]::WriteAllText((Join-Path $fixtures "$name.tsv"), $manifest)
    Get-ChildItem $fixtures -Filter "$name.*" | ForEach-Object { Write-Host ('    {0}  {1:n0} bytes' -f $_.Name, $_.Length) }
}
finally {
    $attached = $false
    if (Test-Path -LiteralPath $vhd) {
        $attached = (Get-DiskImage -ImagePath $vhd).Attached
        if ($attached) {
            try { Invoke-VdiskCommand "select vdisk file=`"$vhd`"", 'detach vdisk' } catch { Write-Warning $_ }
            $attached = (Get-DiskImage -ImagePath $vhd).Attached
        }
    }
    if ($attached) {
        Write-Warning "The virtual disk is STILL ATTACHED. Detach it in Disk Management, then delete $work"
    }
    else {
        # Only the files this script made, by name; then the folder, which must be empty.
        foreach ($file in 'fixture.vhd', 'diskpart.txt', 'image.gz') {
            $path = Join-Path $work $file
            if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
        }
        [IO.Directory]::Delete($work)
        Write-Host 'The virtual disk is detached and its file is deleted.'
    }
}
