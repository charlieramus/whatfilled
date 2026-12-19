# NTFS notes

What the parser needs to know about the format, with real bytes from our own test volume.
All numbers on disk are little-endian: `00 04 00 00` is 0x400, or 1024.

## 1. Boot sector

The first 512 bytes of the volume. It answers two questions: how big are the units, and where
is the Master File Table (MFT)?

```
0000  EB 52 90 4E 54 46 53 20 20 20 20 00 02 08 00 00
               └──── "NTFS    " ─────┘ └─┬─┘ └┬┘
                                 sector size  sectors per cluster
0020  00 00 00 00 80 00 80 00 7F F7 00 00 00 00 00 00
                              └── total sectors ────┘
0030  50 0A 00 00 00 00 00 00 02 00 00 00 00 00 00 00
      └──── MFT cluster ────┘ └─ MFT copy's cluster ┘
0040  F6 00 00 00 01 ...
      └┬┘ record size
```

| Offset | Bytes | Value | In the fixture |
|---|---|---|---|
| 3 | 8 | `NTFS` and four spaces | |
| 11 | 2 | Bytes per sector | 512 |
| 13 | 1 | Sectors per cluster | 8, so a cluster is 4096 bytes |
| 40 | 8 | Total sectors, without the last one | 63,359 |
| 48 | 8 | Cluster where the MFT starts | 2640, so byte 10,813,440 |
| 64 | 1 | Record size | `F6` = −10, so 1024 bytes |
| 510 | 2 | End mark `55 AA` | |

**Two numbers are stored in an odd way.**
- **Record size** is a *signed* byte. A positive number counts clusters. A negative number −n
  means 2ⁿ bytes. The second form exists because a record is usually smaller than a cluster.
- **Sectors per cluster** is a plain count up to 128. Above that it is also a negative power:
  `F8` is −8, so 2⁸ = 256 sectors.

The bytes come from an untrusted disk. 2¹²⁸ does not fit in any integer, so check the value
before shifting or multiplying.

## 2. File record

The MFT is a list of records, normally 1024 bytes each. Record *n* starts *n* × the record size
after the start of the MFT, as long as the MFT is in one piece (Stage 5 handles the rest).
Every file and folder has at least one record. It has a header, then attributes (Stage 4).

This is `sizes\tiny.txt`, record 38:

```
0000  46 49 4C 45 30 00 03 00 EA 63 10 00 00 00 00 00
      └─"FILE"──┘ └─┬─┘ └─┬─┘ └── log position ─────┘
      fixup array at 48   3 entries
0010  01 00 01 00 38 00 01 00 90 01 00 00 00 04 00 00
      └─┬─┘ └─┬─┘ └─┬─┘ └─┬─┘ └─ used ──┘ └─ size ──┘
   sequence names  first  flags    400        1024
                attribute at 56
0020  00 00 00 00 00 00 00 00 03 00 00 00 26 00 00 00
      └──── base record ────┘ next id     └ number 38
0030  03 00 00 00 00 00 00 00 10 00 00 00 ...
      └─┬─┘ └─┬─┘ └─┬─┘       └ the first attribute
   fixup no.  saved end of blocks 0 and 1
```

| Offset | Bytes | Value |
|---|---|---|
| 0 | 4 | `FILE`. `BAAD` means Windows found it damaged. Zeros mean it was never used |
| 4 | 2 | Where the fixup array starts |
| 6 | 2 | Entries in the fixup array |
| 16 | 2 | Sequence: goes up each time the record is reused |
| 18 | 2 | Number of names, including short names |
| 20 | 2 | Where the first attribute starts |
| 22 | 2 | Flags: 1 = in use, 2 = folder |
| 24 | 4 | Bytes used |
| 28 | 4 | Bytes in the whole record |
| 32 | 8 | Base record, or 0 if this is the base |

**Deleting a file only clears the "in use" flag.** The rest of the record stays until something
else needs it, so a deleted file looks almost like a live one.

**A file reference** (the base record, and later the parent folder) packs two numbers into
8 bytes: the low 48 bits are the record number and the high 16 bits are the sequence. If the
sequence does not match the record it points to, the reference is out of date.

## 3. Fixups

A record covers several sectors, and the power can fail between writing one and the next. NTFS
needs to notice a half-written record, so it marks the end of every 512-byte block.

Before writing:
1. Pick a new *update sequence number*, and store it first in the fixup array.
2. For each 512-byte block, save its last two bytes in the array.
3. Put the number in their place.

```
 block 0 (512 bytes)                    block 1 (512 bytes)
┌───────────────────────────┬────┐     ┌───────────────────────────┬────┐
│ header, array, attributes │ 03 │     │ attributes                │ 03 │
└───────────────────────────┴────┘     └───────────────────────────┴────┘
                         bytes 510-511                        1022-1023

 array at byte 48:   03 00  │  00 00              │  00 00
                     number │  saved from block 0 │  saved from block 1
```

After reading, do the reverse. Check that every block still ends with the number; if one does
not, the record is torn. Then copy the saved bytes back.

- **Undo the fixups before reading anything else in the record.** Otherwise any value that
  crosses the end of a block is silently wrong. The header is safe: it is in the first 48 bytes.
- **Blocks are always 512 bytes**, also on disks with 4096-byte sectors.
- A record of 1024 bytes has 2 blocks, so the array has 3 entries.
- The array's place and length come from the disk. Check both before using them.

## Useful Rust

Clippy refuses `bytes[a..b]` in the library, because it panics when the range is outside.
`bytes.get(a..b)` returns an `Option` instead. `u16::from_le_bytes` and its relatives turn bytes
into numbers. `checked_mul`, `checked_add` and `checked_shl` return `None` on a bad result, but
`checked_shl` only checks the shift distance, not whether bits fell off the end.

## Sources

- Linux-NTFS documentation:
  [boot sector](https://flatcap.github.io/linux-ntfs/ntfs/files/boot.html),
  [file record](https://flatcap.github.io/linux-ntfs/ntfs/concepts/file_record.html),
  [fixup](https://flatcap.github.io/linux-ntfs/ntfs/concepts/fixup.html)
- Microsoft:
  [file record header](https://learn.microsoft.com/en-us/windows/win32/devnotes/file-record-segment-header),
  [multi-sector header](https://learn.microsoft.com/en-us/windows/win32/devnotes/multi-sector-header),
  [Master File Table](https://learn.microsoft.com/en-us/windows/win32/devnotes/master-file-table)
