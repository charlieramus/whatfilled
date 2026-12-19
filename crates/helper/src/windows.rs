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
    HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_FAILED, WAIT_OBJECT_0,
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
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, GetDriveTypeW, GetVolumeInformationW,
    PIPE_ACCESS_INBOUND, ReadFile,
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
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_NO_ROOT_DIR, DRIVE_REMOTE};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    ShellExecuteExW,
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
    let root = wide(format!(r"{letter}:\"));
    // SAFETY: `root` ends with a zero.
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        DRIVE_NO_ROOT_DIR => return Err(HelperError::NoSuchDrive(letter)),
        DRIVE_REMOTE => return Err(HelperError::NetworkDrive(letter)),
        _ => {}
    }
    let mut name = [0_u16; 32];
    let mut before = 0;
    // SAFETY: `root` ends with a zero, `name` has the length that is given, and null is allowed for
    // everything that we don't want to know. The error mode belongs to this thread only. It keeps
    // Windows from showing a window that asks for a disk.
    let known = unsafe {
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &raw mut before);
        let known = GetVolumeInformationW(
            root.as_ptr(),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            null_mut(),
            name.as_mut_ptr(),
            name.len() as u32,
        );
        SetThreadErrorMode(before, null_mut());
        known != 0
    };
    let length = name.iter().position(|&unit| unit == 0).unwrap_or(0);
    let name = String::from_utf16_lossy(name.get(..length).unwrap_or_default());
    // If Windows doesn't know, the helper finds out why.
    if known && name != "NTFS" {
        return Err(HelperError::NotNtfs(letter));
    }
    Ok(())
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
        let com = CoInitializeEx(
            null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).cast_unsigned(),
        );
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
