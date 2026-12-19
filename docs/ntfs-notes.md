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

## 4. Attributes

After the header, a record is a list of attributes. Each starts with its kind and its length, so
the next one starts at this one plus its length. `FF FF FF FF` ends the list.

| Kind | Name | What we take from it |
|---|---|---|
| `10` | `$STANDARD_INFORMATION` | Created and modified dates, and the sparse and compressed flags |
| `20` | `$ATTRIBUTE_LIST` | Where the rest is, if the file needs more records (section 6) |
| `30` | `$FILE_NAME` | One name, the folder it is in, and a second created date |
| `80` | `$DATA` | Contents. With a name, it is an alternate data stream |

The first 16 bytes are the same for all of them:

| Offset | Bytes | Value |
|---|---|---|
| 0 | 4 | Kind |
| 4 | 4 | Length of the whole attribute. 0 would loop for ever, so it is refused |
| 8 | 1 | 0 = the value is in the record (*resident*), 1 = it is elsewhere |
| 9, 10 | 1, 2 | Length of the name in UTF-16 units, and where it is |
| 14 | 2 | Id, unique in this record |

**Resident:** the length of the value is at 16 (4 bytes), and its place is at 20 (2 bytes). The
100 bytes of `tiny.txt` are stored like this, so it takes no clusters.

**Not resident:** the first and last cluster of the file that this part covers are at 16 and 24,
the place of the run list is at 32, and the logical size is at 48.

### Dates
Dates count 100 ns units since 1601-01-01 UTC. The two created dates are the reason this tool can
work: programs can set the one in `$STANDARD_INFORMATION`, but not the one in `$FILE_NAME`. In
the fixture, `set-back-to-2019.txt` says 2019 in the first and the real date in the second. A
rename or move copies the first over the second.

### Names
A file has one `$FILE_NAME` for each hard link. Byte 65 of the value says what kind of name it is:
0 case-sensitive, 1 long, 2 short, 3 both in one. A long name and its short name are one link, so
the short one is dropped.

`$FILE_NAME` also has sizes in it. They are often out of date, so we do not use them.

## 5. Run lists

A run list says where the clusters are. This is `sizes\fragmented.bin`, 96 clusters in 6 pieces:

```
21 10 E2 03 │ 11 10 D0 │ 11 10 20 │ 11 10 20 │ 11 10 B0 │ 11 10 20 │ 00
```

The first byte of each run gives the size of the two numbers after it. In `21`, the **low** digit
says the length takes 1 byte, and the **high** digit says the distance takes 2.

| Bytes | Length | Distance from the previous run | Starts at cluster |
|---|---|---|---|
| `21 10 E2 03` | 16 | +994 | 994 |
| `11 10 D0` | 16 | −48 | 946 |
| `11 10 20` | 16 | +32 | 978 |
| `11 10 20` | 16 | +32 | 1010 |
| `11 10 B0` | 16 | −80 | 930 |
| `11 10 20` | 16 | +32 | 962 |

- **The distance is signed.** `D0` is −48, not 208.
- **It counts from the start of the previous run**, not from its end.
- **A high digit of 0 means there is no distance: the run is a gap.** It takes no space. The next
  distance counts from the last real run.

**Size on disk is the sum of the real runs.** This works for sparse files, which have large gaps,
and for compressed files, where each 16-cluster block that shrank ends in a gap.

## 6. Attribute lists

A file with many names or many pieces does not fit in one record. Its base record then gets an
`$ATTRIBUTE_LIST`, and the other records name the base record in their header (offset 32).

Each line of the list is at least 26 bytes:

| Offset | Bytes | Value |
|---|---|---|
| 0 | 4 | Kind of attribute |
| 4 | 2 | Length of this line |
| 8 | 8 | First cluster that this part covers |
| 16 | 8 | Record that holds it |
| 24 | 2 | Its id in that record |

The list can itself be stored outside the record. In the fixture it is: `names\many` needs 1056
bytes of list, more than a whole record.

**How we avoid loops.** A list could point at a record whose list points back. So another record
is only accepted if it names this file as its base, and it may not have a list of its own. Nothing
is then followed for more than one step.

## 7. From records to paths

**The MFT is a file too.** Record 0 describes it, so its run list says where all the records are.
The boot sector only gives the start. On a drive that has been used for years the table is usually
in several pieces, and its run list can even continue in another record.

**Which records are files?** Those that start with `FILE`, are in use, and have no base record.

**Paths** come from following each name's parent folder up to record 5, the top folder. On a
damaged volume that can go wrong in three ways:
- The parent is gone, or is not a folder.
- The parent's record was reused. The sequence in the reference then differs from the record's.
- Folders contain each other, so going up never ends.

In all three cases the file is kept, under `<unknown location>`.

**A file with several names** is one entry with several paths, so its size counts once.

## 8. What is not believed

An image can be damaged, or made to crash or stall the program that reads it. Each number from the
disk that decides how much to read or to keep has a limit:

| Claim on disk | Limit |
|---|---|
| Cluster size, record size | 2 MB, 64 KB |
| Size of the MFT | It has no gaps, uses no cluster twice, and its end can be read. So it is never larger than the volume |
| Size of an attribute list | 256 KB, the most that NTFS allows |
| Lines in an attribute list | Each must name a different attribute that exists. It stops at the first that does not |
| Clusters of a file | They are on the volume, and not more than it has |
| Depth of folders | A path of at most 32,767 characters. Deeper folders go to `<unknown location>` |

`total_sectors` in the boot sector is only a claim too, so it is not used to limit memory or time.

An image that is cut short inside the MFT is refused. If it is cut short after that, everything is
listed, except files whose attribute list is in the missing part.

## Useful Rust

Clippy refuses `bytes[a..b]` in the library, because it panics when the range is outside.
`bytes.get(a..b)` returns an `Option` instead. `u16::from_le_bytes` and its relatives turn bytes
into numbers. `checked_mul`, `checked_add` and `checked_shl` return `None` on a bad result, but
`checked_shl` only checks the shift distance, not whether bits fell off the end.

## Sources

- Linux-NTFS documentation:
  [boot sector](https://flatcap.github.io/linux-ntfs/ntfs/files/boot.html),
  [file record](https://flatcap.github.io/linux-ntfs/ntfs/concepts/file_record.html),
  [fixup](https://flatcap.github.io/linux-ntfs/ntfs/concepts/fixup.html),
  [data runs](https://flatcap.github.io/linux-ntfs/ntfs/concepts/data_runs.html),
  [attribute list](https://flatcap.github.io/linux-ntfs/ntfs/attributes/attribute_list.html),
  [file name](https://flatcap.github.io/linux-ntfs/ntfs/attributes/file_name.html)
- Microsoft:
  [file record header](https://learn.microsoft.com/en-us/windows/win32/devnotes/file-record-segment-header),
  [multi-sector header](https://learn.microsoft.com/en-us/windows/win32/devnotes/multi-sector-header),
  [Master File Table](https://learn.microsoft.com/en-us/windows/win32/devnotes/master-file-table)
