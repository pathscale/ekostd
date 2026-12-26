//! Unix host extensions.

pub mod raw {
    pub use core::ffi::{
        c_char, c_double, c_float, c_int, c_long, c_longlong, c_schar, c_short, c_uchar, c_uint,
        c_ulong, c_ulonglong, c_ushort, c_void,
    };
}

pub mod fd {
    use core::fmt;
    use core::marker::PhantomData;
    use eko::libc_lite as libc;

    pub type RawFd = i32;

    pub trait AsRawFd {
        fn as_raw_fd(&self) -> RawFd;
    }

    pub trait IntoRawFd {
        fn into_raw_fd(self) -> RawFd;
    }

    pub trait FromRawFd {
        /// The caller must transfer ownership of a valid, open descriptor.
        unsafe fn from_raw_fd(fd: RawFd) -> Self;
    }

    #[derive(Copy, Clone)]
    #[repr(transparent)]
    pub struct BorrowedFd<'fd> {
        fd: RawFd,
        _phantom: PhantomData<&'fd OwnedFd>,
    }

    #[repr(transparent)]
    pub struct OwnedFd {
        fd: RawFd,
    }

    impl BorrowedFd<'_> {
        #[inline]
        pub unsafe fn borrow_raw(fd: RawFd) -> Self {
            Self { fd, _phantom: PhantomData }
        }

        pub fn try_clone_to_owned(&self) -> crate::io::Result<OwnedFd> {
            eko::file::dup_cloexec(self.fd, 0)
                .map(|fd| OwnedFd { fd })
                .map_err(crate::io::Error::from_errno)
        }
    }

    impl OwnedFd {
        pub fn try_clone(&self) -> crate::io::Result<Self> {
            self.as_fd().try_clone_to_owned()
        }
    }

    impl Drop for OwnedFd {
        #[inline]
        fn drop(&mut self) {
            unsafe {
                let _ = libc::close(self.fd);
            }
        }
    }

    impl AsRawFd for BorrowedFd<'_> {
        #[inline]
        fn as_raw_fd(&self) -> RawFd {
            self.fd
        }
    }

    impl AsRawFd for OwnedFd {
        #[inline]
        fn as_raw_fd(&self) -> RawFd {
            self.fd
        }
    }

    impl IntoRawFd for OwnedFd {
        #[inline]
        fn into_raw_fd(self) -> RawFd {
            let fd = self.fd;
            core::mem::forget(self);
            fd
        }
    }

    impl FromRawFd for OwnedFd {
        #[inline]
        unsafe fn from_raw_fd(fd: RawFd) -> Self {
            Self { fd }
        }
    }

    impl AsRawFd for RawFd {
        #[inline]
        fn as_raw_fd(&self) -> RawFd {
            *self
        }
    }

    impl IntoRawFd for RawFd {
        #[inline]
        fn into_raw_fd(self) -> RawFd {
            self
        }
    }

    impl FromRawFd for RawFd {
        #[inline]
        unsafe fn from_raw_fd(fd: RawFd) -> RawFd {
            fd
        }
    }

    pub trait AsFd {
        fn as_fd(&self) -> BorrowedFd<'_>;
    }

    impl<T: AsFd + ?Sized> AsFd for &T {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            (**self).as_fd()
        }
    }

    impl<T: AsFd + ?Sized> AsFd for &mut T {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            (**self).as_fd()
        }
    }

    impl<T: AsFd + ?Sized> AsFd for alloc_crate::boxed::Box<T> {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            (**self).as_fd()
        }
    }

    impl<T: AsFd + ?Sized> AsFd for alloc_crate::rc::Rc<T> {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            (**self).as_fd()
        }
    }

    impl<T: AsFd + ?Sized> AsFd for alloc_crate::sync::Arc<T> {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            (**self).as_fd()
        }
    }

    impl AsFd for BorrowedFd<'_> {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            *self
        }
    }

    impl AsFd for OwnedFd {
        #[inline]
        fn as_fd(&self) -> BorrowedFd<'_> {
            unsafe { BorrowedFd::borrow_raw(self.fd) }
        }
    }

    impl fmt::Debug for BorrowedFd<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("BorrowedFd").field("fd", &self.fd).finish()
        }
    }

    impl fmt::Debug for OwnedFd {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("OwnedFd").field("fd", &self.fd).finish()
        }
    }
}

pub mod unix {
    pub mod ffi {
        use alloc_crate::vec::Vec;
        use crate::ffi::{OsStr, OsString};

        pub trait OsStrExt {
            fn as_bytes(&self) -> &[u8];
            fn from_bytes(slice: &[u8]) -> &Self;
        }

        impl OsStrExt for OsStr {
            fn as_bytes(&self) -> &[u8] {
                self.as_encoded_bytes()
            }

            fn from_bytes(slice: &[u8]) -> &Self {
                OsStr::from_bytes(slice)
            }
        }

        pub trait OsStringExt {
            fn into_vec(self) -> Vec<u8>;
            fn from_vec(vec: Vec<u8>) -> Self;
        }

        impl OsStringExt for OsString {
            fn into_vec(self) -> Vec<u8> {
                OsString::into_vec(self)
            }

            fn from_vec(vec: Vec<u8>) -> Self {
                OsString::from_vec(vec)
            }
        }
    }

    pub mod fs {
        use crate::fs::{DirBuilder, Metadata, OpenOptions, Permissions};

        pub trait MetadataExt {
            fn dev(&self) -> u64;
            fn ino(&self) -> u64;
            fn mode(&self) -> u32;
            fn nlink(&self) -> u64;
            fn uid(&self) -> u32;
            fn gid(&self) -> u32;
            fn rdev(&self) -> u64;
            fn size(&self) -> u64;
            fn atime(&self) -> i64;
            fn atime_nsec(&self) -> i64;
            fn mtime(&self) -> i64;
            fn mtime_nsec(&self) -> i64;
            fn ctime(&self) -> i64;
            fn ctime_nsec(&self) -> i64;
            fn blksize(&self) -> u64;
            fn blocks(&self) -> u64;
        }

        impl MetadataExt for Metadata {
            fn dev(&self) -> u64 { self.inner.dev() }
            fn ino(&self) -> u64 { self.inner.ino() }
            fn mode(&self) -> u32 { self.inner.mode() }
            fn nlink(&self) -> u64 { self.inner.nlink() }
            fn uid(&self) -> u32 { self.inner.uid() }
            fn gid(&self) -> u32 { self.inner.gid() }
            fn rdev(&self) -> u64 { self.inner.rdev() }
            fn size(&self) -> u64 { self.inner.size() }
            fn atime(&self) -> i64 { self.inner.atime() }
            fn atime_nsec(&self) -> i64 { self.inner.atime_nsec() }
            fn mtime(&self) -> i64 { self.inner.mtime() }
            fn mtime_nsec(&self) -> i64 { self.inner.mtime_nsec() }
            fn ctime(&self) -> i64 { self.inner.ctime() }
            fn ctime_nsec(&self) -> i64 { self.inner.ctime_nsec() }
            fn blksize(&self) -> u64 { self.inner.blksize() }
            fn blocks(&self) -> u64 { self.inner.blocks() }
        }

        pub trait OpenOptionsExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
            fn custom_flags(&mut self, flags: i32) -> &mut Self;
        }

        impl OpenOptionsExt for OpenOptions {
            fn mode(&mut self, mode: u32) -> &mut Self {
                self.mode = mode;
                self
            }

            fn custom_flags(&mut self, flags: i32) -> &mut Self {
                self.custom_flags = flags;
                self
            }
        }

        pub trait DirBuilderExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
        }

        impl DirBuilderExt for DirBuilder {
            fn mode(&mut self, mode: u32) -> &mut Self {
                self.mode = mode;
                self
            }
        }

        pub trait PermissionsExt {
            fn mode(&self) -> u32;
            fn set_mode(&mut self, mode: u32);
            fn from_mode(mode: u32) -> Self;
        }

        impl PermissionsExt for Permissions {
            fn mode(&self) -> u32 {
                self.mode
            }

            fn set_mode(&mut self, mode: u32) {
                self.mode = mode;
            }

            fn from_mode(mode: u32) -> Self {
                Permissions { mode }
            }
        }

        pub trait DirEntryExt {
            fn ino(&self) -> u64;
        }

        impl DirEntryExt for crate::fs::DirEntry {
            fn ino(&self) -> u64 {
                self.metadata().map(|m| MetadataExt::ino(&m)).unwrap_or(0)
            }
        }

        pub trait FileTypeExt {
            fn is_block_device(&self) -> bool;
            fn is_char_device(&self) -> bool;
            fn is_fifo(&self) -> bool;
            fn is_socket(&self) -> bool;
        }

        impl FileTypeExt for crate::fs::FileType {
            fn is_block_device(&self) -> bool {
                false
            }
            fn is_char_device(&self) -> bool {
                false
            }
            fn is_fifo(&self) -> bool {
                false
            }
            fn is_socket(&self) -> bool {
                false
            }
        }

        pub trait FileExt {
            fn read_at(&self, buf: &mut [u8], offset: u64) -> crate::io::Result<usize>;
            fn read_exact_at(&self, mut buf: &mut [u8], mut offset: u64) -> crate::io::Result<()> {
                while !buf.is_empty() {
                    match self.read_at(buf, offset) {
                        Ok(0) => {
                            return Err(crate::io::Error::new(
                                crate::io::ErrorKind::UnexpectedEof,
                                "failed to fill whole buffer",
                            ));
                        }
                        Ok(n) => {
                            let tmp = buf;
                            buf = &mut tmp[n..];
                            offset += n as u64;
                        }
                        Err(ref e) if e.kind() == crate::io::ErrorKind::Interrupted => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            }
            fn write_at(&self, buf: &[u8], offset: u64) -> crate::io::Result<usize>;
            fn write_all_at(&self, mut buf: &[u8], mut offset: u64) -> crate::io::Result<()> {
                while !buf.is_empty() {
                    match self.write_at(buf, offset) {
                        Ok(0) => {
                            return Err(crate::io::Error::new(
                                crate::io::ErrorKind::WriteZero,
                                "failed to write whole buffer",
                            ));
                        }
                        Ok(n) => {
                            buf = &buf[n..];
                            offset += n as u64;
                        }
                        Err(ref e) if e.kind() == crate::io::ErrorKind::Interrupted => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            }
        }

        impl FileExt for crate::fs::File {
            fn read_at(&self, buf: &mut [u8], offset: u64) -> crate::io::Result<usize> {
                unsafe extern "C" {
                    fn pread(fd: i32, buf: *mut core::ffi::c_void, count: usize, offset: i64) -> isize;
                }
                let fd = crate::os::fd::AsRawFd::as_raw_fd(self);
                let ret = unsafe {
                    pread(fd, buf.as_mut_ptr().cast::<core::ffi::c_void>(), buf.len(), offset as i64)
                };
                if ret < 0 {
                    Err(crate::io::Error::last_os_error())
                } else {
                    Ok(ret as usize)
                }
            }

            fn write_at(&self, buf: &[u8], offset: u64) -> crate::io::Result<usize> {
                unsafe extern "C" {
                    fn pwrite(fd: i32, buf: *const core::ffi::c_void, count: usize, offset: i64) -> isize;
                }
                let fd = crate::os::fd::AsRawFd::as_raw_fd(self);
                let ret = unsafe {
                    pwrite(fd, buf.as_ptr().cast::<core::ffi::c_void>(), buf.len(), offset as i64)
                };
                if ret < 0 {
                    Err(crate::io::Error::last_os_error())
                } else {
                    Ok(ret as usize)
                }
            }
        }
    }

    pub mod io {
        pub use crate::os::fd::*;
    }

    pub mod prelude {
        pub use super::ffi::{OsStrExt, OsStringExt};
        pub use super::fs::{
            DirBuilderExt, DirEntryExt, FileExt, FileTypeExt, MetadataExt, OpenOptionsExt,
            PermissionsExt,
        };
        pub use super::io::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
        pub use super::process::{CommandExt, ExitStatusExt};
    }

    pub mod process {
        use crate::ffi::OsStr;
        use crate::io;
        use crate::process::{Command, ExitStatus};

        pub fn parent_id() -> u32 {
            (unsafe { eko::libc_lite::getppid() }) as u32
        }

        pub trait CommandExt {
            fn process_group(&mut self, pgroup: i32) -> &mut Command;
            fn arg0<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command;
            fn exec(&mut self) -> io::Error;
        }

        impl CommandExt for Command {
            fn process_group(&mut self, pgroup: i32) -> &mut Command {
                self.set_process_group(pgroup);
                self
            }

            fn arg0<S: AsRef<OsStr>>(&mut self, arg: S) -> &mut Command {
                self.set_arg0(arg.as_ref().to_os_string());
                self
            }

            fn exec(&mut self) -> io::Error {
                self.exec_replace()
            }
        }

        pub trait ExitStatusExt {
            fn from_raw(raw: i32) -> Self;
            fn into_raw(self) -> i32;
            fn signal(&self) -> Option<i32>;
            fn core_dumped(&self) -> bool;
            fn stopped_signal(&self) -> Option<i32>;
            fn continued(&self) -> bool;
        }

        impl ExitStatusExt for ExitStatus {
            fn from_raw(raw: i32) -> ExitStatus {
                ExitStatus::from_wait_status(raw)
            }

            fn into_raw(self) -> i32 {
                self.raw
            }

            fn signal(&self) -> Option<i32> {
                if self.raw < 0 {
                    return None;
                }
                let wstop = self.raw & 0x7f;
                if wstop != 0 && wstop != 0x7f {
                    Some(wstop)
                } else {
                    None
                }
            }

            fn core_dumped(&self) -> bool {
                self.signal().is_some() && (self.raw & 0x80) != 0
            }

            fn stopped_signal(&self) -> Option<i32> {
                if self.raw >= 0 && (self.raw & 0xff) == 0x7f {
                    Some((self.raw >> 8) & 0xff)
                } else {
                    None
                }
            }

            fn continued(&self) -> bool {
                self.raw == 0xffff
            }
        }
    }
}
