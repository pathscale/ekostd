//! C and OS string types over `core::ffi`, `alloc::ffi`, and Unix byte slices.

pub use alloc_crate::ffi::{CString, NulError};
pub use core::ffi::*;

use alloc_crate::borrow::{Cow, ToOwned};
use alloc_crate::boxed::Box;
use alloc_crate::string::String;
use alloc_crate::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::ops::Deref;

use crate::path::{Path, PathBuf};

#[derive(Hash)]
#[repr(transparent)]
pub struct OsStr {
    inner: [u8],
}

impl OsStr {
    pub fn new<S: AsRef<OsStr> + ?Sized>(s: &S) -> &OsStr {
        s.as_ref()
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> &OsStr {
        unsafe { &*(bytes as *const [u8] as *const OsStr) }
    }

    pub unsafe fn from_encoded_bytes_unchecked(bytes: &[u8]) -> &OsStr {
        Self::from_bytes(bytes)
    }

    pub fn as_encoded_bytes(&self) -> &[u8] {
        &self.inner
    }

    pub fn to_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.inner).ok()
    }

    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.inner)
    }

    pub fn to_os_string(&self) -> OsString {
        OsString { inner: self.inner.to_vec() }
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn eq_ignore_ascii_case<S: AsRef<OsStr>>(&self, other: S) -> bool {
        self.inner.eq_ignore_ascii_case(&other.as_ref().inner)
    }
}

impl PartialEq for OsStr {
    fn eq(&self, other: &OsStr) -> bool {
        self.inner == other.inner
    }
}
impl Eq for OsStr {}

impl PartialOrd for OsStr {
    fn partial_cmp(&self, other: &OsStr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for OsStr {
    fn cmp(&self, other: &OsStr) -> Ordering {
        self.inner.cmp(&other.inner)
    }
}

impl PartialEq<str> for OsStr {
    fn eq(&self, other: &str) -> bool {
        &self.inner == other.as_bytes()
    }
}
impl PartialEq<&str> for OsStr {
    fn eq(&self, other: &&str) -> bool {
        &self.inner == other.as_bytes()
    }
}
impl PartialEq<OsStr> for str {
    fn eq(&self, other: &OsStr) -> bool {
        self.as_bytes() == &other.inner
    }
}
impl PartialEq<String> for OsStr {
    fn eq(&self, other: &String) -> bool {
        &self.inner == other.as_bytes()
    }
}

impl fmt::Debug for OsStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.to_string_lossy(), f)
    }
}

impl Default for &OsStr {
    fn default() -> Self {
        OsStr::new("")
    }
}

impl ToOwned for OsStr {
    type Owned = OsString;
    fn to_owned(&self) -> OsString {
        self.to_os_string()
    }
}

impl AsRef<OsStr> for OsStr {
    fn as_ref(&self) -> &OsStr {
        self
    }
}

impl AsRef<OsStr> for str {
    fn as_ref(&self) -> &OsStr {
        OsStr::from_bytes(self.as_bytes())
    }
}

impl AsRef<OsStr> for String {
    fn as_ref(&self) -> &OsStr {
        OsStr::from_bytes(self.as_bytes())
    }
}

impl AsRef<Path> for OsStr {
    fn as_ref(&self) -> &Path {
        Path::new(self)
    }
}

impl AsRef<Path> for Cow<'_, OsStr> {
    fn as_ref(&self) -> &Path {
        Path::new(Cow::as_ref(self))
    }
}

#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OsString {
    inner: Vec<u8>,
}

impl OsString {
    pub fn new() -> OsString {
        OsString { inner: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> OsString {
        OsString { inner: Vec::with_capacity(capacity) }
    }

    pub(crate) fn from_vec(bytes: Vec<u8>) -> OsString {
        OsString { inner: bytes }
    }

    pub(crate) fn into_vec(self) -> Vec<u8> {
        self.inner
    }

    pub fn as_os_str(&self) -> &OsStr {
        OsStr::from_bytes(&self.inner)
    }

    pub fn into_encoded_bytes(self) -> Vec<u8> {
        self.inner
    }

    pub unsafe fn from_encoded_bytes_unchecked(bytes: Vec<u8>) -> OsString {
        OsString { inner: bytes }
    }

    pub fn push<T: AsRef<OsStr>>(&mut self, s: T) {
        self.inner.extend_from_slice(s.as_ref().as_encoded_bytes());
    }

    pub fn into_string(self) -> Result<String, OsString> {
        String::from_utf8(self.inner).map_err(|e| OsString { inner: e.into_bytes() })
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional);
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

/// Join vectors of borrowed OS strings without converting them to UTF-8.
/// Exported through the host prelude for build scripts that use slice-style join.
pub trait OsStrJoin {
    fn join(&self, separator: &OsStr) -> OsString;
}

impl OsStrJoin for Vec<&OsStr> {
    fn join(&self, separator: &OsStr) -> OsString {
        let mut joined = OsString::new();
        for (index, part) in self.iter().enumerate() {
            if index != 0 {
                joined.push(separator);
            }
            joined.push(*part);
        }
        joined
    }
}

impl Deref for OsString {
    type Target = OsStr;
    fn deref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl Borrow<OsStr> for OsString {
    fn borrow(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl AsRef<OsStr> for OsString {
    fn as_ref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl AsRef<Path> for OsString {
    fn as_ref(&self) -> &Path {
        Path::new(self.as_os_str())
    }
}

impl From<String> for OsString {
    fn from(s: String) -> OsString {
        OsString { inner: s.into_bytes() }
    }
}

impl From<&str> for OsString {
    fn from(s: &str) -> OsString {
        OsString { inner: s.as_bytes().to_vec() }
    }
}

impl From<&String> for OsString {
    fn from(s: &String) -> OsString {
        OsString { inner: s.as_bytes().to_vec() }
    }
}

impl From<&OsStr> for OsString {
    fn from(s: &OsStr) -> OsString {
        s.to_os_string()
    }
}

impl<'a> From<Cow<'a, OsStr>> for OsString {
    fn from(s: Cow<'a, OsStr>) -> OsString {
        s.into_owned()
    }
}

impl From<PathBuf> for OsString {
    fn from(p: PathBuf) -> OsString {
        p.into_os_string()
    }
}

impl From<&Path> for OsString {
    fn from(p: &Path) -> OsString {
        p.as_os_str().to_os_string()
    }
}

impl PartialEq<str> for OsString {
    fn eq(&self, other: &str) -> bool {
        self.inner.as_slice() == other.as_bytes()
    }
}
impl PartialEq<&str> for OsString {
    fn eq(&self, other: &&str) -> bool {
        self.inner.as_slice() == other.as_bytes()
    }
}
impl PartialEq<String> for OsString {
    fn eq(&self, other: &String) -> bool {
        self.inner.as_slice() == other.as_bytes()
    }
}
impl PartialEq<OsStr> for OsString {
    fn eq(&self, other: &OsStr) -> bool {
        self.as_os_str() == other
    }
}
impl PartialEq<&OsStr> for OsString {
    fn eq(&self, other: &&OsStr) -> bool {
        self.as_os_str() == *other
    }
}
impl PartialEq<OsString> for OsStr {
    fn eq(&self, other: &OsString) -> bool {
        self == other.as_os_str()
    }
}
impl PartialEq<OsString> for &OsStr {
    fn eq(&self, other: &OsString) -> bool {
        *self == other.as_os_str()
    }
}

impl fmt::Debug for OsString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_os_str(), f)
    }
}

impl fmt::Write for OsString {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.inner.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

impl From<&OsStr> for Box<OsStr> {
    fn from(value: &OsStr) -> Self {
        let bytes: Box<[u8]> = Box::from(value.as_encoded_bytes());
        unsafe { Box::from_raw(Box::into_raw(bytes) as *mut OsStr) }
    }
}

impl From<OsString> for Box<OsStr> {
    fn from(value: OsString) -> Self {
        let bytes = value.into_vec().into_boxed_slice();
        unsafe { Box::from_raw(Box::into_raw(bytes) as *mut OsStr) }
    }
}

impl From<&OsStr> for alloc_crate::sync::Arc<OsStr> {
    fn from(value: &OsStr) -> Self {
        use alloc_crate::sync::Arc;
        let bytes: Arc<[u8]> = Arc::from(value.as_encoded_bytes());
        unsafe { Arc::from_raw(Arc::into_raw(bytes) as *const OsStr) }
    }
}

impl From<OsString> for alloc_crate::sync::Arc<OsStr> {
    fn from(value: OsString) -> Self {
        Self::from(value.as_os_str())
    }
}

impl Clone for Box<OsStr> {
    fn clone(&self) -> Self {
        Self::from(&**self)
    }
}
