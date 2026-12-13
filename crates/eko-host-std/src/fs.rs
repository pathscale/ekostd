//! Filesystem operations wrapping `eko::file`, `eko::fs`, and `eko::libc_lite`.

use alloc_crate::string::String;
use alloc_crate::vec::Vec;
use core::fmt;

use eko::libc_lite as libc;

use crate::ffi::OsString;
use crate::io::{self, Error, Read, Seek, SeekFrom, Write};
use crate::path::{Path, PathBuf};

const SEEK_END: libc::c_int = 2;

pub struct File {
    inner: eko::file::File,
}

impl File {
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<File> {
        eko::file::File::open(path.as_ref().as_eko())
            .map(|inner| File { inner })
            .map_err(Error::from_eko)
    }

    pub fn create<P: AsRef<Path>>(path: P) -> io::Result<File> {
        eko::file::File::create(path.as_ref().as_eko())
            .map(|inner| File { inner })
            .map_err(Error::from_eko)
    }

    pub fn create_new<P: AsRef<Path>>(path: P) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
    }

    pub fn try_clone(&self) -> io::Result<File> {
        eko::file::dup_cloexec(self.inner.as_raw_fd(), 0)
            .map(|fd| File { inner: unsafe { eko::file::File::from_raw_fd(fd) } })
            .map_err(Error::from_errno)
    }

    pub fn options() -> OpenOptions {
        OpenOptions::new()
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        self.inner
            .metadata()
            .map(|inner| Metadata { inner })
            .map_err(Error::from_eko)
    }

    pub fn set_permissions(&self, perm: Permissions) -> io::Result<()> {
        if unsafe { libc::fchmod(self.inner.as_raw_fd(), perm.mode as _) } != 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn sync_all(&self) -> io::Result<()> {
        self.inner.sync_all().map_err(Error::from_eko)
    }

    pub fn sync_data(&self) -> io::Result<()> {
        self.inner.sync_all().map_err(Error::from_eko)
    }

    pub fn set_len(&self, size: u64) -> io::Result<()> {
        let rc = unsafe { libc::ftruncate(self.inner.as_raw_fd(), size as i64) };
        if rc != 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn lock(&self) -> io::Result<()> {
        eko::file::flock_exclusive(self.inner.as_raw_fd(), false).map_err(Error::from_errno)
    }

    pub fn lock_shared(&self) -> io::Result<()> {
        eko::file::flock_shared(self.inner.as_raw_fd(), false).map_err(Error::from_errno)
    }

    pub fn try_lock(&self) -> Result<(), TryLockError> {
        match eko::file::flock_exclusive(self.inner.as_raw_fd(), true) {
            Ok(()) => Ok(()),
            Err(e) if e.0 == libc::EWOULDBLOCK || e.0 == libc::EAGAIN => {
                Err(TryLockError::WouldBlock)
            }
            Err(e) => Err(TryLockError::Error(Error::from_errno(e))),
        }
    }

    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        match eko::file::flock_shared(self.inner.as_raw_fd(), true) {
            Ok(()) => Ok(()),
            Err(e) if e.0 == libc::EWOULDBLOCK || e.0 == libc::EAGAIN => {
                Err(TryLockError::WouldBlock)
            }
            Err(e) => Err(TryLockError::Error(Error::from_errno(e))),
        }
    }

    pub fn unlock(&self) -> io::Result<()> {
        eko::file::flock_unlock(self.inner.as_raw_fd()).map_err(Error::from_errno)
    }
}

#[derive(Debug)]
pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}

impl fmt::Display for TryLockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryLockError::WouldBlock => f.write_str("file lock would block"),
            TryLockError::Error(err) => fmt::Display::fmt(err, f),
        }
    }
}

impl core::error::Error for TryLockError {}

impl From<TryLockError> for io::Error {
    fn from(err: TryLockError) -> io::Error {
        match err {
            TryLockError::WouldBlock => io::Error::from(io::ErrorKind::WouldBlock),
            TryLockError::Error(err) => err,
        }
    }
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("File").field(&self.inner.as_raw_fd()).finish()
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf).map_err(Error::from_eko)
    }
}

impl Read for &File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let take = buf.len().min(1 << 30);
        let n = unsafe { libc::read(self.inner.as_raw_fd(), buf.as_mut_ptr().cast(), take) };
        if n < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let take = buf.len().min(1 << 30);
        let n = unsafe { libc::write(self.inner.as_raw_fd(), buf.as_ptr().cast(), take) };
        if n < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for &File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let take = buf.len().min(1 << 30);
        let n = unsafe { libc::write(self.inner.as_raw_fd(), buf.as_ptr().cast(), take) };
        if n < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (offset, whence) = match pos {
            SeekFrom::Start(n) => (n as libc::off_t, libc::SEEK_SET),
            SeekFrom::Current(n) => (n as libc::off_t, libc::SEEK_CUR),
            SeekFrom::End(n) => (n as libc::off_t, SEEK_END),
        };
        let n = unsafe { libc::lseek(self.inner.as_raw_fd(), offset, whence) };
        if n < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(n as u64)
        }
    }
}

#[derive(Clone, Debug)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
    pub(crate) mode: u32,
    pub(crate) custom_flags: i32,
}

impl OpenOptions {
    pub fn new() -> OpenOptions {
        OpenOptions {
            read: false,
            write: false,
            append: false,
            truncate: false,
            create: false,
            create_new: false,
            mode: 0o666,
            custom_flags: 0,
        }
    }

    pub fn read(&mut self, read: bool) -> &mut OpenOptions {
        self.read = read;
        self
    }

    pub fn write(&mut self, write: bool) -> &mut OpenOptions {
        self.write = write;
        self
    }

    pub fn append(&mut self, append: bool) -> &mut OpenOptions {
        self.append = append;
        self
    }

    pub fn truncate(&mut self, truncate: bool) -> &mut OpenOptions {
        self.truncate = truncate;
        self
    }

    pub fn create(&mut self, create: bool) -> &mut OpenOptions {
        self.create = create;
        self
    }

    pub fn create_new(&mut self, create_new: bool) -> &mut OpenOptions {
        self.create_new = create_new;
        self
    }

    pub fn open<P: AsRef<Path>>(&self, path: P) -> io::Result<File> {
        let access = match (self.read, self.write || self.append) {
            (true, false) => libc::O_RDONLY,
            (false, true) => libc::O_WRONLY,
            (true, true) => libc::O_RDWR,
            (false, false) => return Err(Error::from(io::ErrorKind::InvalidInput)),
        };
        let mut flags = access;
        if self.append {
            flags |= libc::O_APPEND;
        }
        if self.truncate {
            flags |= libc::O_TRUNC;
        }
        if self.create_new {
            flags |= libc::O_CREAT | libc::O_EXCL;
        } else if self.create {
            flags |= libc::O_CREAT;
        }
        const O_ACCMODE: i32 = 3;
        flags |= libc::O_CLOEXEC | (self.custom_flags & !O_ACCMODE);
        let c = path.as_ref().as_eko().as_c();
        let fd = unsafe { libc::open3(c.as_ptr().cast(), flags, self.mode as _) };
        if fd < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(File { inner: unsafe { eko::file::File::from_raw_fd(fd) } })
        }
    }
}

impl Default for OpenOptions {
    fn default() -> OpenOptions {
        OpenOptions::new()
    }
}

pub struct Metadata {
    pub(crate) inner: eko::file::Metadata,
}

impl Metadata {
    pub fn is_dir(&self) -> bool {
        self.inner.is_dir()
    }
    pub fn is_file(&self) -> bool {
        self.inner.is_file()
    }
    pub fn is_symlink(&self) -> bool {
        self.inner.is_symlink()
    }
    pub fn len(&self) -> u64 {
        self.inner.len()
    }
    pub fn file_type(&self) -> FileType {
        FileType {
            is_dir: self.inner.is_dir(),
            is_file: self.inner.is_file(),
            is_symlink: self.inner.is_symlink(),
        }
    }
    pub fn permissions(&self) -> Permissions {
        Permissions { mode: self.inner.mode() }
    }
    pub fn modified(&self) -> io::Result<crate::time::SystemTime> {
        Ok(crate::time::SystemTime::from_unix(
            self.inner.mtime(),
            self.inner.mtime_nsec(),
        ))
    }
    pub fn accessed(&self) -> io::Result<crate::time::SystemTime> {
        Ok(crate::time::SystemTime::from_unix(
            self.inner.atime(),
            self.inner.atime_nsec(),
        ))
    }
    pub fn created(&self) -> io::Result<crate::time::SystemTime> {
        Ok(crate::time::SystemTime::from_unix(
            self.inner.ctime(),
            self.inner.ctime_nsec(),
        ))
    }
}

impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Metadata")
            .field("len", &self.len())
            .field("is_dir", &self.is_dir())
            .field("is_file", &self.is_file())
            .finish()
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct FileType {
    is_dir: bool,
    is_file: bool,
    is_symlink: bool,
}

impl FileType {
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }
    pub fn is_file(&self) -> bool {
        self.is_file
    }
    pub fn is_symlink(&self) -> bool {
        self.is_symlink
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Permissions {
    pub(crate) mode: u32,
}

impl Permissions {
    pub fn readonly(&self) -> bool {
        self.mode & 0o200 == 0
    }
    pub fn set_readonly(&mut self, readonly: bool) {
        if readonly {
            self.mode &= !0o222;
        } else {
            self.mode |= 0o200;
        }
    }
}

pub struct DirEntry {
    path: PathBuf,
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn file_name(&self) -> OsString {
        self.path
            .file_name()
            .map(|s| s.to_os_string())
            .unwrap_or_else(OsString::new)
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        symlink_metadata(&self.path)
    }

    pub fn file_type(&self) -> io::Result<FileType> {
        self.metadata().map(|m| m.file_type())
    }
}

impl fmt::Debug for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DirEntry").field(&self.path).finish()
    }
}

pub struct ReadDir {
    entries: alloc_crate::vec::IntoIter<PathBuf>,
}

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;
    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        self.entries.next().map(|path| Ok(DirEntry { path }))
    }
}

pub struct DirBuilder {
    recursive: bool,
    pub(crate) mode: u32,
}

impl DirBuilder {
    pub fn new() -> DirBuilder {
        DirBuilder { recursive: false, mode: 0o777 }
    }
    pub fn recursive(&mut self, recursive: bool) -> &mut Self {
        self.recursive = recursive;
        self
    }
    pub fn create<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        if self.recursive {
            create_dir_all_mode(path.as_ref(), self.mode)
        } else {
            create_dir_mode(path.as_ref(), self.mode)
        }
    }
}

impl Default for DirBuilder {
    fn default() -> DirBuilder {
        DirBuilder::new()
    }
}

pub fn read<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    eko::file::read(path.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String> {
    eko::file::read_to_string(path.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> io::Result<()> {
    eko::file::write(path.as_ref().as_eko(), contents).map_err(Error::from_eko)
}

pub fn create_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    create_dir_mode(path.as_ref(), 0o777)
}

fn create_dir_mode(path: &Path, mode: u32) -> io::Result<()> {
    let c = path.as_eko().as_c();
    if unsafe { libc::mkdir(c.as_ptr().cast(), mode as _) } != 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}

fn create_dir_all_mode(path: &Path, mode: u32) -> io::Result<()> {
    if mode == 0o777 {
        return create_dir_all(path);
    }
    if path.as_os_str().is_empty() || path.is_dir() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        create_dir_all_mode(parent, mode)?;
    }
    match create_dir_mode(path, mode) {
        Err(_) if path.is_dir() => Ok(()),
        r => r,
    }
}

pub fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    eko::file::create_dir_all(path.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()> {
    eko::file::remove_file(path.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn remove_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    eko::fs::rmdir(path.as_ref().as_os_str().as_encoded_bytes()).map_err(Error::from_errno)
}

pub fn remove_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()> {
    let p = path.as_ref();
    let meta = symlink_metadata(p)?;
    if meta.is_dir() && !meta.is_symlink() {
        for entry in read_dir(p)? {
            let entry = entry?;
            let child_path = entry.path();
            if entry.file_type()?.is_dir() {
                remove_dir_all(&child_path)?;
            } else {
                remove_file(&child_path)?;
            }
        }
        remove_dir(p)
    } else {
        remove_file(p)
    }
}

pub fn metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    eko::file::metadata(path.as_ref().as_eko())
        .map(|inner| Metadata { inner })
        .map_err(Error::from_eko)
}

pub fn symlink_metadata<P: AsRef<Path>>(path: P) -> io::Result<Metadata> {
    eko::file::symlink_metadata(path.as_ref().as_eko())
        .map(|inner| Metadata { inner })
        .map_err(Error::from_eko)
}

pub fn read_dir<P: AsRef<Path>>(path: P) -> io::Result<ReadDir> {
    let entries = eko::file::read_dir(path.as_ref().as_eko())
        .map_err(Error::from_eko)?
        .into_iter()
        .map(PathBuf::from_eko)
        .collect::<Vec<_>>();
    Ok(ReadDir { entries: entries.into_iter() })
}

pub fn read_link<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    eko::file::read_link(path.as_ref().as_eko())
        .map(PathBuf::from_eko)
        .map_err(Error::from_eko)
}

pub fn copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<u64> {
    eko::file::copy(from.as_ref().as_eko(), to.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn rename<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> io::Result<()> {
    eko::file::rename(from.as_ref().as_eko(), to.as_ref().as_eko()).map_err(Error::from_eko)
}

pub fn hard_link<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    eko::file::hard_link(original.as_ref().as_eko(), link.as_ref().as_eko())
        .map_err(Error::from_eko)
}

pub fn canonicalize<P: AsRef<Path>>(path: P) -> io::Result<PathBuf> {
    eko::file::canonicalize(path.as_ref().as_eko())
        .map(PathBuf::from_eko)
        .map_err(Error::from_eko)
}

pub fn exists<P: AsRef<Path>>(path: P) -> io::Result<bool> {
    Ok(path.as_ref().exists())
}

pub fn set_permissions<P: AsRef<Path>>(path: P, perm: Permissions) -> io::Result<()> {
    let c = path.as_ref().as_eko().as_c();
    if unsafe { libc::chmod(c.as_ptr().cast(), perm.mode as _) } != 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}

impl crate::os::fd::AsRawFd for File {
    fn as_raw_fd(&self) -> crate::os::fd::RawFd {
        self.inner.as_raw_fd()
    }
}

impl crate::os::fd::IntoRawFd for File {
    fn into_raw_fd(self) -> crate::os::fd::RawFd {
        self.inner.into_raw_fd()
    }
}

impl crate::os::fd::FromRawFd for File {
    unsafe fn from_raw_fd(fd: crate::os::fd::RawFd) -> Self {
        Self { inner: unsafe { eko::file::File::from_raw_fd(fd) } }
    }
}

impl crate::os::fd::AsFd for File {
    fn as_fd(&self) -> crate::os::fd::BorrowedFd<'_> {
        unsafe { crate::os::fd::BorrowedFd::borrow_raw(self.inner.as_raw_fd()) }
    }
}

impl From<File> for crate::os::fd::OwnedFd {
    fn from(file: File) -> crate::os::fd::OwnedFd {
        use crate::os::fd::{FromRawFd, IntoRawFd};
        unsafe { crate::os::fd::OwnedFd::from_raw_fd(file.into_raw_fd()) }
    }
}

impl From<crate::os::fd::OwnedFd> for File {
    fn from(fd: crate::os::fd::OwnedFd) -> File {
        use crate::os::fd::{FromRawFd, IntoRawFd};
        unsafe { File::from_raw_fd(fd.into_raw_fd()) }
    }
}
