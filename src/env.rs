//! Environment variables and the working directory.
//!
//! Paths and environment values are bytes on this platform, not text. `std` models them as
//! `OsString` to stay honest about that on Windows too; here they are `Vec<u8>`, and the
//! `String` conversions are offered separately so a caller that genuinely needs text has to say
//! so and handle the failure.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::libc_lite as libc;
use crate::thread::Mutex;

/// In-process environment changes. A missing value masks a base process variable.
pub type Overrides = BTreeMap<Vec<u8>, Option<Vec<u8>>>;

static OVERRIDES: Mutex<Overrides> = Mutex::new(BTreeMap::new());

/// Atomically install a new override table, returning the previous table.
pub fn replace_overrides(overrides: Overrides) -> Overrides {
    for (name, value) in overrides.iter() {
        validate_override(name, value.as_ref().map(|v| v.as_slice()));
    }
    core::mem::replace(&mut *OVERRIDES.lock(), overrides)
}

/// Remove all overrides, restoring the base process environment.
pub fn clear_overrides() {
    replace_overrides(BTreeMap::new());
}

/// Restore the previous overrides when this scope ends.
pub struct ScopedOverrides(Overrides);

impl Drop for ScopedOverrides {
    fn drop(&mut self) {
        replace_overrides(core::mem::take(&mut self.0));
    }
}

/// Preserve the current overrides across a scope (including unwinding, where supported).
/// Scopes are process-wide and must not overlap across threads.
pub fn scoped_overrides() -> ScopedOverrides {
    ScopedOverrides(OVERRIDES.lock().clone())
}

/// Install scoped overrides and restore the previous table on drop.
pub fn replace_scoped_overrides(overrides: Overrides) -> ScopedOverrides {
    ScopedOverrides(replace_overrides(overrides))
}

fn validate_override(name: &[u8], value: Option<&[u8]>) {
    assert!(!name.is_empty() && !name.contains(&0) && !name.contains(&b'='));
    assert!(value.map_or(true, |v| !v.contains(&0)));
}

/// Set or mask a raw environment key without mutating libc's environment.
pub fn set_override(name: &[u8], value: Option<&[u8]>) {
    validate_override(name, value);
    OVERRIDES.lock().insert(name.to_vec(), value.map(|v| v.to_vec()));
}

/// The raw bytes of an environment variable, or `None` if it is unset.
///
/// This is `std::env::var_os`. The name is the same because the semantics are: unset and
/// "set to nothing" are different, and callers deciding on a `-Z` flag rely on that.
pub fn var_os(name: &str) -> Option<Vec<u8>> {
    var_os_bytes(name.as_bytes())
}

/// Look up a raw environment key, including non-UTF-8 keys.
pub fn var_os_bytes(name: &[u8]) -> Option<Vec<u8>> {
    if name.is_empty() || name.contains(&0) || name.contains(&b'=') {
        return None;
    }
    if let Some(value) = OVERRIDES.lock().get(name) {
        return value.clone();
    }
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::startup::getenv_vec(name)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        let _ = name;
        None
    }
    #[cfg(target_os = "windows")]
    {
        let mut wname = libc::str_to_wide_nul(core::str::from_utf8(name).ok()?);
        let needed = unsafe { libc::win32::GetEnvironmentVariableW(wname.as_ptr(), core::ptr::null_mut(), 0) };
        if needed == 0 {
            let _ = &mut wname;
            return None;
        }
        let mut buf = alloc::vec![0u16; needed as usize];
        let got = unsafe {
            libc::win32::GetEnvironmentVariableW(wname.as_ptr(), buf.as_mut_ptr(), needed)
        };
        if got == 0 || got as usize >= buf.len() {
            return None;
        }
        Some(libc::wide_to_utf8(&buf[..got as usize]))
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        let bytes = name;
        let p = if bytes.len() < 128 {
            let mut stack_buf = [0u8; 128];
            stack_buf[..bytes.len()].copy_from_slice(bytes);
            unsafe { libc::getenv(stack_buf.as_ptr().cast()) }
        } else {
            let mut c = Vec::with_capacity(bytes.len() + 1);
            c.extend_from_slice(bytes);
            c.push(0);
            unsafe { libc::getenv(c.as_ptr().cast()) }
        };
        if p.is_null() {
            return None;
        }
        let mut out = Vec::new();
        let mut i = 0isize;
        loop {
            let b = unsafe { *p.offset(i) } as u8;
            if b == 0 {
                break;
            }
            out.push(b);
            i += 1;
        }
        Some(out)
    }
}

/// The value of an environment variable as UTF-8.
///
/// `None` covers both "unset" and "set to bytes that are not UTF-8". `std::env::var`
/// distinguishes those with `VarError`; no caller here does anything different for the second
/// case, so the distinction is dropped rather than carried.
pub fn var(name: &str) -> Option<String> {
    let bytes = var_os(name)?;
    if core::str::from_utf8(&bytes).is_ok() {
        Some(unsafe { String::from_utf8_unchecked(bytes) })
    } else {
        None
    }
}

/// Set a variable in the in-process environment.
pub fn set_var(name: &str, value: &str) {
    set_var_bytes(name.as_bytes(), value.as_bytes());
}

/// Mask a variable in the in-process environment.
pub fn remove_var(name: &str) {
    remove_var_bytes(name.as_bytes());
}

/// Mask a raw environment key.
pub fn remove_var_bytes(name: &[u8]) {
    set_override(name, None);
}

#[cfg(not(target_os = "windows"))]
fn zero_bytes(len: usize) -> Vec<u8> {
    let mut buf = Vec::with_capacity(len);
    let mut i = 0;
    while i < len {
        buf.push(0);
        i += 1;
    }
    buf
}

fn find_byte(mut bytes: &[u8], needle: u8) -> usize {
    let len = bytes.len();
    let mut found = len;
    let mut index = 0;
    while index < len {
        if found == len && bytes[index] == needle {
            found = index;
        }
        index += 1;
    }
    bytes = &bytes[..];
    let _ = bytes.len();
    found
}

fn leading_colons(mut bytes: &[u8]) -> usize {
    let len = bytes.len();
    let mut skip = len;
    let mut index = 0;
    while index < len {
        if skip == len && bytes[index] != b':' {
            skip = index;
        }
        index += 1;
    }
    bytes = &bytes[..];
    let _ = bytes.len();
    skip
}

/// The process working directory, as bytes.
pub fn current_dir() -> Option<Vec<u8>> {
    #[cfg(target_os = "windows")]
    {
        let needed = unsafe { libc::win32::GetCurrentDirectoryW(0, core::ptr::null_mut()) };
        if needed == 0 {
            return None;
        }
        let mut buf = alloc::vec![0u16; needed as usize];
        let got = unsafe { libc::win32::GetCurrentDirectoryW(needed, buf.as_mut_ptr()) };
        if got == 0 || got as usize >= buf.len() {
            return None;
        }
        let mut utf8 = libc::wide_to_utf8(&buf[..got as usize]);
        for b in &mut utf8 {
            if *b == b'\\' {
                *b = b'/';
            }
        }
        Some(utf8)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut buf = zero_bytes(4096);
        let p = unsafe { libc::getcwd(buf.as_mut_ptr().cast(), buf.len()) };
        if p.is_null() {
            return None;
        }
        let end = find_byte(buf.as_slice(), 0);
        if end == buf.len() {
            return None;
        }
        buf.truncate(end);
        Some(buf)
    }
}

/// The path of the running executable.
///
/// Platform-specific because there is no portable call for it: macOS has
/// `_NSGetExecutablePath`, Linux has `/proc/self/exe`. `std` hides that behind one function and
/// so does this, but the two implementations are genuinely different and neither is a fallback
/// for the other.
pub fn current_exe() -> Option<Vec<u8>> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        let mut buf = zero_bytes(4096);
        let filled = ::libc_rs::fs::readlink(b"/proc/self/exe", &mut buf).ok()?;
        let len = filled.len();
        if len == 0 {
            return None;
        }
        buf.truncate(len);
        Some(buf)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        None
    }
    #[cfg(all(not(any(target_os = "none", target_os = "uefi")), target_os = "macos"))]
    {
        unsafe extern "C" {
            fn _NSGetExecutablePath(buf: *mut libc::c_char, size: *mut u32) -> libc::c_int;
        }
        let mut size: u32 = 0;
        let _ = unsafe { _NSGetExecutablePath(core::ptr::null_mut(), &mut size) };
        let mut buf = zero_bytes(size as usize);
        if unsafe { _NSGetExecutablePath(buf.as_mut_ptr().cast(), &mut size) } != 0 {
            return None;
        }
        let end = find_byte(buf.as_slice(), 0);
        if end == buf.len() {
            return None;
        }
        buf.truncate(end);
        Some(buf)
    }
    #[cfg(target_os = "windows")]
    {
        let mut buf = alloc::vec![0u16; 32768];
        let got = unsafe {
            libc::win32::GetModuleFileNameW(
                core::ptr::null_mut(),
                buf.as_mut_ptr(),
                buf.len() as u32,
            )
        };
        if got == 0 || got as usize >= buf.len() {
            return None;
        }
        let mut utf8 = libc::wide_to_utf8(&buf[..got as usize]);
        for b in &mut utf8 {
            if *b == b'\\' {
                *b = b'/';
            }
        }
        Some(utf8)
    }
    #[cfg(all(not(any(target_os = "none", target_os = "uefi", target_os = "windows")), not(target_os = "macos")))]
    {
        let mut buf = zero_bytes(4096);
        let n = unsafe {
            libc::readlink(c"/proc/self/exe".as_ptr(), buf.as_mut_ptr().cast(), buf.len())
        };
        if n <= 0 {
            return None;
        }
        buf.truncate(n as usize);
        Some(buf)
    }
}

#[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
#[inline(never)]
pub(crate) unsafe fn cstr_to_vec(p: *const libc::c_char) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0isize;
    loop {
        let b = unsafe { *p.offset(i) } as u8;
        if b == 0 {
            break;
        }
        out.push(b);
        i += 1;
    }
    out
}

/// The directory for temporary files.
///
/// `TMPDIR` if set, else `/tmp`. This is what `std::env::temp_dir` does on Unix.
pub fn temp_dir() -> Vec<u8> {
    #[cfg(target_os = "windows")]
    {
        let mut buf = alloc::vec![0u16; 512];
        let got = unsafe { libc::win32::GetTempPathW(buf.len() as u32, buf.as_mut_ptr()) };
        if got > 0 && (got as usize) < buf.len() {
            let mut utf8 = libc::wide_to_utf8(&buf[..got as usize]);
            for b in &mut utf8 {
                if *b == b'\\' {
                    *b = b'/';
                }
            }
            while utf8.len() > 3 && utf8.last() == Some(&b'/') {
                utf8.pop();
            }
            return utf8;
        }
        return var_os("TEMP")
            .or_else(|| var_os("TMP"))
            .unwrap_or_else(|| b"C:/Windows/Temp".to_vec());
    }
    #[cfg(not(target_os = "windows"))]
    match var_os("TMPDIR") {
        Some(v) => {
            if v.is_empty() {
                b"/tmp".to_vec()
            } else {
                v
            }
        }
        None => b"/tmp".to_vec(),
    }
}

/// Split a `PATH`-style variable on `:`.
///
/// Empty entries are dropped. `std::env::split_paths` keeps them and treats an empty entry as
/// the current directory, which is a shell convention no caller here relies on and a surprising
/// way to search `.` by accident.
struct SplitPaths<'a> {
    rest: &'a [u8],
}

impl<'a> Iterator for SplitPaths<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        let sep = if cfg!(target_os = "windows") { b';' } else { b':' };
        while self.rest.first() == Some(&sep) {
            self.rest = &self.rest[1..];
        }
        let _ = leading_colons;
        if self.rest.is_empty() {
            return None;
        }
        let end = find_byte(self.rest, sep);
        let (item, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some(item)
    }
}

pub fn split_paths(value: &[u8]) -> impl Iterator<Item = &[u8]> {
    SplitPaths { rest: value }
}

#[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
#[inline(never)]
pub(crate) unsafe fn cstr_table_at(
    table: *const *const libc::c_char,
    index: usize,
) -> *const libc::c_char {
    let byte_offset = index * core::mem::size_of::<*const libc::c_char>();
    let slot = unsafe { table.cast::<u8>().add(byte_offset).cast::<*const libc::c_char>() };
    unsafe { *slot }
}

#[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
unsafe fn copy_bytes(pair: (*mut u8, *const u8), len: usize) {
    let (dst, src) = pair;
    let mut copied = 0;
    while copied < len {
        unsafe { *dst.add(copied) = *src.add(copied) };
        copied += 1;
    }
}

#[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
unsafe fn step_push_cstr(
    table: *const *const libc::c_char,
    index: usize,
    out: &mut Vec<Vec<u8>>,
) -> bool {
    let p = unsafe { cstr_table_at(table, index) };
    if p.is_null() {
        return false;
    }
    let item = unsafe { cstr_to_vec(p) };
    let len = out.len();
    out.reserve(1);
    let byte_offset = len * core::mem::size_of::<Vec<u8>>();
    let dst = unsafe { out.as_mut_ptr().cast::<u8>().add(byte_offset) };
    let src = core::ptr::from_ref(&item).cast::<u8>();
    unsafe { copy_bytes((dst, src), core::mem::size_of::<Vec<u8>>()) };
    core::mem::forget(item);
    unsafe { out.set_len(len + 1) };
    true
}

/// The process's command-line arguments.
///
/// Platform-specific, like [`current_exe`], and for the same reason: there is no portable call.
/// macOS exposes the real `argv` through `_NSGetArgv`; Linux has it NUL-separated in
/// `/proc/self/cmdline`.
///
/// This is what a `main` would have been handed. It is read from the OS rather than captured at
/// startup, so a caller deep in the compiler can ask without an entry point having stashed it.
pub fn args() -> Vec<Vec<u8>> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::startup::args_vec()
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        Vec::new()
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        let mut out = Vec::new();
        #[cfg(target_os = "macos")]
        {
            unsafe extern "C" {
                fn _NSGetArgc() -> *mut libc::c_int;
                fn _NSGetArgv() -> *mut *mut *mut libc::c_char;
            }
            unsafe {
                let argc = *_NSGetArgc();
                let argv = *_NSGetArgv();
                if argv.is_null() || argc <= 0 {
                    return out;
                }
                let table = argv as *const *const libc::c_char;
                let count = argc as usize;
                let mut i = 0usize;
                while i < count {
                    let _ = step_push_cstr(table, i, &mut out);
                    i += 1;
                }
            }
        }
        #[cfg(target_os = "windows")]
        {
            let p = unsafe { libc::win32::GetCommandLineW() };
            if !p.is_null() {
                let mut len = 0usize;
                while unsafe { *p.add(len) } != 0 {
                    len += 1;
                }
                let wide = unsafe { core::slice::from_raw_parts(p, len) };
                let bytes = libc::wide_to_utf8(wide);
                let mut i = 0usize;
                while i < bytes.len() {
                    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                        i += 1;
                    }
                    if i >= bytes.len() {
                        break;
                    }
                    let mut arg = Vec::new();
                    let mut in_quotes = false;
                    while i < bytes.len() {
                        let b = bytes[i];
                        if !in_quotes && (b == b' ' || b == b'\t') {
                            break;
                        }
                        if b == b'"' {
                            in_quotes = !in_quotes;
                        } else {
                            arg.push(b);
                        }
                        i += 1;
                    }
                    out.push(arg);
                }
            }
        }
        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        {
            if let Ok(raw) = crate::file::read("/proc/self/cmdline") {
                // Trailing NUL means a trailing empty split, which is not an argument.
                for arg in raw.split(|&b| b == 0) {
                    if !arg.is_empty() {
                        out.push(arg.to_vec());
                    }
                }
            }
        }
        out
    }
}

/// Set a variable to raw bytes in the in-process environment.
pub fn set_var_bytes(name: &[u8], value: &[u8]) {
    set_override(name, Some(value));
}

#[cfg(all(not(any(target_os = "none", target_os = "uefi")), not(target_os = "windows")))]
pub(crate) unsafe fn raw_environ_ptr() -> *const *const libc::c_char {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn _NSGetEnviron() -> *mut *const *const libc::c_char;
        }
        unsafe { *_NSGetEnviron() }
    }
    #[cfg(not(target_os = "macos"))]
    {
        unsafe extern "C" {
            static environ: *const *const libc::c_char;
        }
        unsafe { environ }
    }
}

/// Every environment variable as a raw `KEY=VALUE` entry.
///
/// For building a child's environment: [`crate::command::Command::env`] starts from this and
/// overrides entries in it, because a child that inherits nothing loses `PATH`, `HOME` and
/// everything a toolchain reads, and a child that inherits blindly cannot be given anything.
///
/// The base process environment merged with the current in-process overrides.
pub fn environ() -> Vec<Vec<u8>> {
    let overrides = OVERRIDES.lock();
    let mut entries = base_environ();
    entries.retain(|entry| {
        entry.iter().position(|&b| b == b'=')
            .map_or(true, |eq| !overrides.contains_key(&entry[..eq]))
    });
    for (key, value) in overrides.iter() {
        if let Some(value) = value {
            let mut entry = key.clone();
            entry.push(b'=');
            entry.extend_from_slice(value);
            entries.push(entry);
        }
    }
    entries
}

fn base_environ() -> Vec<Vec<u8>> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::startup::environ_vec()
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        Vec::new()
    }
    #[cfg(target_os = "windows")]
    {
        let mut out = Vec::new();
        let p = unsafe { libc::win32::GetEnvironmentStringsW() };
        if p.is_null() {
            return out;
        }
        let mut off = 0usize;
        loop {
            let mut len = 0usize;
            while unsafe { *p.add(off + len) } != 0 {
                len += 1;
            }
            if len == 0 {
                break;
            }
            let wide = unsafe { core::slice::from_raw_parts(p.add(off), len) };
            if wide[0] != b'=' as u16 {
                out.push(libc::wide_to_utf8(wide));
            }
            off += len + 1;
        }
        unsafe { libc::win32::FreeEnvironmentStringsW(p) };
        out
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        let mut out = Vec::new();
        let envp = unsafe { raw_environ_ptr() };
        if envp.is_null() {
            return out;
        }
        let mut i = 0usize;
        loop {
            if !unsafe { step_push_cstr(envp, i, &mut out) } {
                break;
            }
            i += 1;
        }
        out
    }
}
