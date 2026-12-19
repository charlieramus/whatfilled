// Win32 calls that PowerShell cannot make by itself. Used by fixture-files.ps1 and
// make-fixtures.ps1. Every answer in the manifest comes from a Windows API called here;
// nothing in this file reads NTFS structures.
//
// Written for the C# 5 compiler that ships with Windows PowerShell 5.1.

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;
using Microsoft.Win32.SafeHandles;

public class FixtureEntry
{
    public string Kind;      // file, dir or stream
    public string Path;      // relative to the volume, with backslashes
    public long Size;        // logical size in bytes
    public long OnDisk;      // clusters that Windows says are allocated, in bytes
    public int Runs;         // allocated pieces; 0 = stored in its own record, or empty
    public long Created;     // FILETIME: 100 ns units since 1601-01-01 UTC
    public long Modified;
    public uint Names;       // hard links
    public ulong Record;     // MFT record number
    public uint Attributes;
    public string ShortName; // 8.3 name, or ""
}

public static class FixtureTools
{
    const uint GENERIC_READ = 0x80000000, GENERIC_WRITE = 0x40000000;
    const uint FILE_READ_ATTRIBUTES = 0x80, FILE_WRITE_ATTRIBUTES = 0x100;
    const uint SHARE_ALL = 7;
    const uint CREATE_NEW = 1, OPEN_EXISTING = 3;
    const uint BACKUP_SEMANTICS = 0x02000000, OPEN_REPARSE_POINT = 0x00200000;
    const uint FSCTL_SET_SPARSE = 0x000900C4, FSCTL_SET_COMPRESSION = 0x0009C040;
    const uint FSCTL_GET_RETRIEVAL_POINTERS = 0x00090073;
    const uint ATTR_DIRECTORY = 0x10, ATTR_REPARSE = 0x400;
    const int ERROR_NO_MORE_FILES = 18, ERROR_HANDLE_EOF = 38, ERROR_MORE_DATA = 234;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode, Pack = 4)]
    struct FindData
    {
        public uint Attributes;
        public long Created, Accessed, Written;
        public uint SizeHigh, SizeLow, Reserved0, Reserved1;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string Name;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 14)] public string ShortName;
    }

    [StructLayout(LayoutKind.Sequential, Pack = 4)]
    struct HandleInfo
    {
        public uint Attributes;
        public long Created, Accessed, Written;
        public uint VolumeSerial, SizeHigh, SizeLow, Links, IndexHigh, IndexLow;
    }

    [StructLayout(LayoutKind.Sequential, Pack = 4)]
    struct TokenPrivilege { public uint Count; public long Luid; public uint Attributes; }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern SafeFileHandle CreateFileW(string path, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateDirectoryW(string path, IntPtr security);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateHardLinkW(string newPath, string existingPath, IntPtr security);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool MoveFileExW(string from, string to, uint flags);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool DeleteFileW(string path);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetFileTime(SafeFileHandle handle, ref long created, IntPtr accessed, IntPtr written);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetFileInformationByHandle(SafeFileHandle handle, out HandleInfo info);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetFileSizeEx(SafeFileHandle handle, out long size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DeviceIoControl(SafeFileHandle handle, uint code, byte[] input, int inputSize, byte[] output, int outputSize, out int returned, IntPtr overlapped);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr FindFirstFileW(string pattern, out FindData data);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool FindNextFileW(IntPtr find, out FindData data);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetFileInformationByHandleEx(SafeFileHandle handle, int kind, byte[] output, int size);
    [DllImport("kernel32.dll")]
    static extern bool FindClose(IntPtr find);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool GetDiskFreeSpaceW(string root, out uint sectorsPerCluster, out uint bytesPerSector, out uint free, out uint total);
    [DllImport("kernel32.dll")]
    static extern IntPtr GetCurrentProcess();
    [DllImport("advapi32.dll", SetLastError = true)]
    static extern bool OpenProcessToken(IntPtr process, uint access, out SafeFileHandle token);
    [DllImport("advapi32.dll", SetLastError = true)]
    static extern bool SetTokenInformation(SafeFileHandle token, int kind, ref IntPtr sid, int size);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool LookupPrivilegeValueW(string system, string name, out long luid);
    [DllImport("advapi32.dll", SetLastError = true)]
    static extern bool AdjustTokenPrivileges(SafeFileHandle token, bool disableAll, ref TokenPrivilege state, int size, IntPtr previous, IntPtr returned);

    static readonly IntPtr Invalid = new IntPtr(-1);

    static Exception Failed(string what)
    {
        Win32Exception inner = new Win32Exception(Marshal.GetLastWin32Error());
        return new IOException(what + ": " + inner.Message, inner);
    }

    static SafeFileHandle Open(string path, uint access, uint disposition, uint flags)
    {
        SafeFileHandle handle = CreateFileW(path, access, SHARE_ALL, IntPtr.Zero, disposition, flags, IntPtr.Zero);
        if (handle.IsInvalid) throw Failed("open " + path);
        return handle;
    }

    // ---- Making files -------------------------------------------------------------------

    public static void NewDir(string path)
    {
        if (!CreateDirectoryW(path, IntPtr.Zero)) throw Failed("create folder " + path);
    }

    // Also makes a named stream, when the path is "file:stream".
    public static void NewFile(string path, byte[] data)
    {
        Write(Open(path, GENERIC_READ | GENERIC_WRITE, CREATE_NEW, 0), 0, data);
    }

    public static void NewCompressed(string path, byte[] data)
    {
        SafeFileHandle handle = Open(path, GENERIC_READ | GENERIC_WRITE, CREATE_NEW, 0);
        int ignored;
        byte[] defaultFormat = BitConverter.GetBytes((ushort)1);
        if (!DeviceIoControl(handle, FSCTL_SET_COMPRESSION, defaultFormat, 2, null, 0, out ignored, IntPtr.Zero))
            throw Failed("compress " + path);
        Write(handle, 0, data);
    }

    // A file of `size` bytes where only the bytes of `data`, at `offset`, were ever written.
    public static void NewSparse(string path, long size, long offset, byte[] data)
    {
        SafeFileHandle handle = Open(path, GENERIC_READ | GENERIC_WRITE, CREATE_NEW, 0);
        int ignored;
        if (!DeviceIoControl(handle, FSCTL_SET_SPARSE, null, 0, null, 0, out ignored, IntPtr.Zero))
            throw Failed("make sparse " + path);
        using (FileStream stream = new FileStream(handle, FileAccess.ReadWrite))
        {
            stream.SetLength(size);
            stream.Position = offset;
            stream.Write(data, 0, data.Length);
            stream.Flush(true);
        }
    }

    // An ordinary file in several pieces. Its 64 KB blocks are written out of order while it
    // is marked sparse, so Windows cannot lay them out in one go. The mark is then removed.
    public static void NewFragmented(string path, byte[] data, int[] order)
    {
        const int block = 65536;
        if (data.Length != block * order.Length) throw new ArgumentException("data and order do not match");
        SafeFileHandle handle = Open(path, GENERIC_READ | GENERIC_WRITE, CREATE_NEW, 0);
        int ignored;
        if (!DeviceIoControl(handle, FSCTL_SET_SPARSE, null, 0, null, 0, out ignored, IntPtr.Zero))
            throw Failed("make sparse " + path);
        using (FileStream stream = new FileStream(handle, FileAccess.ReadWrite))
        {
            stream.SetLength(data.Length);
            foreach (int i in order)
            {
                stream.Position = (long)i * block;
                stream.Write(data, i * block, block);
                stream.Flush(true);
            }
            if (!DeviceIoControl(handle, FSCTL_SET_SPARSE, new byte[] { 0 }, 1, null, 0, out ignored, IntPtr.Zero))
                throw Failed("unmark sparse " + path);
        }
    }

    static void Write(SafeFileHandle handle, long offset, byte[] data)
    {
        using (FileStream stream = new FileStream(handle, FileAccess.ReadWrite))
        {
            stream.Position = offset;
            stream.Write(data, 0, data.Length);
            stream.Flush(true);
        }
    }

    public static void Link(string newPath, string existingPath)
    {
        if (!CreateHardLinkW(newPath, existingPath, IntPtr.Zero)) throw Failed("link " + newPath);
    }

    public static void Rename(string from, string to)
    {
        if (!MoveFileExW(from, to, 0)) throw Failed("rename " + from);
    }

    public static void Delete(string path)
    {
        if (!DeleteFileW(path)) throw Failed("delete " + path);
    }

    public static long GetCreated(string path)
    {
        using (SafeFileHandle handle = Open(path, FILE_READ_ATTRIBUTES, OPEN_EXISTING, BACKUP_SEMANTICS))
        {
            HandleInfo info;
            if (!GetFileInformationByHandle(handle, out info)) throw Failed("read " + path);
            return info.Created;
        }
    }

    public static void SetCreated(string path, long created)
    {
        using (SafeFileHandle handle = Open(path, FILE_WRITE_ATTRIBUTES, OPEN_EXISTING, 0))
            if (!SetFileTime(handle, ref created, IntPtr.Zero, IntPtr.Zero)) throw Failed("set date " + path);
    }

    // ---- Asking Windows what is there ---------------------------------------------------

    // Lists everything below `root`, which must end with a backslash.
    public static List<FixtureEntry> Walk(string root)
    {
        uint sectors, bytes, free, total;
        if (!GetDiskFreeSpaceW(root, out sectors, out bytes, out free, out total)) throw Failed("cluster size of " + root);
        List<FixtureEntry> entries = new List<FixtureEntry>();
        WalkFolder(root, "", (long)sectors * bytes, entries);
        entries.Sort(delegate(FixtureEntry a, FixtureEntry b) { return string.CompareOrdinal(a.Path, b.Path); });
        return entries;
    }

    static void WalkFolder(string root, string folder, long cluster, List<FixtureEntry> entries)
    {
        FindData found;
        IntPtr find = FindFirstFileW(root + folder + "*", out found);
        if (find == Invalid)
        {
            // An empty volume root has no "." entry, so "nothing found" is not an error.
            if (Marshal.GetLastWin32Error() == 2) return;
            throw Failed("list \\" + folder);
        }
        try
        {
            do
            {
                if (found.Name == "." || found.Name == "..") continue;
                string path = folder + found.Name;
                bool isDir = (found.Attributes & ATTR_DIRECTORY) != 0;
                FixtureEntry entry = Describe(root, path, cluster, isDir ? "dir" : "file");
                entry.ShortName = found.ShortName;
                entries.Add(entry);
                AddStreams(root, path, cluster, entries);
                if (isDir && (found.Attributes & ATTR_REPARSE) == 0) WalkFolder(root, path + "\\", cluster, entries);
            } while (FindNextFileW(find, out found));
            if (Marshal.GetLastWin32Error() != ERROR_NO_MORE_FILES) throw Failed("list \\" + folder);
        }
        finally { FindClose(find); }
    }

    static void AddStreams(string root, string path, long cluster, List<FixtureEntry> entries)
    {
        const int FileStreamInfo = 7;
        byte[] list = new byte[65536];
        using (SafeFileHandle handle = Open(root + path, FILE_READ_ATTRIBUTES, OPEN_EXISTING, BACKUP_SEMANTICS | OPEN_REPARSE_POINT))
        {
            if (!GetFileInformationByHandleEx(handle, FileStreamInfo, list, list.Length))
            {
                if (Marshal.GetLastWin32Error() == ERROR_HANDLE_EOF) return; // a folder without streams
                throw Failed("list streams of " + path);
            }
        }
        for (int at = 0; ; )
        {
            // Names look like ":name:$DATA". The unnamed stream, "::$DATA", is the file itself.
            string stream = Encoding.Unicode.GetString(list, at + 24, BitConverter.ToInt32(list, at + 4));
            if (!stream.StartsWith("::", StringComparison.Ordinal) && stream.EndsWith(":$DATA", StringComparison.Ordinal))
            {
                FixtureEntry entry = Describe(root, path + stream.Substring(0, stream.Length - 6), cluster, "stream");
                entry.ShortName = "";
                entries.Add(entry);
            }
            int next = BitConverter.ToInt32(list, at);
            if (next == 0) return;
            at += next;
        }
    }

    static FixtureEntry Describe(string root, string path, long cluster, string kind)
    {
        using (SafeFileHandle handle = Open(root + path, FILE_READ_ATTRIBUTES, OPEN_EXISTING, BACKUP_SEMANTICS | OPEN_REPARSE_POINT))
        {
            HandleInfo info;
            if (!GetFileInformationByHandle(handle, out info)) throw Failed("read " + path);
            FixtureEntry entry = new FixtureEntry();
            entry.Kind = kind;
            entry.Path = path;
            entry.Created = info.Created;
            entry.Modified = info.Written;
            entry.Names = info.Links;
            entry.Record = (((ulong)info.IndexHigh << 32) | info.IndexLow) & 0x0000FFFFFFFFFFFF;
            entry.Attributes = info.Attributes;
            if (kind != "dir")
            {
                if (!GetFileSizeEx(handle, out entry.Size)) throw Failed("size " + path);
                CountClusters(handle, path, cluster, entry);
            }
            return entry;
        }
    }

    // Size on disk = the clusters Windows says it allocated. A gap in a sparse or compressed
    // file is reported with cluster number -1 and takes no space.
    static void CountClusters(SafeFileHandle handle, string path, long cluster, FixtureEntry entry)
    {
        byte[] output = new byte[16 + 16 * 512];
        long start = 0;
        while (true)
        {
            int returned;
            bool ok = DeviceIoControl(handle, FSCTL_GET_RETRIEVAL_POINTERS, BitConverter.GetBytes(start), 8, output, output.Length, out returned, IntPtr.Zero);
            int error = ok ? 0 : Marshal.GetLastWin32Error();
            if (error == ERROR_HANDLE_EOF) return; // no clusters: empty, or stored in its record
            if (!ok && error != ERROR_MORE_DATA) throw Failed("clusters of " + path);

            int count = BitConverter.ToInt32(output, 0);
            long from = BitConverter.ToInt64(output, 8);
            for (int i = 0; i < count; i++)
            {
                long next = BitConverter.ToInt64(output, 16 + 16 * i);
                long where = BitConverter.ToInt64(output, 24 + 16 * i);
                if (where != -1) { entry.Runs++; entry.OnDisk += (next - from) * cluster; }
                from = next;
            }
            if (ok) return;
            start = from;
        }
    }

    // ---- Changes to this process only ---------------------------------------------------

    // Files normally record the account that made them. This makes new files belong to the
    // built-in Administrators group, which is the same on every PC, so that the image does
    // not identify the PC it was made on.
    public static void UseNeutralOwner()
    {
        byte[] sid = new byte[SecurityIdentifier.MaxBinaryLength];
        new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null).GetBinaryForm(sid, 0);
        GCHandle pinned = GCHandle.Alloc(sid, GCHandleType.Pinned);
        SafeFileHandle token = null;
        try
        {
            IntPtr pointer = pinned.AddrOfPinnedObject();
            if (!OpenProcessToken(GetCurrentProcess(), 0x88, out token)) throw Failed("open process token");
            if (!SetTokenInformation(token, 4, ref pointer, IntPtr.Size)) throw Failed("set default owner");
            if (!SetTokenInformation(token, 5, ref pointer, IntPtr.Size)) throw Failed("set default group");
        }
        finally { if (token != null) token.Dispose(); pinned.Free(); }
    }

    // Lets an administrator list "System Volume Information", which Windows may create.
    public static void EnableBackupPrivilege()
    {
        SafeFileHandle token;
        if (!OpenProcessToken(GetCurrentProcess(), 0x28, out token)) throw Failed("open process token");
        using (token)
        {
            TokenPrivilege privilege = new TokenPrivilege();
            privilege.Count = 1;
            privilege.Attributes = 2;
            if (!LookupPrivilegeValueW(null, "SeBackupPrivilege", out privilege.Luid)) throw Failed("find privilege");
            bool ok = AdjustTokenPrivileges(token, false, ref privilege, 0, IntPtr.Zero, IntPtr.Zero);
            if (!ok || Marshal.GetLastWin32Error() != 0) throw Failed("enable backup privilege");
        }
    }

    // ---- The virtual disk file ----------------------------------------------------------

    // Overwrites the disk area of a new fixed-size VHD with zeros, so that the image cannot
    // contain leftovers from the real drive. The last 512 bytes are the VHD footer.
    public static void ZeroNewVhd(string path, long diskSize)
    {
        using (FileStream file = new FileStream(path, FileMode.Open, FileAccess.ReadWrite, FileShare.None))
        {
            byte[] cookie = new byte[8];
            if (file.Length != diskSize + 512) throw new IOException("unexpected virtual disk file size " + file.Length);
            file.Position = diskSize;
            if (file.Read(cookie, 0, 8) != 8 || Encoding.ASCII.GetString(cookie) != "conectix")
                throw new IOException("this is not a fixed-size VHD");
            byte[] zeros = new byte[1 << 20];
            file.Position = 0;
            for (long left = diskSize; left > 0; left -= zeros.Length)
                file.Write(zeros, 0, (int)Math.Min(left, zeros.Length));
            file.Flush(true);
        }
    }

    public static byte[] ReadRange(string path, long offset, int length)
    {
        using (FileStream file = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read))
        {
            byte[] data = new byte[length];
            file.Position = offset;
            int done = 0;
            while (done < length)
            {
                int read = file.Read(data, done, length - done);
                if (read == 0) throw new EndOfStreamException(path);
                done += read;
            }
            return data;
        }
    }

    public static void SaveCompressed(string path, byte[] data)
    {
        using (FileStream file = new FileStream(path, FileMode.CreateNew))
        using (GZipStream gzip = new GZipStream(file, CompressionLevel.Optimal))
            gzip.Write(data, 0, data.Length);
    }

    // True if `data` contains `pattern`. ASCII letters match in either case.
    public static bool Contains(byte[] data, byte[] pattern)
    {
        byte[] folded = new byte[pattern.Length];
        for (int i = 0; i < pattern.Length; i++) folded[i] = Fold(pattern[i]);
        for (int at = 0; at <= data.Length - folded.Length; at++)
        {
            int i = 0;
            while (i < folded.Length && Fold(data[at + i]) == folded[i]) i++;
            if (i == folded.Length) return true;
        }
        return false;
    }

    static byte Fold(byte b) { return b >= 65 && b <= 90 ? (byte)(b + 32) : b; }
}
