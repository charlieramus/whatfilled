//! The calls to Windows that Rust's standard library does not have. All unsafe code is here.
//! The helper program does not use any of it.

#![allow(unsafe_code)]

use std::io::{self, ErrorKind, Read};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING, ERROR_TIMEOUT,
    FILETIME, HANDLE, INVALID_HANDLE_VALUE, LocalFree, SYSTEMTIME, WAIT_FAILED, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, GetDiskFreeSpaceExW, GetDriveTypeW,
    GetVolumeInformationW, PIPE_ACCESS_INBOUND, ReadFile,
};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetThreadErrorMode};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, GetProcessId, OpenProcessToken, WaitForMultipleObjects,
};
use windows_sys::Win32::System::Time::{
    DYNAMIC_TIME_ZONE_INFORMATION, FileTimeToSystemTime, SystemTimeToFileTime,
    SystemTimeToTzSpecificLocalTimeEx, TzSpecificLocalTimeToSystemTimeEx,
};
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_NO_ROOT_DIR, DRIVE_REMOTE};
use windows_sys::Win32::UI::Shell::{
    ILFree, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    SHOpenFolderAndSelectItems, SHParseDisplayName, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::HelperError;

/// How many bytes Windows keeps for us in the pipe.
const PIPE_SIZE: u32 = 1024 * 1024;

/// UTF-16 with a zero at the end, as Windows wants it.
fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

/// Turns Windows' "0 means failure" into a result.
fn check(result: i32) -> io::Result<()> {
    match result {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn is(error: &io::Error, code: u32) -> bool {
    error.raw_os_error() == Some(code.cast_signed())
}

/// Finds out, without admin rights, if there is no point in trying to read this drive.
pub fn check_drive(letter: char) -> Result<(), HelperError> {
    match file_system(letter)? {
        Ok(name) if name != "NTFS" => Err(HelperError::NotNtfs(letter)),
        // If Windows doesn't know, the helper finds out why.
        _ => Ok(()),
    }
}

/// Every drive letter of this computer, and why it can't be read if that is clear already. This
/// needs no admin rights.
pub fn drives() -> Vec<(char, Result<(), HelperError>)> {
    let found = ('A'..='Z').map(|letter| {
        let result = file_system(letter).and_then(|name| match name {
            Ok(name) if name == "NTFS" => Ok(()),
            Ok(_) => Err(HelperError::NotNtfs(letter)),
            // Such as a card reader without a card.
            Err(error) => Err(HelperError::Unreadable(error.to_string())),
        });
        (letter, result)
    });
    found
        .filter(|(_, result)| !matches!(result, Err(HelperError::NoSuchDrive(_))))
        .collect()
}

/// The name of the file system, or why Windows doesn't know it.
fn file_system(letter: char) -> Result<io::Result<String>, HelperError> {
    let root = wide(format!(r"{letter}:\"));
    // SAFETY: `root` ends with a zero.
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        DRIVE_NO_ROOT_DIR => return Err(HelperError::NoSuchDrive(letter)),
        DRIVE_REMOTE => return Err(HelperError::NetworkDrive(letter)),
        _ => {}
    }
    let mut name = [0_u16; 32];
    // SAFETY: `root` ends with a zero, `name` has the length that is given, and null is allowed for
    // everything that we don't want to know.
    let result = without_asking(|| unsafe {
        check(GetVolumeInformationW(
            root.as_ptr(),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            null_mut(),
            name.as_mut_ptr(),
            name.len() as u32,
        ))
    });
    let length = name.iter().position(|&unit| unit == 0).unwrap_or(0);
    let name = String::from_utf16_lossy(name.get(..length).unwrap_or_default());
    Ok(result.map(|()| name))
}

/// Keeps Windows from showing a window that asks for a disk, during this call.
fn without_asking<T>(call: impl FnOnce() -> T) -> T {
    let mut before = 0;
    // SAFETY: `before` is there to be written to. The mode belongs to this thread only.
    unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS, &raw mut before) };
    let result = call();
    // SAFETY: null is allowed for a mode that we don't want to know.
    unsafe { SetThreadErrorMode(before, null_mut()) };
    result
}

/// How full a drive is, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    /// Never more than `total`.
    pub free: u64,
    /// Never 0.
    pub total: u64,
}

impl Space {
    /// `None` if these numbers make no sense together. If an administrator limits how much each user
    /// may store, Windows gives that limit as the size, and more can be free than that.
    pub fn new(free: u64, total: u64) -> Option<Space> {
        (total > 0 && free <= total).then_some(Space { free, total })
    }
}

/// Asks Windows how full a drive is. This needs no admin rights.
///
/// # Errors
/// If there is no such drive, if Windows doesn't know, or if its numbers make no sense.
pub fn space(letter: char) -> io::Result<Space> {
    let root = wide(format!(r"{letter}:\"));
    let (mut free, mut total) = (0, 0);
    // SAFETY: `root` ends with a zero, the numbers are there to be written to, and null is allowed for
    // what this user may still store. That can be less, but this is about the drive.
    without_asking(|| unsafe {
        check(GetDiskFreeSpaceExW(
            root.as_ptr(),
            null_mut(),
            &raw mut total,
            &raw mut free,
        ))
    })?;
    Space::new(free, total).ok_or_else(|| ErrorKind::InvalidData.into())
}

/// Asks Windows for the serial number of the volume behind this letter. It is made when the volume is
/// formatted, so it tells two drives apart that were behind the same letter, such as two USB sticks.
/// This needs no admin rights.
///
/// # Errors
/// If there is no such drive, or if Windows doesn't know.
pub fn serial(letter: char) -> io::Result<u32> {
    let root = wide(format!(r"{letter}:\"));
    let mut serial = 0;
    // SAFETY: `root` ends with a zero, the number is there to be written to, and null is allowed for
    // everything that we don't want to know.
    without_asking(|| unsafe {
        check(GetVolumeInformationW(
            root.as_ptr(),
            null_mut(),
            0,
            &raw mut serial,
            null_mut(),
            null_mut(),
            null_mut(),
            0,
        ))
    })?;
    Ok(serial)
}

/// Opens the folder of this file in Explorer, with the file selected. It never opens the file.
///
/// # Errors
/// If it does not exist any more, or if Explorer can't show it.
pub fn show_in_explorer(path: &Path) -> io::Result<()> {
    let path = wide(path);
    // SAFETY: `path` ends with a zero. Windows makes the list, which is checked by `code` and freed
    // once. Without a count of files, it selects the one that the list names. Windows wants COM to
    // be started for this. It is stopped again only if that worked.
    let code = unsafe {
        let com = start_com();
        let mut list = null_mut();
        let mut code = SHParseDisplayName(path.as_ptr(), null_mut(), &raw mut list, 0, null_mut());
        if code >= 0 {
            code = SHOpenFolderAndSelectItems(list, 0, null(), 0);
            ILFree(list);
        }
        if com >= 0 {
            CoUninitialize();
        }
        code
    };
    match code {
        0.. => Ok(()),
        // Windows puts its normal errors into codes that start with 0x8007.
        _ if code >> 16 == 0x8007_u16.cast_signed().into() => {
            Err(io::Error::from_raw_os_error(code & 0xFFFF))
        }
        _ => Err(io::Error::other(format!("error {code:#010x}"))),
    }
}

/// Starts COM on this thread. If the result is not negative, it must be stopped again.
fn start_com() -> i32 {
    let mode = COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE;
    // SAFETY: the first argument must be null.
    unsafe { CoInitializeEx(null(), mode.cast_unsigned()) }
}

/// 32 random digits, 0 to 9 and a to f.
pub fn random_id() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    // SAFETY: `bytes` has the length that is given. With this flag, no algorithm is needed.
    let status = unsafe {
        BCryptGenRandom(
            null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status != 0 {
        return Err(io::Error::other("Windows gave no random numbers"));
    }
    Ok(format!("{:032x}", u128::from_le_bytes(bytes)))
}

/// Starts a program after Windows has shown its admin prompt, without a window of its own.
/// `arguments` must not need any quotes.
pub fn start_as_admin(program: &Path, arguments: &str) -> Result<OwnedHandle, HelperError> {
    let program_text = wide(program);
    let arguments = wide(arguments);
    let verb = wide("runas");
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Give us the process, return only when it has started, and leave error messages to us.
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ptr(),
        lpFile: program_text.as_ptr(),
        lpParameters: arguments.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };
    // SAFETY: all texts end with a zero and live until the call is over. Windows wants COM to be
    // started for this call. It is stopped again only if that worked.
    let result = unsafe {
        let com = start_com();
        let result = check(ShellExecuteExW(&raw mut info));
        if com >= 0 {
            CoUninitialize();
        }
        result
    };
    match result {
        // Windows gives up with a timeout if nobody answers the prompt.
        Err(e) if is(&e, ERROR_CANCELLED) || is(&e, ERROR_TIMEOUT) => Err(HelperError::Declined),
        Err(e) if is(&e, ERROR_FILE_NOT_FOUND) => Err(HelperError::HelperMissing(program.into())),
        Err(e) => Err(HelperError::Windows(e)),
        Ok(()) if info.hProcess.is_null() => Err(HelperError::Windows(io::Error::other(
            "Windows did not say which process it started",
        ))),
        // SAFETY: Windows opened this process for us, and it is ours to close.
        Ok(()) => Ok(unsafe { OwnedHandle::from_raw_handle(info.hProcess) }),
    }
}

pub fn process_id(process: &OwnedHandle) -> io::Result<u32> {
    // SAFETY: the process is open.
    match unsafe { GetProcessId(process.as_raw_handle()) } {
        0 => Err(io::Error::last_os_error()),
        id => Ok(id),
    }
}

/// The current user's security identifier, such as `S-1-5-21-...`.
fn current_user() -> io::Result<String> {
    let mut token = null_mut();
    // SAFETY: the current process is always open, and `token` is ours to close.
    let token = unsafe {
        check(OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY,
            &raw mut token,
        ))?;
        OwnedHandle::from_raw_handle(token)
    };
    // It starts with a pointer, so it must be aligned like one. An identifier has at most 68 bytes.
    let mut user = [0_u64; 32];
    let mut used = 0;
    let mut text = null_mut();
    // SAFETY: `user` has the size that is given. After success it holds a `TOKEN_USER`, which points
    // to an identifier in the same memory. `text` then ends with a zero, and is ours to free.
    unsafe {
        check(GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            user.as_mut_ptr().cast(),
            size_of_val(&user) as u32,
            &raw mut used,
        ))?;
        let user = &*user.as_ptr().cast::<TOKEN_USER>();
        check(ConvertSidToStringSidW(user.User.Sid, &raw mut text))?;
        let length = (0..).take_while(|&at| *text.add(at) != 0).count();
        let copy = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        Ok(copy)
    }
}

/// Our end of a pipe that one other program can write to.
pub struct Pipe {
    /// What Windows needs while it works on a connection or a read. Only Windows may touch it then,
    /// so it stays in one place, and is only freed when no work is going on.
    work: *mut OVERLAPPED,
    /// Whether work is going on. Waiting for it when there is none could take forever.
    busy: bool,
    /// Set by Windows when the work is done.
    done: OwnedHandle,
    handle: OwnedHandle,
    limit: Duration,
}

impl Pipe {
    /// Makes the pipe and starts to wait for a program to connect. Only this user and
    /// administrators may, only from this computer, and only one of them.
    pub fn listen(name: &str) -> io::Result<Pipe> {
        // Rights: to write, and to read the pipe's attributes, which opening it always asks for.
        // "BA" is every administrator, because another account may answer the admin prompt.
        let user = current_user()?;
        let rules = wide(format!("D:P(A;;0x120196;;;{user})(A;;0x120196;;;BA)"));
        let name = wide(name);
        let mut security = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 0,
        };
        // SAFETY: both texts end with a zero. Windows makes the descriptor, and it is freed once, after
        // its last use. The handle is checked before it is wrapped, and is ours to close.
        let handle = unsafe {
            check(ConvertStringSecurityDescriptorToSecurityDescriptorW(
                rules.as_ptr(),
                SDDL_REVISION_1,
                &raw mut security.lpSecurityDescriptor,
                null_mut(),
            ))?;
            let handle = CreateNamedPipeW(
                name.as_ptr(),
                // It fails if a pipe with this name exists, so nobody can have made it before us.
                PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                0,
                PIPE_SIZE,
                0,
                &raw const security,
            );
            let error = io::Error::last_os_error();
            LocalFree(security.lpSecurityDescriptor);
            if handle == INVALID_HANDLE_VALUE {
                return Err(error);
            }
            OwnedHandle::from_raw_handle(handle)
        };
        // SAFETY: null is allowed for the name and the rights. The result is checked, and ours.
        let done = unsafe {
            let done = CreateEventW(null(), 1, 0, null());
            if done.is_null() {
                return Err(io::Error::last_os_error());
            }
            OwnedHandle::from_raw_handle(done)
        };
        let mut pipe = Pipe {
            work: Box::into_raw(Box::new(OVERLAPPED {
                hEvent: done.as_raw_handle(),
                ..Default::default()
            })),
            busy: false,
            done,
            handle,
            limit: Duration::ZERO,
        };
        // SAFETY: the pipe is open, and `work` lives until `drop`, which ends this work first.
        let started = check(unsafe { ConnectNamedPipe(pipe.handle.as_raw_handle(), pipe.work) });
        match started {
            Err(e) if is(&e, ERROR_IO_PENDING) => {
                pipe.busy = true;
                Ok(pipe)
            }
            Err(e) => Err(e),
            Ok(()) => Err(io::Error::other("the pipe was connected too early")),
        }
    }

    /// Waits until a program has connected, and returns its process number. Gives up early if
    /// `helper` ends.
    pub fn accept(&mut self, helper: &OwnedHandle, limit: Duration) -> Result<u32, HelperError> {
        self.limit = limit;
        // Here, "the end of the file" means that the helper ended.
        self.finish(Some(helper))?;
        let mut client = 0;
        // SAFETY: the pipe is open, and `client` is a place for one number.
        check(unsafe { GetNamedPipeClientProcessId(self.handle.as_raw_handle(), &raw mut client) })
            .map_err(HelperError::Windows)?;
        Ok(client)
    }

    /// The longest that one read may take.
    pub fn set_limit(&mut self, limit: Duration) {
        self.limit = limit;
    }

    /// Waits for the work that was started, and returns how many bytes it moved. When this
    /// returns, Windows no longer uses `work` or the memory for a read.
    fn finish(&mut self, helper: Option<&OwnedHandle>) -> io::Result<usize> {
        let mut handles: [HANDLE; 2] = [self.done.as_raw_handle(), null_mut()];
        let mut count = 1;
        if let (Some(helper), [_, second]) = (helper, &mut handles) {
            *second = helper.as_raw_handle();
            count = 2;
        }
        let limit = u32::try_from(self.limit.as_millis()).unwrap_or(u32::MAX - 1);
        // SAFETY: the first `count` handles are open.
        let woken = unsafe { WaitForMultipleObjects(count, handles.as_ptr(), 0, limit) };
        let wait_error = io::Error::last_os_error();
        if woken != WAIT_OBJECT_0 {
            self.cancel();
        }
        let mut moved = 0;
        // SAFETY: `work` belongs to work on this handle. This waits until Windows is done with it.
        let result = check(unsafe {
            GetOverlappedResult(self.handle.as_raw_handle(), self.work, &raw mut moved, 1)
        });
        self.busy = false;
        match result {
            // Also if it was done just before it was cancelled.
            Ok(()) => Ok(moved as usize),
            Err(e) if woken == WAIT_OBJECT_0 => Err(e),
            Err(_) if woken == WAIT_FAILED => Err(wait_error),
            Err(_) if woken == WAIT_OBJECT_0 + 1 => Err(ErrorKind::UnexpectedEof.into()),
            Err(_) => Err(ErrorKind::TimedOut.into()),
        }
    }

    fn cancel(&self) {
        // SAFETY: the pipe is open. It is not an error if there is nothing to cancel.
        unsafe { CancelIoEx(self.handle.as_raw_handle(), self.work) };
    }
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let size = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        // SAFETY: `buf` has at least `size` bytes. `finish` comes right after, and only returns when
        // Windows no longer uses `buf` and `work`.
        let started = check(unsafe {
            ReadFile(
                self.handle.as_raw_handle(),
                buf.as_mut_ptr(),
                size,
                null_mut(),
                self.work,
            )
        });
        let result = match started {
            Err(e) if !is(&e, ERROR_IO_PENDING) => Err(e),
            _ => {
                self.busy = true;
                self.finish(None)
            }
        };
        match result {
            // The other side closed the pipe, and everything that it sent has been read.
            Err(e) if is(&e, ERROR_BROKEN_PIPE) => Ok(0),
            result => result,
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        if self.busy {
            self.cancel();
            let mut moved = 0;
            // SAFETY: the pipe is open. This waits until Windows is done with `work`.
            unsafe {
                GetOverlappedResult(self.handle.as_raw_handle(), self.work, &raw mut moved, 1)
            };
        }
        // SAFETY: it came from a `Box`, and neither we nor Windows use it after this.
        drop(unsafe { Box::from_raw(self.work) });
    }
}

/// A date on this computer's clock and calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocalTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

/// Turns a date as NTFS stores it into local time, with the daylight saving time of that date.
/// `None` if Windows cannot show a date this late.
pub fn local_time(date: u64) -> Option<LocalTime> {
    local_time_in(None, date)
}

/// The start of a day in local time, as a date like those that NTFS stores. `None` if there is no
/// such day.
pub fn midnight(year: u16, month: u16, day: u16) -> Option<u64> {
    midnight_in(None, year, month, day)
}

/// Without a zone, it is the one that this computer uses.
fn local_time_in(zone: Option<&DYNAMIC_TIME_ZONE_INFORMATION>, date: u64) -> Option<LocalTime> {
    let zone = zone.map_or(null(), |zone| &raw const *zone);
    let file_time = FILETIME {
        dwLowDateTime: date as u32,
        dwHighDateTime: (date >> 32) as u32,
    };
    let (mut utc, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    // SAFETY: all pointers are to places of the right type, and the zone can be null.
    unsafe {
        check(FileTimeToSystemTime(&raw const file_time, &raw mut utc)).ok()?;
        check(SystemTimeToTzSpecificLocalTimeEx(
            zone,
            &raw const utc,
            &raw mut local,
        ))
        .ok()?;
    }
    Some(LocalTime {
        year: local.wYear,
        month: local.wMonth,
        day: local.wDay,
        hour: local.wHour,
        minute: local.wMinute,
    })
}

fn midnight_in(
    zone: Option<&DYNAMIC_TIME_ZONE_INFORMATION>,
    year: u16,
    month: u16,
    day: u16,
) -> Option<u64> {
    let zone = zone.map_or(null(), |zone| &raw const *zone);
    let local = SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDay: day,
        ..Default::default()
    };
    let mut utc = SYSTEMTIME::default();
    let mut date = FILETIME::default();
    // SAFETY: as above. The first call is only there to refuse days that do not exist.
    unsafe {
        check(SystemTimeToFileTime(&raw const local, &raw mut date)).ok()?;
        check(TzSpecificLocalTimeToSystemTimeEx(
            zone,
            &raw const local,
            &raw mut utc,
        ))
        .ok()?;
        check(SystemTimeToFileTime(&raw const utc, &raw mut date)).ok()?;
    }
    Some(u64::from(date.dwHighDateTime) << 32 | u64::from(date.dwLowDateTime))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: u64 = 36_000_000_000;

    /// New York: 5 hours behind UTC, and 4 from the second Sunday in March to the first in November.
    fn new_york() -> DYNAMIC_TIME_ZONE_INFORMATION {
        zone("Eastern Standard Time", 300, -60)
    }

    /// Windows looks up the rules of each year by the name of the zone.
    fn zone(name: &str, bias: i32, summer: i32) -> DYNAMIC_TIME_ZONE_INFORMATION {
        let mut key = [0; 128];
        key.iter_mut()
            .zip(name.encode_utf16())
            .for_each(|(to, unit)| *to = unit);
        let change = |month, week| SYSTEMTIME {
            wMonth: month,
            wDay: week,
            wHour: 2,
            ..Default::default()
        };
        DYNAMIC_TIME_ZONE_INFORMATION {
            Bias: bias,
            StandardDate: change(11, 1),
            DaylightDate: change(3, 2),
            DaylightBias: summer,
            TimeZoneKeyName: key,
            ..Default::default()
        }
    }

    #[test]
    fn days_with_a_change_of_the_clock() {
        let zone = new_york();
        let start = |month, day| midnight_in(Some(&zone), 2026, month, day).unwrap();
        assert_eq!(start(3, 8) - start(3, 7), 24 * HOUR);
        assert_eq!(start(3, 9) - start(3, 8), 23 * HOUR); // An hour is skipped.
        assert_eq!(start(11, 1) - start(10, 31), 24 * HOUR);
        assert_eq!(start(11, 2) - start(11, 1), 25 * HOUR); // An hour comes twice.

        let shown = |date| {
            let time = local_time_in(Some(&zone), date).unwrap();
            (time.month, time.day, time.hour, time.minute)
        };
        // Each date uses the clock of its own day, not today's.
        for (month, day) in [(1, 15), (3, 8), (3, 9), (7, 15), (11, 1), (11, 2)] {
            assert_eq!(shown(start(month, day)), (month, day, 0, 0));
        }
        assert_eq!(shown(start(3, 8) + 2 * HOUR), (3, 8, 3, 0));
        assert_eq!(shown(start(11, 1) + 2 * HOUR), (11, 1, 1, 0));
    }

    #[test]
    fn the_first_and_last_dates() {
        let utc = zone("UTC", 0, 0);
        let utc = Some(&utc);
        let day = 24 * HOUR;
        assert_eq!(midnight_in(utc, 1601, 1, 1), Some(0));
        assert_eq!(midnight_in(utc, 1970, 1, 1), Some(134_774 * day));
        let leap_day = midnight_in(utc, 2028, 2, 29).unwrap();
        assert_eq!(midnight_in(utc, 2028, 2, 28), Some(leap_day - day));
        assert_eq!(local_time_in(utc, 0).unwrap().year, 1601);
        assert_eq!(local_time_in(utc, u64::MAX), None);
        for (year, month, day) in [
            (2026, 2, 29),
            (2026, 13, 1),
            (2026, 0, 1),
            (2026, 4, 31),
            (1600, 1, 1),
            (0, 0, 0),
        ] {
            let found = midnight_in(utc, year, month, day);
            assert_eq!(found, None, "{year}-{month}-{day}");
        }
    }
}
