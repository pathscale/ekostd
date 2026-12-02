//! Thin `std` facade over `core`, `alloc`, and `eko` (`ekostd`) for host proc-macro servers
//! and build scripts compiled by EKO.
//!
//! Zero dependency on upstream Rust `std`, `unwind`, or crates.io `libc`. All OS operations
//! delegate directly to `eko` under `panic = "abort"`.

#![no_std]
#![allow(dead_code, unused_imports)]

extern crate alloc as alloc_crate;
extern crate eko;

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
pub use core::arch;
pub use core::array;
pub use eko::ascii;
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
pub use core::net;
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

#[macro_export]
macro_rules! vec {
    () => {
        $crate::vec::Vec::new()
    };
    ($elem:expr; $n:expr) => {
        $crate::vec::Vec::from_elem($elem, $n)
    };
    ($($item:expr),+ $(,)?) => {{
        let mut v = $crate::vec::Vec::new();
        $(v.push($item);)+
        v
    }};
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
    ($($arg:tt)*) => {
        $crate::__core::panic!($($arg)*)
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
