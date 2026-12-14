//! Files, and the error type the rest of this crate reports them with.
//!
//! `std::io` is 74 uses across the compiler, and what those uses need is narrow: open a file,
//! read it whole, write bytes, ask whether it exists and how big it is. `std::io`'s generality -
//! `BufReader`, `Seek`, the `Read`/`Write` traits over anything - exists so the same code can
//! drive a socket, a cursor and a compressor. This compiler reads source and writes artefacts.
//!
//! `Error` here is an `Errno` and a note, not a boxed `dyn Error`. The boxing in `std::io::Error`
//! exists so a user-supplied `Read` can report a failure that is not an errno; there are no
//! user-supplied readers here.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::libc_lite as libc;
use crate::path::Path;
use crate::Errno;

/// A file operation that failed.
///
/// `what` is a `Cow`, not a `&'static str`. Most failures name a syscall and nothing else, which
/// a literal covers with no allocation - but callers at the edge of the program build a reason
/// out of a value they were given (`format!("{why}")`), and a borrowed-only field cannot hold
/// that. `std::io::Error` boxes a `dyn Error` for the same reason; this is the same need with
/// two orders of magnitude less machinery.
#[derive(Clone)]
pub struct Error {
    errno: Errno,
    kind: ErrorKind,
    what: alloc::borrow::Cow<'static, str>,
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        self.errno == other.errno
            && self.kind == other.kind
            && crate::path::bytes_equal(self.what.as_bytes(), other.what.as_bytes())
    }
}

impl Eq for Error {}

impl Error {
    /// Build one from an errno the caller obtained itself.
    ///
    /// For callers that make a syscall this crate does not wrap - `flock` calls `fcntl` directly
    /// and needs to report the failure in the same type as its `open`.
    pub fn from_errno(errno: Errno, what: &'static str) -> Error {
        Error { errno, kind: ErrorKind::of(errno), what: alloc::borrow::Cow::Borrowed(what) }
    }

    /// The underlying errno.
    pub fn errno(&self) -> Errno {
        self.errno
    }

    /// The file was larger than the caller's limit.
    ///
    /// `EFBIG` because that is what it means, even though no syscall reported it: the caller has
    /// a size limit of its own and this is how it says so in the same type.
    pub fn too_large() -> Error {
        Error::from_errno(Errno(libc::EFBIG), "file too large")
    }

    /// `getcwd` failed.
    pub fn no_cwd() -> Error {
        Error::from_errno(Errno::current(), "getcwd")
    }

    /// The bytes were not what the caller expected.
    ///
    /// `EILSEQ`, and no syscall reported it: a decoder that has read a file and found it
    /// malformed needs to report that in the same type as the read itself.
    pub fn invalid_data(what: &'static str) -> Error {
        Error::from_errno(Errno(libc::EILSEQ), what)
    }

    /// The broad category of failure.
    ///
    /// A handful of cases, not `std::io::ErrorKind`'s forty: these are the ones the compiler
    /// words a different message for. Everything else is `Other` and gets the errno's own text,
    /// which says more than a category name would.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// An error in a named category, carrying a reason the caller built.
    pub fn new(kind: ErrorKind, what: impl Into<alloc::borrow::Cow<'static, str>>) -> Error {
        Error { errno: Errno(0), kind, what: what.into() }
    }

    /// An error that fits no category, carrying a reason.
    pub fn other(what: impl Into<alloc::borrow::Cow<'static, str>>) -> Error {
        Error::new(ErrorKind::Other, what)
    }

    /// Whether the file was not there.
    ///
    /// Its own method because it is the one distinction callers actually make: a missing file is
    /// usually a decision, and every other failure is a report.
    pub fn is_not_found(&self) -> bool {
        self.errno.0 == libc::ENOENT
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.errno.0 == 0 {
            // Built by `new`/`other` rather than by a failed syscall: there is no errno to
            // render, and printing "Undefined error: 0" beside the reason would be noise.
            return f.write_str(&self.what);
        }
        let mut buf = [0u8; 128];
        f.write_str(&self.what)?;
        f.write_str(": ")?;
        f.write_str(self.errno.message(&mut buf))
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl core::error::Error for Error {}

/// The failure categories callers word a message for.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ErrorKind {
    /// `ENOENT`.
    NotFound,
    /// `EACCES` or `EPERM`.
    PermissionDenied,
    /// `EISDIR`.
    IsADirectory,
    /// The caller was handed something it could not use. No errno behind it.
    InvalidInput,
    /// Bytes that were read but did not mean what they had to. No errno behind it.
    InvalidData,
    /// Anything else; the errno's own message is the description.
    Other,
}

impl ErrorKind {
    /// The category an errno falls into.
    fn of(errno: Errno) -> ErrorKind {
        match errno.0 {
            libc::ENOENT => ErrorKind::NotFound,
            libc::EACCES | libc::EPERM => ErrorKind::PermissionDenied,
            libc::EISDIR => ErrorKind::IsADirectory,
            libc::EILSEQ => ErrorKind::InvalidData,
            _ => ErrorKind::Other,
        }
    }
}

/// The result of a file operation.
pub type Result<T> = core::result::Result<T, Error>;

fn err(what: &'static str) -> Error {
    let errno = Errno::current();
    Error { errno, kind: ErrorKind::of(errno), what: alloc::borrow::Cow::Borrowed(what) }
}

/// An open file.
///
/// Closes on drop. There is no `sync_all`: nothing here writes anything a crash must not lose,
/// and adding one would imply a durability guarantee the compiler does not make.
///
/// Opened close-on-exec, so a child another thread starts never inherits it. `Stdio::from` still
/// works: the child moves it above 0, 1 and 2 and `dup2`s it back, which clears the flag on the copy.
pub struct File {
    fd: libc::c_int,
}

impl File {
    /// Open for reading.
    pub fn open(path: impl AsRef<Path>) -> Result<File> {
        let c = path.as_ref().as_c();
        let fd = unsafe { libc::open2(c.as_ptr().cast(), libc::O_RDONLY | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(err("open"));
        }
        Ok(File { fd })
    }

    /// Create or truncate for writing.
    pub fn create(path: impl AsRef<Path>) -> Result<File> {
        let c = path.as_ref().as_c();
        let fd = unsafe {
            libc::open3(
                c.as_ptr().cast(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                0o644,
            )
        };
        if fd < 0 {
            return Err(err("create"));
        }
        Ok(File { fd })
    }

    /// Open for appending, creating if absent.
    pub fn append(path: impl AsRef<Path>) -> Result<File> {
        let c = path.as_ref().as_c();
        let fd = unsafe {
            libc::open3(
                c.as_ptr().cast(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_APPEND | libc::O_CLOEXEC,
                0o644,
            )
        };
        if fd < 0 {
            return Err(err("append"));
        }
        Ok(File { fd })
    }

    /// Open an existing file for both reading and writing.
    pub fn open_rw(path: impl AsRef<Path>) -> Result<File> {
        let c = path.as_ref().as_c();
        let fd = unsafe { libc::open2(c.as_ptr().cast(), libc::O_RDWR | libc::O_CLOEXEC) };
        if fd < 0 {
            return Err(err("open"));
        }
        Ok(File { fd })
    }

    /// Create or truncate, opened for both reading and writing.
    ///
    /// `create` alone is write-only, which is what a file being written wants - but the metadata
    /// encoder rewinds its own output to measure what it wrote when `-Zmeta-stats` is on, so it
    /// needs to read back a file it is writing.
    pub fn create_rw(path: impl AsRef<Path>) -> Result<File> {
        let c = path.as_ref().as_c();
        let fd = unsafe {
            libc::open3(
                c.as_ptr().cast(),
                libc::O_RDWR | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                0o644,
            )
        };
        if fd < 0 {
            return Err(err("create"));
        }
        Ok(File { fd })
    }

    /// Move the read/write position to an absolute offset, returning where it landed.
    pub fn seek(&mut self, offset: u64) -> Result<u64> {
        let n = unsafe { libc::lseek(self.fd, offset as libc::off_t, libc::SEEK_SET) };
        if n < 0 {
            return Err(err("lseek"));
        }
        Ok(n as u64)
    }

    /// Where the read/write position currently is.
    pub fn stream_position(&self) -> Result<u64> {
        let n = unsafe { libc::lseek(self.fd, 0, libc::SEEK_CUR) };
        if n < 0 {
            return Err(err("lseek"));
        }
        Ok(n as u64)
    }

    /// Wrap an existing raw file descriptor.
    ///
    /// # Safety
    /// The caller must transfer ownership of an open file descriptor.
    pub unsafe fn from_raw_fd(fd: i32) -> File {
        File { fd }
    }

    /// Borrow the underlying raw file descriptor.
    pub fn as_raw_fd(&self) -> i32 {
        self.fd
    }

    /// Consume this `File` and return its raw file descriptor without closing it.
    pub fn into_raw_fd(self) -> i32 {
        let fd = self.fd;
        core::mem::forget(self);
        fd
    }

    /// Flush all modified data and metadata to disk via `fsync(2)`.
    pub fn sync_all(&self) -> Result<()> {
        if unsafe { libc::fsync(self.fd) } != 0 {
            Err(err("fsync"))
        } else {
            Ok(())
        }
    }

    /// Set permissions on this open file via `fchmod(2)`.
    pub fn set_permissions_mode(&self, mode: u32) -> Result<()> {
        if unsafe { libc::fchmod(self.fd, mode as libc::mode_t) } != 0 {
            Err(err("fchmod"))
        } else {
            Ok(())
        }
    }

    /// Acquire an exclusive advisory lock on this file.
    pub fn lock_exclusive(&self, nonblocking: bool) -> Result<()> {
        flock_exclusive(self.fd, nonblocking).map_err(|e| Error::from_errno(e, "flock"))
    }

    /// Acquire a shared advisory lock on this file.
    pub fn lock_shared(&self, nonblocking: bool) -> Result<()> {
        flock_shared(self.fd, nonblocking).map_err(|e| Error::from_errno(e, "flock"))
    }

    /// Release an advisory lock on this file.
    pub fn unlock(&self) -> Result<()> {
        flock_unlock(self.fd).map_err(|e| Error::from_errno(e, "flock"))
    }

    /// Move the position back to the start.
    pub fn rewind(&mut self) -> Result<()> {
        self.seek(0).map(|_| ())
    }

    /// `fstat(2)` on the open descriptor.
    pub fn metadata(&self) -> Result<Metadata> {
        let mut st: libc::stat = unsafe { core::mem::zeroed() };
        if unsafe { libc::fstat(self.fd, &mut st) } != 0 {
            return Err(err("fstat"));
        }
        Ok(Metadata { st })
    }

    /// Read into a buffer, returning how much arrived. Zero means end of file.
    pub fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        loop {
            let n = unsafe { libc::read(self.fd, out.as_mut_ptr().cast(), out.len().min(1 << 30)) };
            if n < 0 {
                if Errno::current().0 == libc::EINTR {
                    continue;
                }
                return Err(err("read"));
            }
            return Ok(n as usize);
        }
    }

    /// The raw descriptor, for the few callers that mmap or `isatty`.
    pub fn raw(&self) -> libc::c_int {
        self.fd
    }

    fn step_read_to_end(&mut self, out: &mut Vec<u8>) -> i32 {
        let mut chunk = [0u8; 64 * 1024];
        let n = unsafe { libc::read(self.fd, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 {
            if Errno::current().0 == libc::EINTR {
                return 1;
            }
            return -1;
        }
        if n == 0 {
            return 0;
        }
        out.extend_from_slice(&chunk[..n as usize]);
        1
    }

    /// Read the rest of the file.
    pub fn read_to_end(&mut self, out: &mut Vec<u8>) -> Result<usize> {
        let start = out.len();
        let status = loop {
            let s = self.step_read_to_end(out);
            if s <= 0 {
                break s;
            }
        };
        if status < 0 {
            Err(err("read"))
        } else {
            Ok(out.len() - start)
        }
    }

    /// Write all of `bytes`, looping over short writes.
    pub fn write_all(&mut self, mut bytes: &[u8]) -> Result<()> {
        while !bytes.is_empty() {
            // One write(2) call takes at most INT_MAX bytes on macOS and fails with EINVAL above it.
            let take = bytes.len().min(1 << 30);
            let n = unsafe { libc::write(self.fd, bytes.as_ptr().cast(), take) };
            if n < 0 {
                if Errno::current().0 == libc::EINTR {
                    continue;
                }
                return Err(err("write"));
            }
            bytes = &bytes[n as usize..];
        }
        Ok(())
    }

    /// The file's size in bytes.
    pub fn len(&self) -> Result<u64> {
        let mut st: libc::stat = unsafe { core::mem::zeroed() };
        if unsafe { libc::fstat(self.fd, &mut st) } != 0 {
            return Err(err("fstat"));
        }
        Ok(st.st_size as u64)
    }

    /// Whether the file has no bytes in it.
    ///
    /// A `Result`, like `len`, because the question costs an `fstat` and a caller that cannot
    /// stat the file does not get a `false` that looks like an answer.
    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.len()? == 0)
    }
}

// `write!` on a `File`, so a caller that was formatting into `std::io::Write` keeps doing so.
//
// `core::fmt::Write` is the only writing trait `core` has, and it takes `&str` rather than
// bytes - which is exactly right here, because `write!` produces text. The `fmt::Error` it
// returns carries nothing, so a failed write is reported as "it failed"; every caller in this
// compiler writes `_ = write!(..)` and discards it anyway, these being ICE notes appended to a
// file that already exists because the compilation is going down.
impl fmt::Write for File {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("File").field(&self.fd).finish()
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd) };
    }
}

/// Set or clear `FD_CLOEXEC` on `fd`.
pub fn set_cloexec(fd: i32, on: bool) -> core::result::Result<(), Errno> {
    #[cfg(target_os = "windows")]
    {
        let h = unsafe { libc::_get_osfhandle(fd) } as libc::win32::HANDLE;
        if h == libc::win32::INVALID_HANDLE_VALUE || h.is_null() {
            return Err(Errno(libc::EBADF));
        }
        let flags = if on { 0 } else { libc::win32::HANDLE_FLAG_INHERIT };
        let ok = unsafe {
            libc::win32::SetHandleInformation(h, libc::win32::HANDLE_FLAG_INHERIT, flags)
        };
        if ok == 0 {
            return Err(Errno(libc::win32_err_to_errno(unsafe {
                libc::win32::GetLastError()
            })));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let flags = crate::checked(unsafe { libc::fcntl2(fd, libc::F_GETFD) })?;
        let next = if on { flags | libc::FD_CLOEXEC } else { flags & !libc::FD_CLOEXEC };
        crate::checked(unsafe { libc::fcntl3(fd, libc::F_SETFD, next) }).map(|_| ())
    }
}

/// Set or clear `O_NONBLOCK` on `fd`.
pub fn set_nonblocking(fd: i32, on: bool) -> core::result::Result<(), Errno> {
    #[cfg(target_os = "windows")]
    {
        let _ = (fd, on);
        Err(Errno(libc::ENOSYS))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let flags = crate::checked(unsafe { libc::fcntl2(fd, libc::F_GETFL) })?;
        let next = if on { flags | libc::O_NONBLOCK } else { flags & !libc::O_NONBLOCK };
        crate::checked(unsafe { libc::fcntl3(fd, libc::F_SETFL, next) }).map(|_| ())
    }
}

/// Duplicate `fd` to the lowest available descriptor `>= min_fd` with `FD_CLOEXEC` set.
pub fn dup_cloexec(fd: i32, min_fd: i32) -> core::result::Result<i32, Errno> {
    #[cfg(target_os = "windows")]
    {
        if min_fd < 0 {
            return Err(Errno(libc::EINVAL));
        }
        // UCRT has no F_DUPFD_CLOEXEC. Keep lower slots occupied until
        // we reach the requested floor, then release every temporary fd.
        let mut lower = alloc::vec::Vec::new();
        let result = loop {
            let duped = match crate::checked(unsafe { libc::dup(fd) }) {
                Ok(fd) => fd,
                Err(error) => break Err(error),
            };
            if let Err(error) = set_cloexec(duped, true) {
                unsafe { libc::close(duped) };
                break Err(error);
            }
            if duped >= min_fd {
                break Ok(duped);
            }
            lower.push(duped);
        };
        for temp in lower {
            unsafe { libc::close(temp) };
        }
        result
    }
    #[cfg(not(target_os = "windows"))]
    crate::checked(unsafe { libc::fcntl3(fd, libc::F_DUPFD_CLOEXEC, min_fd) })
}

/// Acquire an exclusive advisory lock on `fd`.
pub fn flock_exclusive(fd: i32, nonblocking: bool) -> core::result::Result<(), Errno> {
    #[cfg(target_os = "windows")]
    {
        let h = unsafe { libc::_get_osfhandle(fd) } as libc::win32::HANDLE;
        if h == libc::win32::INVALID_HANDLE_VALUE || h.is_null() {
            return Err(Errno(libc::EBADF));
        }
        let mut flags = libc::win32::LOCKFILE_EXCLUSIVE_LOCK;
        if nonblocking {
            flags |= libc::win32::LOCKFILE_FAIL_IMMEDIATELY;
        }
        let mut ov: libc::win32::OVERLAPPED = unsafe { core::mem::zeroed() };
        if unsafe { libc::win32::LockFileEx(h, flags, 0, u32::MAX, u32::MAX, &mut ov) } == 0 {
            return Err(Errno(libc::win32_err_to_errno(unsafe {
                libc::win32::GetLastError()
            })));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let op = if nonblocking { libc::LOCK_EX | libc::LOCK_NB } else { libc::LOCK_EX };
        crate::checked(unsafe { libc::flock(fd, op) }).map(|_| ())
    }
}

/// Acquire a shared advisory lock on `fd`.
pub fn flock_shared(fd: i32, nonblocking: bool) -> core::result::Result<(), Errno> {
    #[cfg(target_os = "windows")]
    {
        let h = unsafe { libc::_get_osfhandle(fd) } as libc::win32::HANDLE;
        if h == libc::win32::INVALID_HANDLE_VALUE || h.is_null() {
            return Err(Errno(libc::EBADF));
        }
        let flags = if nonblocking { libc::win32::LOCKFILE_FAIL_IMMEDIATELY } else { 0 };
        let mut ov: libc::win32::OVERLAPPED = unsafe { core::mem::zeroed() };
        if unsafe { libc::win32::LockFileEx(h, flags, 0, u32::MAX, u32::MAX, &mut ov) } == 0 {
            return Err(Errno(libc::win32_err_to_errno(unsafe {
                libc::win32::GetLastError()
            })));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let op = if nonblocking { libc::LOCK_SH | libc::LOCK_NB } else { libc::LOCK_SH };
        crate::checked(unsafe { libc::flock(fd, op) }).map(|_| ())
    }
}

/// Release an advisory lock on `fd`.
pub fn flock_unlock(fd: i32) -> core::result::Result<(), Errno> {
    #[cfg(target_os = "windows")]
    {
        let h = unsafe { libc::_get_osfhandle(fd) } as libc::win32::HANDLE;
        if h == libc::win32::INVALID_HANDLE_VALUE || h.is_null() {
            return Err(Errno(libc::EBADF));
        }
        let mut ov: libc::win32::OVERLAPPED = unsafe { core::mem::zeroed() };
        if unsafe { libc::win32::UnlockFileEx(h, 0, u32::MAX, u32::MAX, &mut ov) } == 0 {
            return Err(Errno(libc::win32_err_to_errno(unsafe {
                libc::win32::GetLastError()
            })));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        const LOCK_UN: i32 = 8;
        crate::checked(unsafe { libc::flock(fd, LOCK_UN) }).map(|_| ())
    }
}

/// Set permissions on `fd` via `fchmod(2)`.
pub fn fchmod(fd: i32, mode: u32) -> core::result::Result<(), Errno> {
    crate::checked(unsafe { libc::fchmod(fd, mode as libc::mode_t) }).map(|_| ())
}

/// Flush modified data and metadata for `fd` via `fsync(2)`.
pub fn fsync(fd: i32) -> core::result::Result<(), Errno> {
    crate::checked(unsafe { libc::fsync(fd) }).map(|_| ())
}

/// Perform a raw `ioctl` request on `fd` with pointer/scalar argument `arg`.
pub fn ioctl_ptr(fd: i32, request: u64, arg: usize) -> core::result::Result<usize, Errno> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { ::libc_rs::io::ioctl_raw(fd, request, arg) }.map_err(|e| Errno(e.0))
    }
    #[cfg(target_os = "windows")]
    {
        let _ = (fd, request, arg);
        Err(Errno(libc::ENOSYS))
    }
    #[cfg(not(any(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")), target_os = "windows")))]
    {
        crate::checked(unsafe { libc::ioctl_ptr(fd, request, arg) }).map(|v| v as usize)
    }
}

/// Read a whole file.
pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    let mut f = File::open(path)?;
    // Size the buffer up front where we can: the common case is one `read` and no realloc.
    let hint = f.len().unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(hint);
    f.read_to_end(&mut out)?;
    Ok(out)
}

/// Read a whole file as UTF-8.
pub fn read_to_string(path: impl AsRef<Path>) -> Result<String> {
    let bytes = read(path)?;
    if core::str::from_utf8(&bytes).is_err() {
        return Err(Error::from_errno(Errno(libc::EILSEQ), "not utf-8"));
    }
    Ok(unsafe { String::from_utf8_unchecked(bytes) })
}

/// Write a whole file, replacing it. The contents are anything that is bytes - a `String` as well
/// as a slice - which is what `std::fs::write` takes.
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
    File::create(path)?.write_all(bytes.as_ref())
}

/// Whether a name exists.
pub fn exists(path: impl AsRef<Path>) -> bool {
    metadata(path).is_ok()
}

/// What `stat(2)` says about a name.
pub struct Metadata {
    st: libc::stat,
}

impl Metadata {
    /// Size in bytes.
    pub fn len(&self) -> u64 {
        self.st.st_size as u64
    }

    /// Whether the file has no bytes in it.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether it is a directory.
    pub fn is_dir(&self) -> bool {
        self.st.st_mode & libc::S_IFMT == libc::S_IFDIR
    }

    /// Whether it is a regular file.
    pub fn is_file(&self) -> bool {
        self.st.st_mode & libc::S_IFMT == libc::S_IFREG
    }

    /// Whether it is a symbolic link.
    pub fn is_symlink(&self) -> bool {
        self.st.st_mode & libc::S_IFMT == libc::S_IFLNK
    }

    /// The permission bits.
    ///
    /// The raw mode, not a `Permissions` type. The one caller checks whether the output file is
    /// writable, which is a bit test.
    // `mode_t` is `u16` on Apple and `u32` on Linux, so the cast is needed on one and redundant
    // on the other.
    #[allow(clippy::unnecessary_cast)]
    pub fn mode(&self) -> u32 {
        self.st.st_mode as u32
    }

    /// Whether the file is read-only to this process.
    pub fn readonly(&self) -> bool {
        // The owner-write bit, which is what `std::fs::Permissions::readonly` reports on Unix.
        self.st.st_mode & 0o200 == 0
    }

    /// Modification time, as whole seconds since the epoch.
    ///
    /// Seconds, not a `SystemTime`: every caller here compares two of these for staleness, and
    /// carrying a calendar type to answer "is this newer" is the generality this crate avoids.
    pub fn modified_secs(&self) -> i64 {
        // `time_t` is already `i64` on every target this crate supports. A 32-bit port gets a
        // type error here rather than a silent narrowing, which is the right way to find out.
        self.st.st_mtime
    }

    /// Raw Unix `stat(2)` fields exposed for `std::os::unix::fs::MetadataExt`.
    #[allow(clippy::unnecessary_cast)]
    pub fn dev(&self) -> u64 {
        self.st.st_dev as u64
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn ino(&self) -> u64 {
        self.st.st_ino as u64
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn nlink(&self) -> u64 {
        self.st.st_nlink as u64
    }
    pub fn uid(&self) -> u32 {
        self.st.st_uid
    }
    pub fn gid(&self) -> u32 {
        self.st.st_gid
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn rdev(&self) -> u64 {
        self.st.st_rdev as u64
    }
    pub fn size(&self) -> u64 {
        self.st.st_size as u64
    }
    pub fn atime(&self) -> i64 {
        self.st.st_atime
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn atime_nsec(&self) -> i64 {
        self.st.st_atime_nsec as i64
    }
    pub fn mtime(&self) -> i64 {
        self.st.st_mtime
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn mtime_nsec(&self) -> i64 {
        self.st.st_mtime_nsec as i64
    }
    pub fn ctime(&self) -> i64 {
        self.st.st_ctime
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn ctime_nsec(&self) -> i64 {
        self.st.st_ctime_nsec as i64
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn blksize(&self) -> u64 {
        self.st.st_blksize as u64
    }
    #[allow(clippy::unnecessary_cast)]
    pub fn blocks(&self) -> u64 {
        self.st.st_blocks as u64
    }
}

/// `stat(2)`.
pub fn metadata(path: impl AsRef<Path>) -> Result<Metadata> {
    let c = path.as_ref().as_c();
    let mut st: libc::stat = unsafe { core::mem::zeroed() };
    if unsafe { libc::stat(c.as_ptr().cast(), &mut st) } != 0 {
        return Err(err("stat"));
    }
    Ok(Metadata { st })
}

/// `lstat(2)`: what the **name** is, rather than what it points at.
///
/// The difference is the whole of the hazard in a recursive delete. A symlink to a directory
/// answers `is_dir` under `stat` and is not one, so a walker that descended into it would leave
/// the tree it was given and delete somewhere else.
pub fn symlink_metadata(path: impl AsRef<Path>) -> Result<Metadata> {
    let c = path.as_ref().as_c();
    let mut st: libc::stat = unsafe { core::mem::zeroed() };
    if unsafe { libc::lstat(c.as_ptr().cast(), &mut st) } != 0 {
        return Err(err("lstat"));
    }
    Ok(Metadata { st })
}

/// Set permissions on a path via `chmod(2)`.
pub fn set_permissions(path: impl AsRef<Path>, mode: u32) -> Result<()> {
    let c = path.as_ref().as_c();
    if unsafe { libc::chmod(c.as_ptr().cast(), mode as libc::mode_t) } != 0 {
        return Err(Error::from_errno(Errno::current(), "chmod"));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn zero_path_buf() -> Vec<u8> {
    let len = libc::PATH_MAX as usize;
    let mut buf = Vec::with_capacity(len);
    let mut i = 0;
    while i < len {
        buf.push(0);
        i += 1;
    }
    buf
}

#[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
fn resolve_canonical(path: &Path) -> Result<crate::path::PathBuf> {
    use crate::path::Component;
    let mut cur = if path.is_absolute() {
        Vec::from(&b"/"[..])
    } else {
        file_current_dir().ok_or_else(Error::no_cwd)?
    };
    let mut pending: Vec<Vec<u8>> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::RootDir | Component::CurDir => {}
            Component::ParentDir => pending.push(b"..".to_vec()),
            Component::Normal(s) => pending.push(s.to_vec()),
        }
    }
    pending.reverse();
    let mut hops = 0usize;
    while let Some(part) = pending.pop() {
        if crate::path::bytes_equal(&part, b".") || part.is_empty() {
            continue;
        }
        if crate::path::bytes_equal(&part, b"..") {
            let p = crate::path::Path::new(&cur);
            cur = match p.parent() {
                Some(parent) if !parent.as_bytes().is_empty() => parent.as_bytes().to_vec(),
                _ => b"/".to_vec(),
            };
            continue;
        }
        if cur.len() > 1 || (cur.len() == 1 && cur[0] != b'/') {
            cur.push(b'/');
        }
        cur.extend_from_slice(&part);
        let st =
            ::libc_rs::fs::lstat(&cur).map_err(|e| Error::from_errno(Errno(e.0), "realpath"))?;
        if (st.st_mode & libc::S_IFMT) == libc::S_IFLNK {
            hops += 1;
            if hops > 40 {
                return Err(Error::from_errno(Errno(libc::ELOOP), "realpath"));
            }
            let mut lbuf = [0u8; 4096];
            let target = ::libc_rs::fs::readlink(&cur, &mut lbuf)
                .map_err(|e| Error::from_errno(Errno(e.0), "realpath"))?;
            let target_path = crate::path::Path::new(target);
            if target_path.is_absolute() {
                cur.clear();
                cur.push(b'/');
            } else {
                let p = crate::path::Path::new(&cur);
                cur = match p.parent() {
                    Some(parent) if !parent.as_bytes().is_empty() => parent.as_bytes().to_vec(),
                    _ => b"/".to_vec(),
                };
            }
            let mut target_parts: Vec<Vec<u8>> = Vec::new();
            for comp in target_path.components() {
                match comp {
                    Component::RootDir | Component::CurDir => {}
                    Component::ParentDir => target_parts.push(b"..".to_vec()),
                    Component::Normal(s) => target_parts.push(s.to_vec()),
                }
            }
            while let Some(tp) = target_parts.pop() {
                pending.push(tp);
            }
        }
    }
    let _ = ::libc_rs::fs::stat(&cur).map_err(|e| Error::from_errno(Errno(e.0), "realpath"))?;
    Ok(crate::path::PathBuf::from_bytes(cur))
}

/// Resolve a path to an absolute one with symlinks followed.
pub fn canonicalize(path: impl AsRef<Path>) -> Result<crate::path::PathBuf> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        resolve_canonical(path.as_ref())
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        let _ = path;
        Err(Error::from_errno(Errno(libc::ENOSYS), "realpath"))
    }
    #[cfg(target_os = "windows")]
    {
        let _ = metadata(path.as_ref())?;
        let s = path.as_ref().to_str().ok_or_else(|| Error::from_errno(Errno(libc::EINVAL), "canonicalize"))?;
        let w = libc::str_to_wide_nul(s);
        let needed = unsafe {
            libc::win32::GetFullPathNameW(w.as_ptr(), 0, core::ptr::null_mut(), core::ptr::null_mut())
        };
        if needed == 0 {
            let e = libc::win32_err_to_errno(unsafe { libc::win32::GetLastError() });
            return Err(Error::from_errno(Errno(e), "GetFullPathNameW"));
        }
        let mut buf = alloc::vec![0u16; needed as usize];
        let got = unsafe {
            libc::win32::GetFullPathNameW(
                w.as_ptr(),
                needed,
                buf.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        if got == 0 || got as usize >= buf.len() {
            let e = libc::win32_err_to_errno(unsafe { libc::win32::GetLastError() });
            return Err(Error::from_errno(Errno(e), "GetFullPathNameW"));
        }
        let mut utf8 = libc::wide_to_utf8(&buf[..got as usize]);
        for b in &mut utf8 {
            if *b == b'\\' {
                *b = b'/';
            }
        }
        Ok(crate::path::PathBuf::from_bytes(utf8))
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        extern "C" {
            fn realpath(
                file_name: *const libc::c_char,
                resolved_name: *mut libc::c_char,
            ) -> *mut libc::c_char;
        }
        let c = path.as_ref().as_c();
        // PATH_MAX is the contract of `realpath` with a null second argument on the platforms this
        // targets; the allocation is sized to it rather than guessed.
        let mut buf = zero_path_buf();
        let p = unsafe { realpath(c.as_ptr().cast(), buf.as_mut_ptr().cast()) };
        if p.is_null() {
            return Err(err("realpath"));
        }
        let out = unsafe { file_cstr_to_vec(p) };
        Ok(crate::path::PathBuf::from_bytes(out))
    }
}

/// Create a directory, succeeding if it is already there.
pub fn create_dir_all(path: impl AsRef<Path>) -> Result<()> {
    let p = path.as_ref();
    #[cfg(target_os = "windows")]
    {
        let mut norm = Vec::with_capacity(p.as_bytes().len());
        for &b in p.as_bytes() {
            norm.push(if b == b'\\' { b'/' } else { b });
        }
        let mut at = Vec::new();
        let mut idx = 0usize;
        if norm.len() >= 2 && norm[0].is_ascii_alphabetic() && norm[1] == b':' {
            at.push(norm[0]);
            at.push(b':');
            idx = 2;
            if idx < norm.len() && norm[idx] == b'/' {
                at.push(b'/');
                idx += 1;
            }
        } else if norm.first() == Some(&b'/') {
            at.push(b'/');
            idx = 1;
        }
        for part in norm[idx..].split(|&b| b == b'/') {
            if part.is_empty() {
                continue;
            }
            if !at.is_empty() && at.last() != Some(&b'/') {
                at.push(b'/');
            }
            at.extend_from_slice(part);
            let mut c = at.clone();
            c.push(0);
            if unsafe { libc::mkdir(c.as_ptr().cast(), 0o755) } != 0 {
                let e = Errno::current();
                if e.0 != libc::EEXIST {
                    return Err(Error::from_errno(e, "mkdir"));
                }
            }
        }
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    {
        // Walk down from the root creating each prefix. `mkdir -p` semantics, and the reason this
        // is not one `mkdir` call.
        let mut at = Vec::new();
        if p.is_absolute() {
            at.push(b'/');
        }
        for part in p.parts() {
            if at.len() > 1 || (at.len() == 1 && at[0] != b'/') {
                at.push(b'/');
            }
            at.extend_from_slice(part);
            let mut c = at.clone();
            c.push(0);
            if unsafe { libc::mkdir(c.as_ptr().cast(), 0o755) } != 0 {
                let e = Errno::current();
                if e.0 != libc::EEXIST {
                    return Err(Error::from_errno(e, "mkdir"));
                }
            }
        }
        Ok(())
    }
}

/// Remove a file.
pub fn remove_file(path: impl AsRef<Path>) -> Result<()> {
    let c = path.as_ref().as_c();
    if unsafe { libc::unlink(c.as_ptr().cast()) } != 0 {
        return Err(Error::from_errno(Errno::current(), "unlink"));
    }
    Ok(())
}

/// Create a hard link.
pub fn hard_link(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        let f = from.as_ref().to_str().ok_or_else(|| Error::from_errno(Errno(libc::EINVAL), "link"))?;
        let t = to.as_ref().to_str().ok_or_else(|| Error::from_errno(Errno(libc::EINVAL), "link"))?;
        let wf = libc::str_to_wide_nul(f);
        let wt = libc::str_to_wide_nul(t);
        if unsafe { libc::win32::CreateHardLinkW(wt.as_ptr(), wf.as_ptr(), core::ptr::null_mut()) } == 0 {
            let e = libc::win32_err_to_errno(unsafe { libc::win32::GetLastError() });
            return Err(Error::from_errno(Errno(e), "CreateHardLinkW"));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let a = from.as_ref().as_c();
        let b = to.as_ref().as_c();
        if unsafe { libc::link(a.as_ptr().cast(), b.as_ptr().cast()) } != 0 {
            return Err(err("link"));
        }
        Ok(())
    }
}

/// Whether an error was "the destination is already there".
pub fn is_already_exists(e: &Error) -> bool {
    e.errno().0 == libc::EEXIST
}

/// Copy a file's contents, creating or truncating the destination.
///
/// Contents only: this does not carry permissions, times or extended attributes, because the one
/// caller is falling back from a failed hard link and wants the bytes.
pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<u64> {
    let bytes = read(from)?;
    let n = bytes.len() as u64;
    write(to, &bytes)?;
    Ok(n)
}

#[cfg(not(target_os = "windows"))]
unsafe fn file_cstr_to_vec(p: *const libc::c_char) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0isize;
    while unsafe { *p.offset(i) } != 0 {
        out.push(unsafe { *p.offset(i) } as u8);
        i += 1;
    }
    out
}

fn file_current_dir() -> Option<Vec<u8>> {
    #[cfg(target_os = "windows")]
    {
        crate::env::current_dir()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut buf = zero_path_buf();
        let p = unsafe { libc::getcwd(buf.as_mut_ptr().cast(), buf.len()) };
        if p.is_null() {
            return None;
        }
        Some(unsafe { file_cstr_to_vec(p) })
    }
}

fn file_temp_dir() -> Vec<u8> {
    #[cfg(any(target_os = "none", target_os = "uefi", target_os = "windows"))]
    {
        crate::env::temp_dir()
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        let p = unsafe { libc::getenv(c"TMPDIR".as_ptr()) };
        if p.is_null() {
            return b"/tmp".to_vec();
        }
        let v = unsafe { file_cstr_to_vec(p) };
        if v.is_empty() {
            b"/tmp".to_vec()
        } else {
            v
        }
    }
}

/// Make a path absolute without touching the filesystem.
///
/// Unlike [`canonicalize`], this does not resolve symlinks and does not require the path to
/// exist - it prepends the working directory to a relative path and otherwise leaves it alone.
/// `.` and `..` are left in place for the same reason [`crate::path::Path::parts`] does not
/// resolve them: doing so without following symlinks gives a different file.
pub fn absolute(path: impl AsRef<Path>) -> Result<crate::path::PathBuf> {
    let p = path.as_ref();
    if p.is_absolute() {
        return Ok(p.to_path_buf());
    }
    let cwd = file_current_dir().ok_or(Error::from_errno(Errno::current(), "getcwd"))?;
    let mut out = crate::path::PathBuf::from_bytes(cwd);
    out.push(p);
    Ok(out)
}

/// A directory that removes itself and its contents when dropped.
///
/// The name is `<prefix><pid>-<counter><suffix>` under [`crate::env::temp_dir`]. That is not
/// cryptographically unguessable the way `mkdtemp` is; it does not need to be, because the one
/// caller creates a scratch directory for its own compiler output and never puts a secret in it.
/// `O_EXCL` on the create is what makes a collision an error rather than a silent share.
#[derive(Debug)]
pub struct TempDir {
    path: crate::path::PathBuf,
}

impl TempDir {
    /// Create one under the system temporary directory.
    pub fn new(prefix: &str, suffix: &str) -> Result<TempDir> {
        TempDir::new_in(crate::path::Path::new(&file_temp_dir()), prefix, suffix)
    }

    fn push_u64_dec(out: &mut String, mut n: u64) {
        let mut buf = [0u8; 20];
        let mut i = buf.len();
        if n == 0 {
            i -= 1;
            buf[i] = b'0';
        }
        while n > 0 {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
        if let Ok(s) = core::str::from_utf8(&buf[i..]) {
            out.push_str(s);
        }
    }

    fn try_mkdir_temp(
        base: &Path,
        prefix: &str,
        suffix: &str,
        n: u64,
        created: &mut crate::path::PathBuf,
    ) -> i32 {
        let pid = unsafe { libc::getpid() as u32 };
        let mut name = String::new();
        name.push_str(prefix);
        Self::push_u64_dec(&mut name, pid as u64);
        name.push_str("-");
        Self::push_u64_dec(&mut name, n);
        name.push_str(suffix);
        let at = base.join(name.as_str());
        let c = at.as_c();
        if unsafe { libc::mkdir(c.as_ptr().cast(), 0o700) } == 0 {
            *created = at;
            return 0;
        }
        Errno::current().0
    }

    /// Create one under a directory of the caller's choosing.
    ///
    /// Not a convenience: `rustc_metadata` puts its scratch directory beside the output file, so
    /// that moving the finished metadata into place is a rename within one filesystem rather
    /// than a copy across two.
    pub fn new_in(dir: &Path, prefix: &str, suffix: &str) -> Result<TempDir> {
        use core::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let base = dir.to_path_buf();
        let mut created = crate::path::PathBuf::new();
        let mut last_errno: i32 = libc::EEXIST;
        let mut succeeded = false;
        let mut attempt = 0usize;
        while attempt < 64 {
            if !succeeded && last_errno == libc::EEXIST {
                let n = COUNTER.fetch_add(1, Ordering::Relaxed);
                let code = Self::try_mkdir_temp(base.as_path(), prefix, suffix, n, &mut created);
                if code == 0 {
                    succeeded = true;
                } else {
                    last_errno = code;
                }
            }
            attempt += 1;
        }
        if succeeded {
            Ok(TempDir { path: created })
        } else if last_errno != libc::EEXIST {
            Err(Error::from_errno(Errno(last_errno), "mkdir"))
        } else {
            Err(Error::from_errno(Errno(libc::EEXIST), "tempdir"))
        }
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        self.path.as_path()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        remove_dir_all(self.path.as_path());
    }
}

#[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
unsafe fn step_remove_dir(dir: *mut libc::DIR, path: &Path) -> bool {
    let ent = unsafe { libc::readdir(dir) };
    if ent.is_null() {
        return false;
    }
    let name_ptr = unsafe { (*ent).d_name.as_ptr() };
    let name = unsafe { file_cstr_to_vec(name_ptr) };
    if (name.len() == 1 && name[0] == b'.')
        || (name.len() == 2 && name[0] == b'.' && name[1] == b'.')
    {
        return true;
    }
    let child = path.join(&name[..]);
    // Recurse into directories, unlink everything else. `lstat`, not `stat`: a symlink to a
    // directory must be removed, not descended into.
    let cc = child.as_c();
    let mut st: libc::stat = unsafe { core::mem::zeroed() };
    if unsafe { libc::lstat(cc.as_ptr().cast(), &mut st) } == 0
        && st.st_mode & libc::S_IFMT == libc::S_IFDIR
    {
        remove_dir_all(child.as_path());
    } else {
        unsafe { libc::unlink(cc.as_ptr().cast()) };
    }
    true
}

/// Remove a directory and everything under it, ignoring failures.
///
/// Ignoring them is deliberate: the caller is a `Drop`, which cannot report, and a scratch
/// directory that outlives the process is a wasted inode rather than a correctness problem.
pub fn remove_dir_all(path: &Path) {
    #[cfg(any(target_os = "none", target_os = "uefi", target_os = "windows"))]
    {
        let _ = crate::fs::remove_dir_all(path);
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        let c = path.as_c();
        let dir = unsafe { libc::opendir(c.as_ptr().cast()) };
        if dir.is_null() {
            return;
        }
        loop {
            if !unsafe { step_remove_dir(dir, path) } {
                break;
            }
        }
        unsafe { libc::closedir(dir) };
        unsafe { libc::rmdir(c.as_ptr().cast()) };
    }
}

/// The names in a directory, excluding `.` and `..`.
///
/// Returns the whole listing rather than a lazy iterator. `std::fs::read_dir` is lazy because a
/// directory can be enormous and each entry can be a syscall; here the one caller collects the
/// listing immediately to sort it, so laziness would buy an iterator type and no work saved.
pub fn read_dir(path: impl AsRef<Path>) -> Result<Vec<crate::path::PathBuf>> {
    #[cfg(any(target_os = "none", target_os = "uefi", target_os = "windows"))]
    {
        crate::fs::read_dir(path)
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        let dir_path = path.as_ref();
        let c = dir_path.as_c();
        let dir = unsafe { libc::opendir(c.as_ptr().cast()) };
        if dir.is_null() {
            return Err(err("opendir"));
        }
        let mut out = Vec::new();
        loop {
            // `readdir` returns NULL both at end-of-directory and on error, distinguished by errno.
            // The distinction is not made here: a truncated listing and a complete one are treated
            // alike, which matches what the caller does with a directory it cannot read at all.
            let ent = unsafe { libc::readdir(dir) };
            if ent.is_null() {
                break;
            }
            let name_ptr = unsafe { (*ent).d_name.as_ptr() };
            let mut name = Vec::new();
            let mut i = 0isize;
            loop {
                let b = unsafe { *name_ptr.offset(i) } as u8;
                if b == 0 {
                    break;
                }
                name.push(b);
                i += 1;
            }
            if (name.len() == 1 && name[0] == b'.')
                || (name.len() == 2 && name[0] == b'.' && name[1] == b'.')
            {
                continue;
            }
            out.push(dir_path.join(&name[..]));
        }
        unsafe { libc::closedir(dir) };
        Ok(out)
    }
}

/// Where a symbolic link points.
pub fn read_link(path: impl AsRef<Path>) -> Result<crate::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let _ = path;
        Err(Error::from_errno(Errno(libc::ENOSYS), "readlink"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let c = path.as_ref().as_c();
        let mut buf = zero_path_buf();
        let n = unsafe { libc::readlink(c.as_ptr().cast(), buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 {
            return Err(err("readlink"));
        }
        buf.truncate(n as usize);
        Ok(crate::path::PathBuf::from_bytes(buf))
    }
}

/// Rename a file, replacing the destination.
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    let a = from.as_ref().as_c();
    let b = to.as_ref().as_c();
    if unsafe { libc::rename(a.as_ptr().cast(), b.as_ptr().cast()) } != 0 {
        return Err(err("rename"));
    }
    Ok(())
}

/// Standard output, as a writer.
///
/// Not a locked handle: `std::io::stdout()` returns one because `println!` and a direct write can
/// interleave, and a global lock keeps a line whole. Everything here writes one formatted buffer
/// per call, and a single `write(2)` to a pipe under `PIPE_BUF` is already atomic.
pub fn stdout() -> Stream {
    Stream { fd: 1 }
}

/// Standard error, as a writer.
pub fn stderr() -> Stream {
    Stream { fd: 2 }
}

/// A borrowed standard stream.
pub struct Stream {
    fd: i32,
}

impl Stream {
    fn write_fd_raw(fd: i32, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let n = unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) };
            if n <= 0 {
                if n < 0 && crate::Errno::current().0 == libc::EINTR {
                    continue;
                }
                return;
            }
            bytes = &bytes[n as usize..];
        }
    }

    /// Write all of `bytes`.
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<()> {
        Self::write_fd_raw(self.fd, bytes);
        Ok(())
    }

    /// A no-op: nothing here buffers.
    pub fn flush(&mut self) -> Result<()> {
        Ok(())
    }

    /// Whether this stream is a terminal.
    pub fn is_terminal(&self) -> bool {
        unsafe { libc::isatty(self.fd) == 1 }
    }
}

impl fmt::Write for Stream {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        Self::write_fd_raw(self.fd, s.as_bytes());
        Ok(())
    }
}

/// Standard input.
pub fn stdin() -> Stdin {
    Stdin { buf: Vec::new(), at: 0, eof: false }
}

/// A line reader over file descriptor 0.
///
/// `ekors` is a line protocol on both of its faces - the interactive prompt and the MCP
/// transport - so this reads lines and nothing else. It buffers, because reading a line one
/// `read(2)` per byte off a pipe is what `BufRead` existed to avoid.
pub struct Stdin {
    buf: Vec<u8>,
    at: usize,
    eof: bool,
}

impl Stdin {
    #[inline(never)]
    fn find_newline(buf: &Vec<u8>, start: usize) -> usize {
        let bytes = buf.as_slice();
        let len = bytes.len();
        let mut found = len;
        let mut index = start;
        while index < len {
            if found == len && bytes[index] == b'\n' {
                found = index;
            }
            index += 1;
        }
        found
    }

    fn compact_consumed(&mut self) {
        if self.at > 0 {
            let remaining = self.buf.len() - self.at;
            let mut index = 0;
            while index < remaining {
                self.buf[index] = self.buf[self.at + index];
                index += 1;
            }
            self.buf.truncate(remaining);
            self.at = 0;
        }
    }

    fn step_read_line(&mut self) -> i32 {
        let nl = Self::find_newline(&self.buf, self.at);
        if nl < self.buf.len() {
            return 1;
        }
        if self.eof {
            return 0;
        }
        self.compact_consumed();
        let mut chunk = [0u8; 8192];
        let n = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 {
            if Errno::current().0 == libc::EINTR {
                return 2;
            }
            return -1;
        }
        if n == 0 {
            self.eof = true;
            return 2;
        }
        self.buf.extend_from_slice(&chunk[..n as usize]);
        2
    }

    #[inline(never)]
    fn slice_to_string_lossy(buf: &Vec<u8>, start: usize, end: usize) -> String {
        let bytes = unsafe { core::slice::from_raw_parts(buf.as_ptr().add(start), end - start) };
        let mut out = String::new();
        out.push_str(core::str::from_utf8(bytes).unwrap_or("\u{fffd}"));
        out
    }

    fn take_buffered_line(&mut self) -> Option<String> {
        let len = self.buf.len();
        let start = self.at;
        if start >= len {
            return None;
        }
        let nl = Self::find_newline(&self.buf, start);
        let end = if nl < len {
            self.at = nl + 1;
            nl
        } else {
            self.at = len;
            len
        };
        Some(Self::slice_to_string_lossy(&self.buf, start, end))
    }

    /// The next line, without its newline. `None` at end of input.
    pub fn read_line(&mut self) -> Result<Option<String>> {
        let status = loop {
            let s = self.step_read_line();
            if s != 2 {
                break s;
            }
        };
        if status < 0 {
            return Err(err("read"));
        }
        Ok(self.take_buffered_line())
    }

    /// The lines, as an iterator.
    pub fn lines(self) -> Lines {
        Lines { inner: self }
    }
}

/// The iterator returned by [`Stdin::lines`].
pub struct Lines {
    inner: Stdin,
}

impl Iterator for Lines {
    type Item = Result<String>;
    fn next(&mut self) -> Option<Result<String>> {
        self.inner.read_line().transpose()
    }
}

/// Accumulates writes and sends them in one go.
///
/// `std::io::BufWriter` exists because a `write(2)` per formatting call is slow. That is still
/// true here, and `JsonEmitter` formats a diagnostic in many small pieces, so the buffer earns
/// its place. It flushes on drop, as `std`'s does - and like `std`'s, a failure during that drop
/// is not reported, which is why anything that must be durable should call `flush` itself.
pub struct BufWriter<W: fmt::Write> {
    // `Option`, because `Drop` flushes and therefore forbids moving the writer out of the
    // struct. `take` in `into_inner` is how the writer leaves; every other path sees `Some`.
    inner: Option<W>,
    buf: String,
}

impl<W: fmt::Write> BufWriter<W> {
    /// Wrap a writer.
    pub fn new(inner: W) -> BufWriter<W> {
        BufWriter { inner: Some(inner), buf: String::new() }
    }

    /// Push everything buffered into the writer.
    pub fn flush(&mut self) -> fmt::Result {
        if self.buf.is_empty() {
            return Ok(());
        }
        let r = match self.inner.as_mut() {
            Some(w) => w.write_str(&self.buf),
            None => Ok(()),
        };
        self.buf.clear();
        r
    }

    /// Give back the writer, flushing first.
    pub fn into_inner(mut self) -> W {
        let _ = self.flush();
        self.inner.take().expect("the writer is taken exactly once")
    }
}

impl<W: fmt::Write> fmt::Write for BufWriter<W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.buf.push_str(s);
        // 64 KiB before a syscall, which is `std`'s order of magnitude and well past the size of
        // any single diagnostic.
        if self.buf.len() >= 64 * 1024 {
            return self.flush();
        }
        Ok(())
    }
}

impl<W: fmt::Write> Drop for BufWriter<W> {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}
