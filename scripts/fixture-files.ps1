# The made-up files, and the manifest that says what Windows reports about them.
#
# Dot-sourced by make-fixtures.ps1. Nothing here formats, attaches or needs admin, so both
# functions can also be tried on an ordinary empty folder on an NTFS drive.

Add-Type -Path (Join-Path $PSScriptRoot 'fixture-tools.cs')

# Repeating text: easy to compress, and easy to recognise in a hex editor.
function Get-Text([int]$Length) {
    $line = "WhatFilled made-up test data.`r`n"
    $text = $line * [Math]::Ceiling($Length / $line.Length)
    , [Text.Encoding]::ASCII.GetBytes($text.Substring(0, $Length))
}

# Bytes that do not compress, and are the same on every run.
function Get-Noise([int]$Length) {
    $data = New-Object byte[] $Length
    (New-Object Random 2019).NextBytes($data)
    , $data
}

# Fills $Root (which must end with a backslash) and returns the facts that only exist while
# the files are being made: which case each path covers, the creation date each file had
# before anything touched it, and which paths are gone again.
function New-FixtureFiles([string]$Root) {
    $cases = New-Object 'Collections.Generic.Dictionary[string,string]'
    $born = New-Object 'Collections.Generic.Dictionary[string,long]'
    $gone = New-Object 'Collections.Generic.Dictionary[string,string]'

    function Add-Born([string]$Path) { $born[$Path] = [FixtureTools]::GetCreated($Root + $Path) }
    function Add-Dir([string]$Path) { [FixtureTools]::NewDir($Root + $Path); Add-Born $Path }
    function Add-File([string]$Path, [byte[]]$Data) { [FixtureTools]::NewFile($Root + $Path, $Data); Add-Born $Path }

    # Sizes and storage
    Add-Dir 'sizes'
    Add-File 'sizes\empty.txt' (New-Object byte[] 0)
    $cases['sizes\empty.txt'] = 'empty'
    Add-File 'sizes\tiny.txt' (Get-Text 100)
    $cases['sizes\tiny.txt'] = 'tiny'
    Add-File 'sizes\normal.bin' (Get-Text 100000)
    $cases['sizes\normal.bin'] = 'normal'

    # Six blocks written out of order, so that they end up in six places.
    [FixtureTools]::NewFragmented($Root + 'sizes\fragmented.bin', (Get-Text (6 * 64KB)), [int[]](4, 1, 5, 2, 0, 3))
    Add-Born 'sizes\fragmented.bin'
    $cases['sizes\fragmented.bin'] = 'fragmented'

    # 8 MB long, with 64 KB of data written at 4 MB and nothing anywhere else.
    [FixtureTools]::NewSparse($Root + 'sizes\sparse.bin', 8MB, 4MB, (Get-Text 64KB))
    Add-Born 'sizes\sparse.bin'
    $cases['sizes\sparse.bin'] = 'sparse'

    # Half of it compresses and half does not, so both kinds of block appear.
    [FixtureTools]::NewCompressed($Root + 'sizes\compressed.bin', [byte[]]((Get-Text 128KB) + (Get-Noise 128KB)))
    Add-Born 'sizes\compressed.bin'
    $cases['sizes\compressed.bin'] = 'compressed'

    # Streams and names
    Add-Dir 'names'
    Add-File 'names\with-stream.txt' (Get-Text 200)
    [FixtureTools]::NewFile($Root + 'names\with-stream.txt:extra', (Get-Text 20000))
    $cases['names\with-stream.txt'] = 'stream'
    $cases['names\with-stream.txt:extra'] = 'stream'

    Add-File 'names\first-name.txt' (Get-Text 5000)
    [FixtureTools]::Link($Root + 'names\second-name.txt', $Root + 'names\first-name.txt')
    Add-Born 'names\second-name.txt'
    $cases['names\first-name.txt'] = 'two-names'
    $cases['names\second-name.txt'] = 'two-names'

    # A record is 1024 bytes. Each of these names takes more than 200, so 30 cannot fit.
    Add-Dir 'names\many'
    $padding = 'x' * 70
    $first = "names\many\link-01-$padding.txt"
    Add-File $first (Get-Text 3000)
    $cases[$first] = 'many-names'
    foreach ($i in 2..30) {
        $link = 'names\many\link-{0:00}-{1}.txt' -f $i, $padding
        [FixtureTools]::Link($Root + $link, $Root + $first)
        Add-Born $link
        $cases[$link] = 'many-names'
    }

    Add-File 'names\A long name that needs a short one.txt' (Get-Text 300)
    $cases['names\A long name that needs a short one.txt'] = 'short-name'

    # Escapes, because Windows PowerShell misreads non-ASCII script files.
    $japanese = [regex]::Unescape('names\\\u65E5\u672C\u8A9E.txt')
    $arabic = [regex]::Unescape('names\\\u0645\u0644\u0641.txt')
    $accents = [regex]::Unescape('names\\\u017Dlu\u0165ou\u010Dk\u00FD.txt')
    $emoji = [regex]::Unescape('names\\\uD83D\uDCC1 \uD83C\uDF89.txt')
    foreach ($name in $japanese, $arabic, $accents) { Add-File $name (Get-Text 50); $cases[$name] = 'other-scripts' }
    Add-File $emoji (Get-Text 50)
    $cases[$emoji] = 'emoji'

    # Folders: 30 levels, which is also longer than the old 260-character path limit.
    $deep = 'deep'
    Add-Dir $deep
    foreach ($i in 1..30) { $deep += '\level-{0:00}' -f $i; Add-Dir $deep }
    Add-File "$deep\bottom.txt" (Get-Text 400)
    $cases["$deep\bottom.txt"] = 'deep'

    # History
    Add-Dir 'history'
    Add-File 'history\before-rename.txt' (Get-Text 6000)
    [FixtureTools]::Rename($Root + 'history\before-rename.txt', $Root + 'history\after-rename.txt')
    $born['history\after-rename.txt'] = $born['history\before-rename.txt']
    $cases['history\after-rename.txt'] = 'renamed'
    $gone['history\before-rename.txt'] = 'renamed'

    Add-File 'history\set-back-to-2019.txt' (Get-Text 7000)
    $in2019 = (New-Object DateTime 2019, 3, 14, 15, 9, 26, ([DateTimeKind]::Utc)).ToFileTimeUtc()
    [FixtureTools]::SetCreated($Root + 'history\set-back-to-2019.txt', $in2019)
    $cases['history\set-back-to-2019.txt'] = 'set-back'

    # Last, so that no later file reuses its record.
    Add-File 'history\deleted.bin' (Get-Text 9000)
    [FixtureTools]::Delete($Root + 'history\deleted.bin')
    $gone['history\deleted.bin'] = 'deleted'

    [pscustomobject]@{ Cases = $cases; Born = $born; Gone = $gone }
}

# Asks Windows about everything under $Root and returns the manifest as text.
function Get-FixtureManifest([string]$Root, $Facts) {
    $lines = New-Object 'Collections.Generic.List[string]'
    $lines.Add(('case', 'kind', 'path', 'size', 'on_disk', 'created', 'first_created', 'modified', 'names', 'record', 'runs', 'attributes', 'short_name') -join "`t")
    $seen = New-Object 'Collections.Generic.HashSet[string]'
    foreach ($e in [FixtureTools]::Walk($Root)) {
        [void]$seen.Add($e.Path)
        $case = '-'; if ($Facts.Cases.ContainsKey($e.Path)) { $case = $Facts.Cases[$e.Path] }
        $first = '-'; if ($Facts.Born.ContainsKey($e.Path)) { $first = $Facts.Born[$e.Path] }
        $size = $e.Size; $onDisk = $e.OnDisk; $runs = $e.Runs
        if ($e.Kind -eq 'dir') { $size = '-'; $onDisk = '-'; $runs = '-' }
        $short = '-'; if ($e.ShortName) { $short = $e.ShortName }
        $lines.Add(($case, $e.Kind, $e.Path, $size, $onDisk, $e.Created, $first, $e.Modified, $e.Names, $e.Record, $runs, ('0x{0:x}' -f $e.Attributes), $short) -join "`t")
    }
    foreach ($path in $Facts.Cases.Keys) { if (-not $seen.Contains($path)) { throw "Windows does not list $path" } }
    foreach ($path in $Facts.Gone.Keys) {
        if ($seen.Contains($path)) { throw "$path should be gone" }
        $lines.Add((@($Facts.Gone[$path], 'gone', $path) + @('-') * 10) -join "`t")
    }
    ($lines -join "`n") + "`n"
}
