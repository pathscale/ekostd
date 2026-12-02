//! Process environment variables, arguments, and working directory over `eko::env`.

use alloc_crate::string::String;
use alloc_crate::vec::Vec;
use core::fmt;

use eko::libc_lite as libc;

use crate::ffi::{OsStr, OsString};
use crate::io::{self, Error};
use crate::path::{Path, PathBuf};

unsafe extern "C" {
    fn unsetenv(name: *const libc::c_char) -> libc::c_int;
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum VarError {
    NotPresent,
    NotUnicode(OsString),
}

impl fmt::Display for VarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VarError::NotPresent => f.write_str("environment variable not found"),
            VarError::NotUnicode(_) => f.write_str("environment variable was not valid unicode"),
        }
    }
}

impl core::error::Error for VarError {}

pub fn var_os<K: AsRef<OsStr>>(key: K) -> Option<OsString> {
    let key_str = key.as_ref().to_str()?;
    eko::env::var_os(key_str).map(OsString::from_vec)
}

pub fn var<K: AsRef<OsStr>>(key: K) -> Result<String, VarError> {
    match var_os(key) {
        Some(val) => val.into_string().map_err(VarError::NotUnicode),
        None => Err(VarError::NotPresent),
    }
}

pub fn set_var<K: AsRef<OsStr>, V: AsRef<OsStr>>(key: K, value: V) {
    unsafe {
        eko::env::set_var_bytes(
            key.as_ref().as_encoded_bytes(),
            value.as_ref().as_encoded_bytes(),
        );
    }
}

pub fn remove_var<K: AsRef<OsStr>>(key: K) {
    let bytes = key.as_ref().as_encoded_bytes();
    let mut c = Vec::with_capacity(bytes.len() + 1);
    c.extend_from_slice(bytes);
    c.push(0);
    unsafe {
        let _ = unsetenv(c.as_ptr().cast());
    }
}

pub struct Args {
    inner: alloc_crate::vec::IntoIter<String>,
}

impl Iterator for Args {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
impl ExactSizeIterator for Args {}

pub struct ArgsOs {
    inner: alloc_crate::vec::IntoIter<OsString>,
}

impl Iterator for ArgsOs {
    type Item = OsString;
    fn next(&mut self) -> Option<OsString> {
        self.inner.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
impl ExactSizeIterator for ArgsOs {}

pub fn args_os() -> ArgsOs {
    let items: Vec<OsString> = eko::env::args().into_iter().map(OsString::from_vec).collect();
    ArgsOs { inner: items.into_iter() }
}

pub fn args() -> Args {
    let items: Vec<String> = eko::env::args()
        .into_iter()
        .map(|b| String::from_utf8(b).expect("command-line argument is not valid UTF-8"))
        .collect();
    Args { inner: items.into_iter() }
}

pub struct VarsOs {
    inner: alloc_crate::vec::IntoIter<(OsString, OsString)>,
}

impl Iterator for VarsOs {
    type Item = (OsString, OsString);
    fn next(&mut self) -> Option<(OsString, OsString)> {
        self.inner.next()
    }
}

pub struct Vars {
    inner: VarsOs,
}

impl Iterator for Vars {
    type Item = (String, String);
    fn next(&mut self) -> Option<(String, String)> {
        for (k, v) in self.inner.by_ref() {
            if let (Ok(ks), Ok(vs)) = (k.into_string(), v.into_string()) {
                return Some((ks, vs));
            }
        }
        None
    }
}

pub fn vars_os() -> VarsOs {
    let mut out = Vec::new();
    for entry in eko::env::environ() {
        if let Some(eq) = entry.iter().position(|&b| b == b'=') {
            let k = OsString::from_vec(entry[..eq].to_vec());
            let v = OsString::from_vec(entry[eq + 1..].to_vec());
            out.push((k, v));
        }
    }
    VarsOs { inner: out.into_iter() }
}

pub fn vars() -> Vars {
    Vars { inner: vars_os() }
}

pub fn current_dir() -> io::Result<PathBuf> {
    eko::env::current_dir()
        .map(|b| PathBuf::from(OsString::from_vec(b)))
        .ok_or_else(Error::last_os_error)
}

pub fn set_current_dir<P: AsRef<Path>>(path: P) -> io::Result<()> {
    let c = path.as_ref().as_eko().as_c();
    if unsafe { libc::chdir(c.as_ptr().cast()) } != 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn current_exe() -> io::Result<PathBuf> {
    eko::env::current_exe()
        .map(|b| PathBuf::from(OsString::from_vec(b)))
        .ok_or_else(Error::last_os_error)
}

pub fn temp_dir() -> PathBuf {
    PathBuf::from(OsString::from_vec(eko::env::temp_dir()))
}

pub mod consts {
    #[cfg(target_arch = "aarch64")]
    pub const ARCH: &str = "aarch64";
    #[cfg(target_arch = "x86_64")]
    pub const ARCH: &str = "x86_64";
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    pub const ARCH: &str = "unknown";

    #[cfg(target_os = "macos")]
    pub const OS: &str = "macos";
    #[cfg(target_os = "linux")]
    pub const OS: &str = "linux";
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    pub const OS: &str = "unix";

    pub const FAMILY: &str = "unix";
    pub const DLL_PREFIX: &str = "lib";
    #[cfg(target_os = "macos")]
    pub const DLL_SUFFIX: &str = ".dylib";
    #[cfg(not(target_os = "macos"))]
    pub const DLL_SUFFIX: &str = ".so";
    #[cfg(target_os = "macos")]
    pub const DLL_EXTENSION: &str = "dylib";
    #[cfg(not(target_os = "macos"))]
    pub const DLL_EXTENSION: &str = "so";
    pub const EXE_SUFFIX: &str = "";
    pub const EXE_EXTENSION: &str = "";
}

pub struct SplitPaths<'a> {
    inner: core::slice::Split<'a, u8, fn(&u8) -> bool>,
}

pub fn split_paths<T: AsRef<OsStr> + ?Sized>(paths: &T) -> SplitPaths<'_> {
    fn separator(byte: &u8) -> bool { *byte == b':' }
    SplitPaths { inner: paths.as_ref().as_encoded_bytes().split(separator) }
}

impl Iterator for SplitPaths<'_> {
    type Item = PathBuf;
    fn next(&mut self) -> Option<PathBuf> {
        self.inner.next().map(|part| PathBuf::from(OsStr::from_bytes(part)))
    }
}

impl DoubleEndedIterator for SplitPaths<'_> {
    fn next_back(&mut self) -> Option<PathBuf> {
        self.inner.next_back().map(|part| PathBuf::from(OsStr::from_bytes(part)))
    }
}
