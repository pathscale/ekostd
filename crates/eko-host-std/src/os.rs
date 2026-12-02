//! Unix host extensions.

pub mod fd {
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
        use crate::fs::{OpenOptions, Permissions};

        pub trait OpenOptionsExt {
            fn mode(&mut self, mode: u32) -> &mut Self;
        }

        impl OpenOptionsExt for OpenOptions {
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
    }

    pub mod io {
        pub use crate::os::fd::*;
    }

    // No process extension traits are required by the default cc build.
    pub mod process {}
}
