//! Hygienic bootstrap macros and compiler-provided expansions.
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! panic {
    () => { $crate::panic::panic_fmt($crate::fmt::Arguments::from_str("explicit panic")) };
    ($($arg:tt)+) => { $crate::panic::panic_fmt($crate::const_format_args!($($arg)+)) };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! assert {
    // One literal, joined at compile time, so a bare `assert!` is usable in constants and `const fn`.
    ($cond:expr $(,)?) => { if !$cond { $crate::panic::panic_fmt($crate::fmt::Arguments::from_str($crate::concat!("assertion failed: ", $crate::stringify!($cond)))); } };
    ($cond:expr, $($arg:tt)+) => { if !$cond { $crate::panic::panic_fmt($crate::const_format_args!($($arg)+)); } };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! assert_eq {
    ($left:expr, $right:expr $(,)?) => {
        match (&$left, &$right) { (left, right) => { if !(*left == *right) { $crate::panic::panic_fmt($crate::const_format_args!("assertion `left == right` failed\n  left: {:?}\n right: {:?}", &*left, &*right)); } } }
    };
    ($left:expr, $right:expr, $($arg:tt)+) => {
        match (&$left, &$right) { (left, right) => { if !(*left == *right) { $crate::panic::panic_fmt($crate::const_format_args!("assertion `left == right` failed: {}\n  left: {:?}\n right: {:?}", $crate::const_format_args!($($arg)+), &*left, &*right)); } } }
    };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! assert_ne {
    ($left:expr, $right:expr $(,)?) => {
        match (&$left, &$right) { (left, right) => { if *left == *right { $crate::panic::panic_fmt($crate::const_format_args!("assertion `left != right` failed\n  left: {:?}\n right: {:?}", &*left, &*right)); } } }
    };
    ($left:expr, $right:expr, $($arg:tt)+) => {
        match (&$left, &$right) { (left, right) => { if *left == *right { $crate::panic::panic_fmt($crate::const_format_args!("assertion `left != right` failed: {}\n  left: {:?}\n right: {:?}", $crate::const_format_args!($($arg)+), &*left, &*right)); } } }
    };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! debug_assert { ($($arg:tt)*) => { if $crate::cfg!(debug_assertions) { $crate::assert!($($arg)*); } }; }
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! debug_assert_eq { ($($arg:tt)*) => { if $crate::cfg!(debug_assertions) { $crate::assert_eq!($($arg)*); } }; }
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! debug_assert_ne { ($($arg:tt)*) => { if $crate::cfg!(debug_assertions) { $crate::assert_ne!($($arg)*); } }; }
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! unreachable {
    () => { $crate::panic::panic_fmt($crate::fmt::Arguments::from_str("internal error: entered unreachable code")) };
    ($($arg:tt)+) => { $crate::panic::panic_fmt($crate::const_format_args!("internal error: entered unreachable code: {}", $crate::const_format_args!($($arg)+))) };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! unimplemented {
    () => { $crate::panic::panic_fmt($crate::fmt::Arguments::from_str("not implemented")) };
    ($($arg:tt)+) => { $crate::panic::panic_fmt($crate::const_format_args!("not implemented: {}", $crate::const_format_args!($($arg)+))) };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! todo {
    () => { $crate::panic::panic_fmt($crate::fmt::Arguments::from_str("not yet implemented")) };
    ($($arg:tt)+) => { $crate::panic::panic_fmt($crate::const_format_args!("not yet implemented: {}", $crate::const_format_args!($($arg)+))) };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! write { ($dst:expr, $($arg:tt)*) => { ($dst).write_fmt($crate::format_args!($($arg)*)) }; }
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! writeln {
    ($dst:expr $(,)?) => { ($dst).write_fmt($crate::format_args!("\n")) };
    ($dst:expr, $($arg:tt)*) => { ($dst).write_fmt($crate::format_args!("{}\n", $crate::format_args!($($arg)*))) };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics, fmt_internals)]
macro_rules! matches {
    ($expression:expr, $pattern:pat $(if $guard:expr)? $(,)?) => { match $expression { $pattern $(if $guard)? => true, _ => false } };
}
#[macro_export]
#[allow_internal_unstable(core_intrinsics)]
macro_rules! r#try {
    ($expr:expr $(,)?) => {
        match $expr {
            $crate::result::Result::Ok(val) => val,
            $crate::result::Result::Err(err) => {
                return $crate::result::Result::Err($crate::convert::From::from(err));
            }
        }
    };
}
pub use crate::r#try;

#[rustc_builtin_macro]
pub macro format_args($fmt:expr, $($args:tt)*) {}
/// As `format_args!`, and usable where a constant is being evaluated. The panic macros use it.
#[rustc_builtin_macro]
pub macro const_format_args($fmt:expr, $($args:tt)*) {}
#[rustc_builtin_macro]
pub macro cfg($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro env($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro option_env($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro line($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro column($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro file($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro module_path($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro stringify($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro concat($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro include($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro include_str($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro include_bytes($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro derive($($tokens:tt)*) {}
#[rustc_builtin_macro]
pub macro compile_error($($tokens:tt)*) {}
/// Names the static whose `GlobalAlloc` implementation serves the program's allocations.
#[rustc_builtin_macro]
#[allow_internal_unstable(rustc_attrs)]
pub macro global_allocator($item:item) {}
/// Marks a test function. Outside a test build the function is dropped.
#[rustc_builtin_macro]
#[allow_internal_unstable(test, rustc_attrs, coverage_attribute)]
pub macro test($item:item) {}

pub mod builtin {
    #[rustc_builtin_macro(Copy)]
    #[allow_internal_unstable(core_intrinsics, derive_clone_copy)]
    pub macro Copy($($tokens:tt)*) {}
    #[rustc_builtin_macro(Clone)]
    #[allow_internal_unstable(core_intrinsics, derive_clone_copy)]
    pub macro Clone($($tokens:tt)*) {}
    #[rustc_builtin_macro(Debug)]
    #[allow_internal_unstable(fmt_internals)]
    pub macro Debug($($tokens:tt)*) {}
    #[rustc_builtin_macro(Default, attributes(default))]
    pub macro Default($($tokens:tt)*) {}
    #[rustc_builtin_macro(Eq)]
    #[allow_internal_unstable(core_intrinsics, derive_eq, coverage_attribute)]
    pub macro Eq($($tokens:tt)*) {}
    #[rustc_builtin_macro(PartialEq)]
    #[allow_internal_unstable(core_intrinsics, structural_match)]
    pub macro PartialEq($($tokens:tt)*) {}
    #[rustc_builtin_macro(Ord)]
    #[allow_internal_unstable(core_intrinsics)]
    pub macro Ord($($tokens:tt)*) {}
    #[rustc_builtin_macro(PartialOrd)]
    #[allow_internal_unstable(core_intrinsics)]
    pub macro PartialOrd($($tokens:tt)*) {}
    #[rustc_builtin_macro(Hash)]
    #[allow_internal_unstable(core_intrinsics)]
    pub macro Hash($($tokens:tt)*) {}
}
