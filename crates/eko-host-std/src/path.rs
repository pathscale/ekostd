//! Unix paths wrapping `eko::path` with `std::ffi::OsStr` / `OsString` compatibility.

use alloc_crate::borrow::{Cow, ToOwned};
use alloc_crate::boxed::Box;
use alloc_crate::string::String;
use alloc_crate::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::ops::Deref;

use crate::ffi::{OsStr, OsString};
use crate::fs;
use crate::io;

pub const MAIN_SEPARATOR: char = '/';
pub const MAIN_SEPARATOR_STR: &str = "/";

#[inline]
pub fn is_separator(c: char) -> bool {
    c == '/'
}

#[derive(Hash)]
#[repr(transparent)]
pub struct Path {
    inner: OsStr,
}

impl Path {
    pub fn new<S: AsRef<OsStr> + ?Sized>(s: &S) -> &Path {
        unsafe { &*(s.as_ref() as *const OsStr as *const Path) }
    }

    pub(crate) fn as_eko(&self) -> &eko::path::Path {
        eko::path::Path::new(self.inner.as_encoded_bytes())
    }

    pub fn as_os_str(&self) -> &OsStr {
        &self.inner
    }

    pub fn to_str(&self) -> Option<&str> {
        self.inner.to_str()
    }

    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        self.inner.to_string_lossy()
    }

    pub fn to_path_buf(&self) -> PathBuf {
        PathBuf { inner: self.inner.to_os_string() }
    }

    pub fn is_absolute(&self) -> bool {
        self.as_eko().is_absolute()
    }

    pub fn is_relative(&self) -> bool {
        self.as_eko().is_relative()
    }

    pub fn parent(&self) -> Option<&Path> {
        self.as_eko()
            .parent()
            .map(|p| Path::new(OsStr::from_bytes(p.as_bytes())))
    }

    pub fn file_name(&self) -> Option<&OsStr> {
        self.as_eko()
            .file_name()
            .map(|p| OsStr::from_bytes(p.as_bytes()))
    }

    pub fn file_stem(&self) -> Option<&OsStr> {
        self.as_eko()
            .file_stem()
            .map(|p| OsStr::from_bytes(p.as_bytes()))
    }

    pub fn extension(&self) -> Option<&OsStr> {
        self.as_eko()
            .extension()
            .map(|p| OsStr::from_bytes(p.as_bytes()))
    }

    pub fn join<P: AsRef<Path>>(&self, path: P) -> PathBuf {
        let mut out = self.to_path_buf();
        out.push(path);
        out
    }

    pub fn with_file_name<S: AsRef<OsStr>>(&self, file_name: S) -> PathBuf {
        let mut out = self.to_path_buf();
        out.set_file_name(file_name);
        out
    }

    pub fn with_extension<S: AsRef<OsStr>>(&self, extension: S) -> PathBuf {
        let mut out = self.to_path_buf();
        out.set_extension(extension);
        out
    }

    pub fn starts_with<P: AsRef<Path>>(&self, base: P) -> bool {
        self.as_eko().starts_with(base.as_ref().as_eko())
    }

    pub fn ends_with<P: AsRef<Path>>(&self, child: P) -> bool {
        self.as_eko().ends_with(child.as_ref().as_os_str().as_encoded_bytes())
    }

    pub fn strip_prefix<P: AsRef<Path>>(&self, base: P) -> Result<&Path, StripPrefixError> {
        self.as_eko()
            .strip_prefix(base.as_ref().as_eko())
            .map(|p| Path::new(OsStr::from_bytes(p.as_bytes())))
            .map_err(|_| StripPrefixError(()))
    }

    pub fn components(&self) -> Components<'_> {
        Components { inner: self.as_eko().components() }
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter { inner: self.components() }
    }

    pub fn ancestors(&self) -> Ancestors<'_> {
        Ancestors { next: Some(self) }
    }

    pub fn display(&self) -> Display<'_> {
        Display { path: self }
    }

    pub fn exists(&self) -> bool {
        self.as_eko().exists()
    }

    pub fn is_file(&self) -> bool {
        self.as_eko().is_file()
    }

    pub fn is_dir(&self) -> bool {
        self.as_eko().is_dir()
    }

    pub fn is_symlink(&self) -> bool {
        eko::file::symlink_metadata(self.as_eko())
            .map(|m| m.is_symlink())
            .unwrap_or(false)
    }

    pub fn metadata(&self) -> io::Result<fs::Metadata> {
        fs::metadata(self)
    }

    pub fn symlink_metadata(&self) -> io::Result<fs::Metadata> {
        fs::symlink_metadata(self)
    }

    pub fn canonicalize(&self) -> io::Result<PathBuf> {
        fs::canonicalize(self)
    }

    pub fn read_link(&self) -> io::Result<PathBuf> {
        fs::read_link(self)
    }

    pub fn read_dir(&self) -> io::Result<fs::ReadDir> {
        fs::read_dir(self)
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Path) -> bool {
        self.inner == other.inner
    }
}
impl Eq for Path {}

impl PartialOrd for Path {
    fn partial_cmp(&self, other: &Path) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Path {
    fn cmp(&self, other: &Path) -> Ordering {
        self.inner.cmp(&other.inner)
    }
}

impl fmt::Debug for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

impl Default for &Path {
    fn default() -> Self {
        Path::new("")
    }
}

impl ToOwned for Path {
    type Owned = PathBuf;
    fn to_owned(&self) -> PathBuf {
        self.to_path_buf()
    }
}

impl AsRef<Path> for Path {
    fn as_ref(&self) -> &Path {
        self
    }
}

impl AsRef<OsStr> for Path {
    fn as_ref(&self) -> &OsStr {
        &self.inner
    }
}

impl AsRef<OsStr> for Cow<'_, Path> {
    fn as_ref(&self) -> &OsStr {
        Cow::as_ref(self).as_os_str()
    }
}

impl AsRef<Path> for str {
    fn as_ref(&self) -> &Path {
        Path::new(self)
    }
}

impl AsRef<Path> for String {
    fn as_ref(&self) -> &Path {
        Path::new(self.as_str())
    }
}

pub struct Display<'a> {
    path: &'a Path,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path.to_string_lossy())
    }
}

impl fmt::Debug for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.path.to_string_lossy(), f)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct StripPrefixError(());

impl fmt::Display for StripPrefixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("prefix not found")
    }
}

impl core::error::Error for StripPrefixError {}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Prefix<'a> {
    Verbatim(&'a OsStr),
    VerbatimUNC(&'a OsStr, &'a OsStr),
    VerbatimDisk(u8),
    DeviceNS(&'a OsStr),
    UNC(&'a OsStr, &'a OsStr),
    Disk(u8),
}

impl<'a> Prefix<'a> {
    pub fn is_verbatim(&self) -> bool {
        matches!(
            self,
            Prefix::Verbatim(_) | Prefix::VerbatimUNC(..) | Prefix::VerbatimDisk(_)
        )
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PrefixComponent<'a> {
    raw: &'a OsStr,
    parsed: Prefix<'a>,
}

impl<'a> PrefixComponent<'a> {
    pub fn kind(&self) -> Prefix<'a> {
        self.parsed
    }

    pub fn as_os_str(&self) -> &'a OsStr {
        self.raw
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Component<'a> {
    Prefix(PrefixComponent<'a>),
    RootDir,
    CurDir,
    ParentDir,
    Normal(&'a OsStr),
}

impl<'a> Component<'a> {
    pub fn as_os_str(&self) -> &'a OsStr {
        match self {
            Component::Prefix(p) => p.as_os_str(),
            Component::RootDir => OsStr::from_bytes(b"/"),
            Component::CurDir => OsStr::from_bytes(b"."),
            Component::ParentDir => OsStr::from_bytes(b".."),
            Component::Normal(s) => s,
        }
    }
}

impl AsRef<OsStr> for Component<'_> {
    fn as_ref(&self) -> &OsStr {
        self.as_os_str()
    }
}

impl AsRef<Path> for Component<'_> {
    fn as_ref(&self) -> &Path {
        Path::new(self.as_os_str())
    }
}

#[derive(Clone)]
pub struct Components<'a> {
    inner: eko::path::Components<'a>,
}

impl<'a> Components<'a> {
    pub fn as_path(&self) -> &'a Path {
        Path::new(OsStr::from_bytes(self.inner.as_path().as_bytes()))
    }
}

impl<'a> Iterator for Components<'a> {
    type Item = Component<'a>;
    fn next(&mut self) -> Option<Component<'a>> {
        self.inner.next().map(|c| match c {
            eko::path::Component::RootDir => Component::RootDir,
            eko::path::Component::CurDir => Component::CurDir,
            eko::path::Component::ParentDir => Component::ParentDir,
            eko::path::Component::Normal(b) => Component::Normal(OsStr::from_bytes(b)),
        })
    }
}

impl<'a> DoubleEndedIterator for Components<'a> {
    fn next_back(&mut self) -> Option<Component<'a>> {
        self.inner.next_back().map(|c| match c {
            eko::path::Component::RootDir => Component::RootDir,
            eko::path::Component::CurDir => Component::CurDir,
            eko::path::Component::ParentDir => Component::ParentDir,
            eko::path::Component::Normal(b) => Component::Normal(OsStr::from_bytes(b)),
        })
    }
}

impl<'a> AsRef<Path> for Components<'a> {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl<'a> AsRef<OsStr> for Components<'a> {
    fn as_ref(&self) -> &OsStr {
        self.as_path().as_os_str()
    }
}

#[derive(Clone)]
pub struct Iter<'a> {
    inner: Components<'a>,
}

impl<'a> Iter<'a> {
    pub fn as_path(&self) -> &'a Path {
        self.inner.as_path()
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.inner.next().map(|c| c.as_os_str())
    }
}

impl<'a> DoubleEndedIterator for Iter<'a> {
    fn next_back(&mut self) -> Option<&'a OsStr> {
        self.inner.next_back().map(|c| c.as_os_str())
    }
}

impl<'a> AsRef<Path> for Iter<'a> {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl<'a> AsRef<OsStr> for Iter<'a> {
    fn as_ref(&self) -> &OsStr {
        self.as_path().as_os_str()
    }
}

impl<'a> IntoIterator for &'a Path {
    type Item = &'a OsStr;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a PathBuf {
    type Item = &'a OsStr;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.as_path().iter()
    }
}

pub struct Ancestors<'a> {
    next: Option<&'a Path>,
}

impl<'a> Iterator for Ancestors<'a> {
    type Item = &'a Path;
    fn next(&mut self) -> Option<&'a Path> {
        let here = self.next?;
        self.next = here.parent();
        Some(here)
    }
}

#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathBuf {
    inner: OsString,
}

impl PathBuf {
    pub fn new() -> PathBuf {
        PathBuf { inner: OsString::new() }
    }

    pub fn with_capacity(capacity: usize) -> PathBuf {
        PathBuf { inner: OsString::with_capacity(capacity) }
    }

    pub(crate) fn from_eko(p: eko::path::PathBuf) -> PathBuf {
        PathBuf { inner: OsString::from_vec(p.into_bytes()) }
    }

    pub fn as_path(&self) -> &Path {
        Path::new(&self.inner)
    }

    pub fn into_os_string(self) -> OsString {
        self.inner
    }

    pub fn push<P: AsRef<Path>>(&mut self, path: P) {
        let mut e = eko::path::PathBuf::from_bytes(core::mem::take(&mut self.inner).into_vec());
        e.push(path.as_ref().as_eko());
        self.inner = OsString::from_vec(e.into_bytes());
    }

    pub fn pop(&mut self) -> bool {
        let mut e = eko::path::PathBuf::from_bytes(core::mem::take(&mut self.inner).into_vec());
        let ok = e.pop();
        self.inner = OsString::from_vec(e.into_bytes());
        ok
    }

    pub fn set_file_name<S: AsRef<OsStr>>(&mut self, file_name: S) {
        if self.file_name().is_some() {
            self.pop();
        }
        self.push(Path::new(file_name.as_ref()));
    }

    pub fn set_extension<S: AsRef<OsStr>>(&mut self, extension: S) -> bool {
        if self.file_stem().is_none() {
            return false;
        }
        let ext_bytes = extension.as_ref().as_encoded_bytes();
        let mut bytes = core::mem::take(&mut self.inner).into_vec();
        let name_start = bytes.iter().rposition(|&b| b == b'/').map_or(0, |i| i + 1);
        if let Some(dot) = bytes[name_start..].iter().rposition(|&b| b == b'.') {
            if dot != 0 {
                bytes.truncate(name_start + dot);
            }
        }
        if !ext_bytes.is_empty() {
            bytes.push(b'.');
            bytes.extend_from_slice(ext_bytes);
        }
        self.inner = OsString::from_vec(bytes);
        true
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}

impl Deref for PathBuf {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.as_path()
    }
}

impl Borrow<Path> for PathBuf {
    fn borrow(&self) -> &Path {
        self.as_path()
    }
}

impl AsRef<Path> for PathBuf {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl AsRef<OsStr> for PathBuf {
    fn as_ref(&self) -> &OsStr {
        self.inner.as_os_str()
    }
}

impl From<OsString> for PathBuf {
    fn from(s: OsString) -> PathBuf {
        PathBuf { inner: s }
    }
}

impl From<String> for PathBuf {
    fn from(s: String) -> PathBuf {
        PathBuf { inner: OsString::from(s) }
    }
}

impl<T: ?Sized + AsRef<OsStr>> From<&T> for PathBuf {
    fn from(s: &T) -> PathBuf {
        PathBuf { inner: s.as_ref().to_os_string() }
    }
}

impl<'a> From<Cow<'a, Path>> for PathBuf {
    fn from(p: Cow<'a, Path>) -> PathBuf {
        p.into_owned()
    }
}

impl<P: AsRef<Path>> FromIterator<P> for PathBuf {
    fn from_iter<I: IntoIterator<Item = P>>(iter: I) -> PathBuf {
        let mut buf = PathBuf::new();
        for p in iter {
            buf.push(p);
        }
        buf
    }
}

impl<P: AsRef<Path>> Extend<P> for PathBuf {
    fn extend<I: IntoIterator<Item = P>>(&mut self, iter: I) {
        for p in iter {
            self.push(p);
        }
    }
}

impl PartialEq<Path> for PathBuf {
    fn eq(&self, other: &Path) -> bool {
        self.as_path() == other
    }
}
impl PartialEq<&Path> for PathBuf {
    fn eq(&self, other: &&Path) -> bool {
        self.as_path() == *other
    }
}
impl PartialEq<PathBuf> for Path {
    fn eq(&self, other: &PathBuf) -> bool {
        self == other.as_path()
    }
}
impl PartialEq<PathBuf> for &Path {
    fn eq(&self, other: &PathBuf) -> bool {
        *self == other.as_path()
    }
}

impl fmt::Debug for PathBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_path(), f)
    }
}

impl From<&Path> for Box<Path> {
    fn from(value: &Path) -> Self {
        let os: Box<OsStr> = Box::from(value.as_os_str());
        unsafe { Box::from_raw(Box::into_raw(os) as *mut Path) }
    }
}

impl From<PathBuf> for Box<Path> {
    fn from(value: PathBuf) -> Self {
        let os: Box<OsStr> = Box::from(value.into_os_string());
        unsafe { Box::from_raw(Box::into_raw(os) as *mut Path) }
    }
}

impl From<&Path> for alloc_crate::sync::Arc<Path> {
    fn from(value: &Path) -> Self {
        use alloc_crate::sync::Arc;
        let os: Arc<OsStr> = Arc::from(value.as_os_str());
        unsafe { Arc::from_raw(Arc::into_raw(os) as *const Path) }
    }
}

impl From<PathBuf> for alloc_crate::sync::Arc<Path> {
    fn from(value: PathBuf) -> Self {
        Self::from(value.as_path())
    }
}

impl Clone for Box<Path> {
    fn clone(&self) -> Self {
        Self::from(&**self)
    }
}
