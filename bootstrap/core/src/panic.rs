//! Panic metadata and unwind-safety markers for the bootstrap runtime.
use crate::fmt;
#[lang = "panic_location"]
pub struct Location<'a> {
    file: &'a str,
    line: u32,
    col: u32,
}
impl Copy for Location<'_> {}
impl Clone for Location<'_> { fn clone(&self) -> Self { *self } }
#[rustc_intrinsic]
#[rustc_nounwind]
const fn caller_location() -> &'static Location<'static>;
impl<'a> Location<'a> {
    #[track_caller]
    pub const fn caller() -> &'static Location<'static> { caller_location() }
    pub const fn file(&self) -> &'a str { self.file }
    pub const fn line(&self) -> u32 { self.line }
    pub const fn column(&self) -> u32 { self.col }
}
impl fmt::Display for Location<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match f.write_str(self.file) { Err(e) => return Err(e), Ok(()) => {} }
        match f.write_str(":") { Err(e) => return Err(e), Ok(()) => {} }
        match fmt::Display::fmt(&self.line, f) { Err(e) => return Err(e), Ok(()) => {} }
        match f.write_str(":") { Err(e) => return Err(e), Ok(()) => {} }
        fmt::Display::fmt(&self.col, f)
    }
}
#[lang = "panic_info"]
pub struct PanicInfo<'a> {
    message: &'a fmt::Arguments<'a>,
    location: &'static Location<'static>,
    payload: &'a (dyn crate::any::Any + Send),
    can_unwind: bool,
    force_no_backtrace: bool,
}
impl<'a> PanicInfo<'a> {
    pub(crate) fn new(
        message: &'a fmt::Arguments<'a>, location: &'static Location<'static>,
        can_unwind: bool, force_no_backtrace: bool,
    ) -> Self {
        Self { message, location, payload: &"", can_unwind, force_no_backtrace }
    }
    pub const fn message(&self) -> PanicMessage<'_> { PanicMessage { message: self.message } }
    pub const fn location(&self) -> Option<&Location<'_>> { Some(self.location) }
    pub fn payload(&self) -> &(dyn crate::any::Any + Send) { self.payload }
    pub const fn can_unwind(&self) -> bool { self.can_unwind }
    pub const fn force_no_backtrace(&self) -> bool { self.force_no_backtrace }
}
impl fmt::Display for PanicInfo<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match f.write_str("panicked at ") { Err(e) => return Err(e), Ok(()) => {} }
        match fmt::Display::fmt(self.location, f) { Err(e) => return Err(e), Ok(()) => {} }
        match f.write_str(":\n") { Err(e) => return Err(e), Ok(()) => {} }
        f.write_fmt(*self.message)
    }
}
pub struct PanicMessage<'a> { message: &'a fmt::Arguments<'a> }
impl PanicMessage<'_> {
    pub const fn as_str(&self) -> Option<&str> { self.message.as_str() }
}
impl fmt::Display for PanicMessage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_fmt(*self.message) }
}
impl fmt::Debug for PanicMessage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_fmt(*self.message) }
}
pub auto trait UnwindSafe {}
pub auto trait RefUnwindSafe {}
impl<T: ?Sized> !UnwindSafe for &mut T {}
impl<T: RefUnwindSafe + ?Sized> UnwindSafe for &T {}
impl<T: RefUnwindSafe + ?Sized> UnwindSafe for *const T {}
impl<T: RefUnwindSafe + ?Sized> UnwindSafe for *mut T {}
impl<T: RefUnwindSafe + ?Sized> UnwindSafe for crate::ptr::NonNull<T> {}
impl<T: ?Sized> !RefUnwindSafe for crate::cell::UnsafeCell<T> {}
impl RefUnwindSafe for crate::sync::atomic::AtomicBool {}
impl RefUnwindSafe for crate::sync::atomic::AtomicI8 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicI16 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicI32 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicI64 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicIsize {}
impl RefUnwindSafe for crate::sync::atomic::AtomicU8 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicU16 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicU32 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicU64 {}
impl RefUnwindSafe for crate::sync::atomic::AtomicUsize {}
impl<T> RefUnwindSafe for crate::sync::atomic::AtomicPtr<T> {}
pub struct AssertUnwindSafe<T>(pub T);
impl<T> UnwindSafe for AssertUnwindSafe<T> {}
impl<T> RefUnwindSafe for AssertUnwindSafe<T> {}
impl<T: Copy> Copy for AssertUnwindSafe<T> {}
impl<T: Clone> Clone for AssertUnwindSafe<T> {
    fn clone(&self) -> Self { Self(self.0.clone()) }
}
impl<T> crate::ops::Deref for AssertUnwindSafe<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
impl<T> crate::ops::DerefMut for AssertUnwindSafe<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.0 }
}
impl<Args: crate::marker::Tuple, F: crate::ops::FnOnce<Args>> crate::ops::FnOnce<Args> for AssertUnwindSafe<F> {
    type Output = F::Output;
    #[inline]
    extern "rust-call" fn call_once(self, args: Args) -> Self::Output {
        self.0.call_once(args)
    }
}
impl<Args: crate::marker::Tuple, F: crate::ops::FnMut<Args>> crate::ops::FnMut<Args> for AssertUnwindSafe<F> {
    #[inline]
    extern "rust-call" fn call_mut(&mut self, args: Args) -> Self::Output {
        self.0.call_mut(args)
    }
}
impl<Args: crate::marker::Tuple, F: crate::ops::Fn<Args>> crate::ops::Fn<Args> for AssertUnwindSafe<F> {
    #[inline]
    extern "rust-call" fn call(&self, args: Args) -> Self::Output {
        self.0.call(args)
    }
}
impl<F: crate::future::Future> crate::future::Future for AssertUnwindSafe<F> {
    type Output = F::Output;
    #[inline]
    fn poll(self: crate::pin::Pin<&mut Self>, cx: &mut crate::task::Context<'_>) -> crate::task::Poll<Self::Output> {
        let pinned = unsafe { self.map_unchecked_mut(|x| &mut x.0) };
        F::poll(pinned, cx)
    }
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals, panic_internals)]
#[rustc_diagnostic_item = "core_panic_2015_macro"]
macro_rules! panic_2015 {
    () => { $crate::panicking::panic("explicit panic") };
    ($msg:literal $(,)?) => { $crate::panicking::panic($msg) };
    ($msg:expr $(,)?) => {{ $crate::panicking::panic_display(&$msg); }};
    ($($arg:tt)+) => {{ $crate::panic::panic_2021!($($arg)+); }};
}
pub use crate::panic_2015;

#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals, panic_internals)]
#[rustc_diagnostic_item = "core_panic_2021_macro"]
macro_rules! panic_2021 {
    () => { $crate::panicking::panic("explicit panic") };
    ("{}", $arg:expr $(,)?) => {{ $crate::panicking::panic_display(&$arg); }};
    ($($arg:tt)+) => {{ $crate::panicking::panic_fmt($crate::const_format_args!($($arg)+)); }};
}
pub use crate::panic_2021;
unsafe extern "Rust" {
    #[lang = "panic_impl"]
    fn panic_impl(info: &PanicInfo<'_>) -> !;
}

#[lang = "panic_fmt"]
#[track_caller]
#[rustc_do_not_const_check]
pub const fn panic_fmt(args: fmt::Arguments<'_>) -> ! {
    let info = PanicInfo::new(&args, Location::caller(), true, false);
    unsafe { panic_impl(&info) }
}

/// `Option::expect` and similar: panics with `message` at the caller's location, as Rust's `panic_display`.
#[lang = "panic_display"]
#[track_caller]
#[rustc_do_not_const_check]
#[inline(never)]
#[cold]
pub const fn panic_display<T: fmt::Display + ?crate::marker::Sized>(message: &T) -> ! {
    panic_fmt(crate::format_args!("{}", message))
}

/// `Result::unwrap`, `Result::expect` and their `_err` forms: `message: error` at the caller's location.
#[track_caller]
#[inline(never)]
#[cold]
pub fn unwrap_failed(message: &str, error: &dyn fmt::Debug) -> ! {
    panic_fmt(crate::format_args!("{}: {:?}", message, error))
}

#[lang = "panic_nounwind"]
#[rustc_nounwind]
#[rustc_do_not_const_check]
pub const fn panic_nounwind(expr: &'static str) -> ! {
    let args = fmt::Arguments::from_str(expr);
    let info = PanicInfo::new(&args, Location::caller(), false, false);
    unsafe { panic_impl(&info) }
}

#[lang = "panic_bounds_check"]
#[track_caller]
pub fn panic_bounds_check(index: usize, len: usize) -> ! {
    panic_fmt(crate::format_args!("index out of bounds: the len is {} but the index is {}", len, index))
}

#[lang = "panic_cannot_unwind"]
#[rustc_nounwind]
pub fn panic_cannot_unwind() -> ! { panic_nounwind("panic in a function that cannot unwind") }

/// Called when a destructor that runs during unwinding panics: the second panic cannot unwind,
/// so it aborts through the panic handler without unwinding.
#[lang = "panic_in_cleanup"]
#[rustc_nounwind]
pub fn panic_in_cleanup() -> ! { panic_nounwind("panic in a destructor during cleanup") }

#[lang = "panic_null_pointer_dereference"]
#[track_caller]
#[rustc_nounwind]
pub const fn panic_null_pointer_dereference() -> ! { panic_nounwind("null pointer dereference occurred") }

#[lang = "panic_misaligned_pointer_dereference"]
#[track_caller]
#[rustc_nounwind]
pub const fn panic_misaligned_pointer_dereference(_required: usize, _found: usize) -> ! {
    panic_nounwind("misaligned pointer dereference")
}

pub mod panic_const {
    use super::panic_nounwind;

    #[lang = "panic_const_add_overflow"]
    #[track_caller]
    pub const fn panic_const_add_overflow() -> ! { panic_nounwind("attempt to add with overflow") }

    #[lang = "panic_const_sub_overflow"]
    #[track_caller]
    pub const fn panic_const_sub_overflow() -> ! { panic_nounwind("attempt to subtract with overflow") }

    #[lang = "panic_const_mul_overflow"]
    #[track_caller]
    pub const fn panic_const_mul_overflow() -> ! { panic_nounwind("attempt to multiply with overflow") }

    #[lang = "panic_const_div_by_zero"]
    #[track_caller]
    pub const fn panic_const_div_by_zero() -> ! { panic_nounwind("attempt to divide by zero") }

    #[lang = "panic_const_rem_by_zero"]
    #[track_caller]
    pub const fn panic_const_rem_by_zero() -> ! { panic_nounwind("attempt to calculate the remainder with a divisor of zero") }

    #[lang = "panic_const_neg_overflow"]
    #[track_caller]
    pub const fn panic_const_neg_overflow() -> ! { panic_nounwind("attempt to negate with overflow") }

    #[lang = "panic_const_shr_overflow"]
    #[track_caller]
    pub const fn panic_const_shr_overflow() -> ! { panic_nounwind("attempt to shift right with overflow") }

    #[lang = "panic_const_shl_overflow"]
    #[track_caller]
    pub const fn panic_const_shl_overflow() -> ! { panic_nounwind("attempt to shift left with overflow") }

    #[lang = "panic_const_div_overflow"]
    #[track_caller]
    pub const fn panic_const_div_overflow() -> ! { panic_nounwind("attempt to divide with overflow") }

    #[lang = "panic_const_rem_overflow"]
    #[track_caller]
    pub const fn panic_const_rem_overflow() -> ! { panic_nounwind("attempt to calculate the remainder with overflow") }

    #[lang = "panic_const_coroutine_resumed"]
    #[track_caller]
    pub const fn panic_const_coroutine_resumed() -> ! { panic_nounwind("coroutine resumed after completion") }

    #[lang = "panic_const_async_fn_resumed"]
    #[track_caller]
    pub const fn panic_const_async_fn_resumed() -> ! { panic_nounwind("`async fn` resumed after completion") }

    #[lang = "panic_const_async_gen_fn_resumed"]
    #[track_caller]
    pub const fn panic_const_async_gen_fn_resumed() -> ! { panic_nounwind("`async gen fn` resumed after completion") }

    #[lang = "panic_const_gen_fn_none"]
    #[track_caller]
    pub const fn panic_const_gen_fn_none() -> ! { panic_nounwind("`gen fn` should just keep returning `None` after completion") }
}

pub mod panicking {
    pub use super::panic_const::*;
    pub use super::{panic_bounds_check, panic_display, panic_fmt, panic_nounwind};

    #[track_caller]
    pub const fn panic(message: &'static str) -> ! {
        panic_fmt(crate::fmt::Arguments::from_str(message))
    }
}
