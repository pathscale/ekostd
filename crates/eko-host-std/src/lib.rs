//! Thin `std` facade over `core`, `alloc`, and `eko` (`ekostd`) for host proc-macro servers
//! and build scripts compiled by EKO.
//!
//! Zero dependency on upstream Rust `std`, `unwind`, or crates.io `libc`. All OS operations
//! delegate directly to `eko` under `panic = "abort"`.

#![no_std]
#![allow(dead_code, unused_imports)]

extern crate alloc as alloc_crate;
extern crate eko;
#[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
extern crate libc_rs;

#[path = "collections.rs"]
mod collections_impl;

pub mod collections {
    pub use crate::collections_impl::*;
    pub use alloc_crate::collections::{linked_list, LinkedList};
}
pub mod env;
pub mod ffi;
pub mod fs;
pub mod io;
pub mod os;
pub mod path;
pub mod process;
pub mod sync;
pub mod thread;

pub use core::any;

#[doc(hidden)]
#[inline]
pub fn __aarch64_feature_detected(feature: &str) -> bool {
    eko::cpu::aarch64_feature_detected(feature)
}

#[doc(hidden)]
#[inline]
pub fn __x86_feature_detected(feature: &str) -> bool {
    eko::cpu::x86_feature_detected(feature)
}

#[macro_export]
macro_rules! is_aarch64_feature_detected {
    ($feat:tt $(,)?) => {
        cfg!(target_feature = $feat) || $crate::__aarch64_feature_detected($feat)
    };
}

#[macro_export]
macro_rules! is_x86_feature_detected {
    ($feat:tt $(,)?) => {
        cfg!(target_feature = $feat) || $crate::__x86_feature_detected($feat)
    };
}

pub mod arch {
    pub use core::arch::*;
    pub use crate::is_aarch64_feature_detected;
    pub use crate::is_x86_feature_detected;
}
pub use core::array;
pub mod ascii {
    pub use core::ascii::*;

    pub trait AsciiExt {
        type Owned;
        fn is_ascii(&self) -> bool;
        fn to_ascii_uppercase(&self) -> Self::Owned;
        fn to_ascii_lowercase(&self) -> Self::Owned;
        fn eq_ignore_ascii_case(&self, other: &Self) -> bool;
        fn make_ascii_uppercase(&mut self);
        fn make_ascii_lowercase(&mut self);
    }

    impl AsciiExt for str {
        type Owned = alloc_crate::string::String;
        fn is_ascii(&self) -> bool { str::is_ascii(self) }
        fn to_ascii_uppercase(&self) -> Self::Owned { str::to_ascii_uppercase(self) }
        fn to_ascii_lowercase(&self) -> Self::Owned { str::to_ascii_lowercase(self) }
        fn eq_ignore_ascii_case(&self, other: &Self) -> bool { str::eq_ignore_ascii_case(self, other) }
        fn make_ascii_uppercase(&mut self) { str::make_ascii_uppercase(self); }
        fn make_ascii_lowercase(&mut self) { str::make_ascii_lowercase(self); }
    }

    impl AsciiExt for [u8] {
        type Owned = alloc_crate::vec::Vec<u8>;
        fn is_ascii(&self) -> bool { <[u8]>::is_ascii(self) }
        fn to_ascii_uppercase(&self) -> Self::Owned { <[u8]>::to_ascii_uppercase(self) }
        fn to_ascii_lowercase(&self) -> Self::Owned { <[u8]>::to_ascii_lowercase(self) }
        fn eq_ignore_ascii_case(&self, other: &Self) -> bool { <[u8]>::eq_ignore_ascii_case(self, other) }
        fn make_ascii_uppercase(&mut self) { <[u8]>::make_ascii_uppercase(self); }
        fn make_ascii_lowercase(&mut self) { <[u8]>::make_ascii_lowercase(self); }
    }

    impl AsciiExt for u8 {
        type Owned = u8;
        fn is_ascii(&self) -> bool { u8::is_ascii(self) }
        fn to_ascii_uppercase(&self) -> u8 { u8::to_ascii_uppercase(self) }
        fn to_ascii_lowercase(&self) -> u8 { u8::to_ascii_lowercase(self) }
        fn eq_ignore_ascii_case(&self, other: &u8) -> bool { u8::eq_ignore_ascii_case(self, other) }
        fn make_ascii_uppercase(&mut self) { u8::make_ascii_uppercase(self); }
        fn make_ascii_lowercase(&mut self) { u8::make_ascii_lowercase(self); }
    }

    impl AsciiExt for char {
        type Owned = char;
        fn is_ascii(&self) -> bool { char::is_ascii(self) }
        fn to_ascii_uppercase(&self) -> char { char::to_ascii_uppercase(self) }
        fn to_ascii_lowercase(&self) -> char { char::to_ascii_lowercase(self) }
        fn eq_ignore_ascii_case(&self, other: &char) -> bool { char::eq_ignore_ascii_case(self, other) }
        fn make_ascii_uppercase(&mut self) { char::make_ascii_uppercase(self); }
        fn make_ascii_lowercase(&mut self) { char::make_ascii_lowercase(self); }
    }
}
pub use core::cell;
pub use core::char;
pub use core::clone;
pub use core::cmp;
pub use core::convert;
pub use core::default;
pub use core::error;
pub use core::future;
pub use core::hint;
pub use core::iter;
pub use core::marker;
pub use core::mem;
pub mod net {
    pub use core::net::*;
    pub use eko::net::{Incoming, Shutdown, TcpListener, TcpStream, UdpSocket};

    pub trait ToSocketAddrs {
        type Iter: core::iter::Iterator<Item = SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter>;
    }

    impl ToSocketAddrs for SocketAddr {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(*self).into_iter())
        }
    }

    impl ToSocketAddrs for SocketAddrV4 {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(SocketAddr::V4(*self)).into_iter())
        }
    }

    impl ToSocketAddrs for SocketAddrV6 {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(SocketAddr::V6(*self)).into_iter())
        }
    }

    impl ToSocketAddrs for (IpAddr, u16) {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(SocketAddr::new(self.0, self.1)).into_iter())
        }
    }

    impl ToSocketAddrs for (Ipv4Addr, u16) {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(SocketAddr::V4(SocketAddrV4::new(self.0, self.1))).into_iter())
        }
    }

    impl ToSocketAddrs for (Ipv6Addr, u16) {
        type Iter = core::option::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(Some(SocketAddr::V6(SocketAddrV6::new(self.0, self.1, 0, 0))).into_iter())
        }
    }

    impl<'a> ToSocketAddrs for &'a [SocketAddr] {
        type Iter = core::iter::Cloned<core::slice::Iter<'a, SocketAddr>>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            Ok(self.iter().cloned())
        }
    }

    impl ToSocketAddrs for (&str, u16) {
        type Iter = alloc_crate::vec::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            if let Ok(ip) = self.0.parse::<IpAddr>() {
                return Ok(alloc_crate::vec![SocketAddr::new(ip, self.1)].into_iter());
            }
            if self.0 == "localhost" {
                return Ok(alloc_crate::vec![
                    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, self.1)),
                    SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, self.1, 0, 0)),
                ]
                .into_iter());
            }
            Err(crate::io::Error::new(
                crate::io::ErrorKind::Unsupported,
                "DNS hostname resolution requires nagoya::reactor::resolve",
            ))
        }
    }

    impl ToSocketAddrs for (alloc_crate::string::String, u16) {
        type Iter = alloc_crate::vec::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            (self.0.as_str(), self.1).to_socket_addrs()
        }
    }

    impl ToSocketAddrs for str {
        type Iter = alloc_crate::vec::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            if let Ok(sa) = self.parse::<SocketAddr>() {
                return Ok(alloc_crate::vec![sa].into_iter());
            }
            if let Some((host, port_s)) = self.rsplit_once(':') {
                if let Ok(port) = port_s.parse::<u16>() {
                    let host = host
                        .strip_prefix('[')
                        .and_then(|h| h.strip_suffix(']'))
                        .unwrap_or(host);
                    return (host, port).to_socket_addrs();
                }
            }
            Err(crate::io::Error::new(
                crate::io::ErrorKind::InvalidInput,
                "invalid socket address",
            ))
        }
    }

    impl ToSocketAddrs for alloc_crate::string::String {
        type Iter = alloc_crate::vec::IntoIter<SocketAddr>;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            self.as_str().to_socket_addrs()
        }
    }

    impl<T: ToSocketAddrs + ?Sized> ToSocketAddrs for &T {
        type Iter = T::Iter;
        fn to_socket_addrs(&self) -> crate::io::Result<Self::Iter> {
            (**self).to_socket_addrs()
        }
    }
}
pub use core::num;
pub use core::ops;
pub use core::option;
pub use core::pin;
pub use core::primitive;
pub use core::ptr;
pub use core::result;
pub use core::task;

pub use core::{f32, f64, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize};

pub mod alloc {
    pub use alloc_crate::alloc::*;
}

pub mod borrow {
    pub use alloc_crate::borrow::*;
    pub use core::borrow::*;
}

pub use alloc_crate::boxed;
pub use alloc_crate::fmt;
pub use alloc_crate::rc;
pub use alloc_crate::str;
pub use alloc_crate::string;

pub mod vec {
    pub use alloc_crate::vec::*;
}

pub mod slice {
    pub use alloc_crate::slice::*;
    pub use core::slice::*;
}

/// Internal re-export of `core` for macro hygiene across all editions.
#[doc(hidden)]
pub use core as __core;

/// Internal helpers for `print!`/`println!`/`eprint!`/`eprintln!` macro expansions so caller
/// crates never need `eko` in their extern prelude.
#[doc(hidden)]
pub mod __eko_print {
    #[inline]
    pub fn emit(fd: i32, args: core::fmt::Arguments<'_>) {
        eko::print::emit(fd, args);
    }

    #[inline]
    pub fn write_fd(fd: i32, bytes: &[u8]) {
        eko::print::write_fd(fd, bytes);
    }
}

#[cfg(all(target_arch = "aarch64", target_os = "none"))]
#[doc(hidden)]
pub mod __eko_none_rt {
    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn __eko_std_none_init(sp: *const u64) {
        unsafe {
            ::libc_rs::startup::init_from_stack(sp);
            ::libc_rs::thread::init_main_thread_tls();
            let ignore = ::libc_rs::process::KernelSigAction {
                sa_handler: ::libc_rs::process::SIG_IGN,
                sa_flags: 0,
                sa_restorer: 0,
                sa_mask: ::libc_rs::process::KernelSigSet { bits: [0] },
            };
            let _ = ::libc_rs::process::rt_sigaction_raw(
                ::libc_rs::process::SIGPIPE,
                core::ptr::from_ref(&ignore).cast::<u8>(),
                core::ptr::null_mut(),
                ::libc_rs::process::KERNEL_SIGSET_BYTES,
            );
        }
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub extern "C" fn __eko_std_none_exit(code: i32) -> ! {
        ::libc_rs::process::exit_group(code)
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub extern "C" fn __eko_std_none_abort() -> ! {
        ::libc_rs::process::abort()
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn __eko_std_none_alloc(size: usize, align: usize) -> *mut u8 {
        let layout = unsafe { core::alloc::Layout::from_size_align_unchecked(size, align) };
        unsafe { core::alloc::GlobalAlloc::alloc(&::eko::heap::Malloc, layout) }
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn __eko_std_none_dealloc(ptr: *mut u8, size: usize, align: usize) {
        let layout = unsafe { core::alloc::Layout::from_size_align_unchecked(size, align) };
        unsafe { core::alloc::GlobalAlloc::dealloc(&::eko::heap::Malloc, ptr, layout) }
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn __eko_std_none_realloc(
        ptr: *mut u8,
        old_size: usize,
        align: usize,
        new_size: usize,
    ) -> *mut u8 {
        let layout = unsafe { core::alloc::Layout::from_size_align_unchecked(old_size, align) };
        unsafe { core::alloc::GlobalAlloc::realloc(&::eko::heap::Malloc, ptr, layout, new_size) }
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn __eko_std_none_alloc_zeroed(size: usize, align: usize) -> *mut u8 {
        let layout = unsafe { core::alloc::Layout::from_size_align_unchecked(size, align) };
        unsafe { core::alloc::GlobalAlloc::alloc_zeroed(&::eko::heap::Malloc, layout) }
    }
}

#[macro_export]
macro_rules! vec {
    () => {
        $crate::vec::Vec::new()
    };
    ($elem:expr; $n:expr) => {
        $crate::vec::Vec::from_elem($elem, $n)
    };
    ($($item:expr),+ $(,)?) => {
        <[_]>::into_vec($crate::boxed::Box::new([$($item),+]))
    };
}

#[macro_export]
macro_rules! format {
    ($($arg:tt)*) => {{
        $crate::fmt::format($crate::__core::format_args!($($arg)*))
    }};
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::__eko_print::emit(1, $crate::__core::format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {{
        $crate::__eko_print::write_fd(1, b"\n");
    }};
    ($($arg:tt)*) => {{
        $crate::__eko_print::emit(1, $crate::__core::format_args!($($arg)*));
        $crate::__eko_print::write_fd(1, b"\n");
    }};
}

#[macro_export]
macro_rules! eprint {
    ($($arg:tt)*) => {{
        $crate::__eko_print::emit(2, $crate::__core::format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! eprintln {
    () => {{
        $crate::__eko_print::write_fd(2, b"\n");
    }};
    ($($arg:tt)*) => {{
        $crate::__eko_print::emit(2, $crate::__core::format_args!($($arg)*));
        $crate::__eko_print::write_fd(2, b"\n");
    }};
}

#[macro_export]
macro_rules! dbg {
    () => {
        $crate::eprintln!(
            "[{}:{}:{}]",
            $crate::__core::file!(),
            $crate::__core::line!(),
            $crate::__core::column!()
        )
    };
    ($val:expr $(,)?) => {
        match $val {
            tmp => {
                $crate::eprintln!(
                    "[{}:{}:{}] {} = {:#?}",
                    $crate::__core::file!(),
                    $crate::__core::line!(),
                    $crate::__core::column!(),
                    $crate::__core::stringify!($val),
                    &tmp
                );
                tmp
            }
        }
    };
    ($($val:expr),+ $(,)?) => {
        ($($crate::dbg!($val)),+,)
    };
}

#[macro_export]
macro_rules! thread_local {
    () => {};
    ($(#[$attr:meta])* $vis:vis static $name:ident: $ty:ty = const { $init:expr }; $($rest:tt)*) => {
        $(#[$attr])*
        $vis static $name: $crate::thread::LocalKey<$ty> =
            $crate::thread::LocalKey::new(|| $init);
        $crate::thread_local!($($rest)*);
    };
    ($(#[$attr:meta])* $vis:vis static $name:ident: $ty:ty = const { $init:expr }) => {
        $(#[$attr])*
        $vis static $name: $crate::thread::LocalKey<$ty> =
            $crate::thread::LocalKey::new(|| $init);
    };
    ($(#[$attr:meta])* $vis:vis static $name:ident: $ty:ty = $init:expr; $($rest:tt)*) => {
        $(#[$attr])*
        $vis static $name: $crate::thread::LocalKey<$ty> =
            $crate::thread::LocalKey::new(|| $init);
        $crate::thread_local!($($rest)*);
    };
    ($(#[$attr:meta])* $vis:vis static $name:ident: $ty:ty = $init:expr) => {
        $(#[$attr])*
        $vis static $name: $crate::thread::LocalKey<$ty> =
            $crate::thread::LocalKey::new(|| $init);
    };
}

#[macro_export]
macro_rules! panic {
    () => {
        $crate::__core::panic::panic_fmt($crate::__core::format_args!("explicit panic"))
    };
    ($($arg:tt)+) => {
        $crate::__core::panic::panic_fmt($crate::__core::format_args!($($arg)+))
    };
}

pub use core::{
    assert, assert_eq, assert_ne, cfg, column, compile_error, concat, debug_assert,
    debug_assert_eq, debug_assert_ne, derive, env, file, format_args, global_allocator, include,
    include_bytes, include_str, line, matches, module_path, option_env, stringify, test,
    r#try, todo, unimplemented, unreachable, write, writeln,
};

pub mod prelude {
    pub mod v1 {
        pub use alloc_crate::borrow::ToOwned;
        pub use alloc_crate::boxed::Box;
        pub use alloc_crate::string::{String, ToString};
        pub use alloc_crate::vec::Vec;
        pub use core::prelude::v1::*;
        pub use crate::ffi::OsStrJoin as _;
        pub use crate::{dbg, eprint, eprintln, format, print, println, thread_local, vec};
    }

    pub mod rust_2015 {
        pub use super::v1::*;
    }

    pub mod rust_2018 {
        pub use super::v1::*;
    }

    pub mod rust_2021 {
        pub use super::v1::*;
    }

    pub mod rust_2024 {
        pub use super::v1::*;
        pub use core::future::{Future, IntoFuture};
    }
}

pub mod hash {
    pub use core::hash::*;

    /// Deterministic 64-bit FNV-1a hasher with splitmix64 avalanche finalization.
    #[derive(Clone, Debug)]
    pub struct DefaultHasher {
        state: u64,
    }

    impl DefaultHasher {
        pub fn new() -> DefaultHasher {
            DefaultHasher { state: 0xcbf2_9ce4_8422_2325 }
        }
    }

    impl Default for DefaultHasher {
        fn default() -> DefaultHasher {
            DefaultHasher::new()
        }
    }

    impl Hasher for DefaultHasher {
        #[inline]
        fn finish(&self) -> u64 {
            let mut z = self.state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        #[inline]
        fn write(&mut self, bytes: &[u8]) {
            let mut h = self.state;
            for &b in bytes {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            self.state = h;
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub struct RandomState {
        seed: u64,
    }

    impl RandomState {
        pub fn new() -> RandomState {
            static NEXT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
            let nonce = NEXT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            let mut seed = [0u8; 8];
            if let Ok(mut file) = crate::fs::File::open("/dev/urandom") {
                if crate::io::Read::read_exact(&mut file, &mut seed).is_ok() {
                    return RandomState { seed: u64::from_ne_bytes(seed) ^ nonce };
                }
            }
            let now = crate::time::SystemTime::now()
                .duration_since(crate::time::UNIX_EPOCH).unwrap_or_default();
            RandomState { seed: (now.as_nanos() as u64) ^ (u64::from(crate::process::id()) << 32) ^ nonce }
        }
    }

    impl Default for RandomState {
        fn default() -> Self {
            Self::new()
        }
    }

    impl BuildHasher for RandomState {
        type Hasher = DefaultHasher;

        fn build_hasher(&self) -> DefaultHasher {
            DefaultHasher { state: self.seed }
        }
    }
}

pub mod time {
    pub use core::time::Duration;
    pub use eko::time::Instant;

    use core::fmt;
    use core::ops::{Add, AddAssign, Sub, SubAssign};
    use eko::libc_lite as libc;

    #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
    pub struct SystemTime {
        secs: i64,
        nanos: u32,
    }

    pub const UNIX_EPOCH: SystemTime = SystemTime { secs: 0, nanos: 0 };

    #[derive(Clone, Debug)]
    pub struct SystemTimeError(Duration);

    impl SystemTimeError {
        pub fn duration(&self) -> Duration {
            self.0
        }
    }

    impl fmt::Display for SystemTimeError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "second time provided was later than self")
        }
    }

    impl core::error::Error for SystemTimeError {}

    impl SystemTime {
        pub const UNIX_EPOCH: SystemTime = UNIX_EPOCH;

        pub(crate) fn from_unix(secs: i64, nanos: i64) -> SystemTime {
            let nanos = if nanos < 0 { 0 } else { (nanos as u32).min(999_999_999) };
            SystemTime { secs, nanos }
        }

        pub fn now() -> SystemTime {
            let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            unsafe {
                libc::clock_gettime(libc::CLOCK_REALTIME, &mut ts);
            }
            let nanos = if ts.tv_nsec < 0 { 0 } else { (ts.tv_nsec as u32).min(999_999_999) };
            SystemTime { secs: ts.tv_sec as i64, nanos }
        }

        pub fn duration_since(&self, earlier: SystemTime) -> Result<Duration, SystemTimeError> {
            let self_ns = (self.secs as i128) * 1_000_000_000 + (self.nanos as i128);
            let earlier_ns = (earlier.secs as i128) * 1_000_000_000 + (earlier.nanos as i128);
            let diff = self_ns - earlier_ns;
            if diff >= 0 {
                let d = diff as u128;
                Ok(Duration::new((d / 1_000_000_000) as u64, (d % 1_000_000_000) as u32))
            } else {
                let d = (-diff) as u128;
                Err(SystemTimeError(Duration::new(
                    (d / 1_000_000_000) as u64,
                    (d % 1_000_000_000) as u32,
                )))
            }
        }

        pub fn elapsed(&self) -> Result<Duration, SystemTimeError> {
            SystemTime::now().duration_since(*self)
        }

        pub fn checked_add(&self, duration: Duration) -> Option<SystemTime> {
            let total_nanos = self.nanos as u64 + duration.subsec_nanos() as u64;
            let carry = (total_nanos / 1_000_000_000) as i64;
            let nanos = (total_nanos % 1_000_000_000) as u32;
            let add_secs = i64::try_from(duration.as_secs()).ok()?;
            let secs = self.secs.checked_add(add_secs)?.checked_add(carry)?;
            Some(SystemTime { secs, nanos })
        }

        pub fn checked_sub(&self, duration: Duration) -> Option<SystemTime> {
            let sub_secs = i64::try_from(duration.as_secs()).ok()?;
            let (secs, nanos) = if self.nanos >= duration.subsec_nanos() {
                (self.secs.checked_sub(sub_secs)?, self.nanos - duration.subsec_nanos())
            } else {
                (
                    self.secs.checked_sub(sub_secs)?.checked_sub(1)?,
                    self.nanos + 1_000_000_000 - duration.subsec_nanos(),
                )
            };
            Some(SystemTime { secs, nanos })
        }
    }

    impl Add<Duration> for SystemTime {
        type Output = SystemTime;
        fn add(self, dur: Duration) -> SystemTime {
            self.checked_add(dur).expect("overflow when adding duration to system time")
        }
    }

    impl AddAssign<Duration> for SystemTime {
        fn add_assign(&mut self, other: Duration) {
            *self = *self + other;
        }
    }

    impl Sub<Duration> for SystemTime {
        type Output = SystemTime;
        fn sub(self, dur: Duration) -> SystemTime {
            self.checked_sub(dur).expect("overflow when subtracting duration from system time")
        }
    }

    impl SubAssign<Duration> for SystemTime {
        fn sub_assign(&mut self, other: Duration) {
            *self = *self - other;
        }
    }
}

pub mod panic {
    pub use core::panic::*;

    use alloc_crate::boxed::Box;
    use core::any::Any;

    pub type PanicHookInfo<'a> = core::panic::PanicInfo<'a>;

    type HookFn = Box<dyn Fn(&PanicInfo<'_>) + Sync + Send + 'static>;

    static HOOK: eko::thread::Mutex<Option<HookFn>> = eko::thread::Mutex::new(None);

    fn default_hook(_info: &PanicInfo<'_>) {}

    /// Under `panic = "abort"`, panics abort the process; closures that return normally yield `Ok`.
    pub fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(
        f: F,
    ) -> Result<R, Box<dyn Any + Send + 'static>> {
        Ok(f())
    }

    pub fn resume_unwind(_payload: Box<dyn Any + Send>) -> ! {
        eko::proc::abort()
    }

    pub fn take_hook() -> HookFn {
        let mut guard = HOOK.lock();
        guard.take().unwrap_or_else(|| Box::new(default_hook))
    }

    pub fn set_hook(hook: HookFn) {
        let mut guard = HOOK.lock();
        *guard = Some(hook);
    }
}

pub mod backtrace {
    use core::fmt;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum BacktraceStatus {
        Unsupported,
        Disabled,
        Captured,
    }

    pub struct Backtrace {
        _priv: (),
    }

    impl Backtrace {
        pub fn capture() -> Backtrace {
            Backtrace { _priv: () }
        }

        pub fn force_capture() -> Backtrace {
            Backtrace { _priv: () }
        }

        pub const fn disabled() -> Backtrace {
            Backtrace { _priv: () }
        }

        pub fn status(&self) -> BacktraceStatus {
            BacktraceStatus::Disabled
        }
    }

    impl fmt::Display for Backtrace {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("<backtrace disabled>")
        }
    }

    impl fmt::Debug for Backtrace {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("Backtrace(<disabled>)")
        }
    }
}
