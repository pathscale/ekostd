//! Pure-Rust `#![no_std]` math library providing:
//! - Full IEEE-754 scalar math API (`libm_rs::expf`, `libm_rs::sin`, ...)
//! - Target-specific Vector Function ABI (`_ZGV*`) SIMD implementations and `vector::*` slice routines
//! - Optional C math symbol definitions (`feature = "c-symbols"`) and `__eko_libm_*` compiler runtime
//!   entry points (`feature = "eko-shim"`).

#![no_std]
#![cfg_attr(intrinsics_enabled, allow(internal_features))]
#![cfg_attr(intrinsics_enabled, feature(core_intrinsics))]
#![cfg_attr(
    all(intrinsics_enabled, target_family = "wasm"),
    feature(wasm_numeric_instr)
)]
#![cfg_attr(f128_enabled, feature(f128))]
#![cfg_attr(f16_enabled, feature(f16))]
#![allow(clippy::assign_op_pattern)]
#![allow(clippy::deprecated_cfg_attr)]
#![allow(clippy::eq_op)]
#![allow(clippy::excessive_precision)]
#![allow(clippy::float_cmp)]
#![allow(clippy::int_plus_one)]
#![allow(clippy::just_underscores_and_digits)]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::mixed_case_hex_literals)]
#![allow(clippy::needless_late_init)]
#![allow(clippy::needless_return)]
#![allow(clippy::unreadable_literal)]
#![allow(clippy::zero_divided_by_zero)]
#![allow(unstable_name_collisions)]

mod libm_helper;
#[deny(unsafe_op_in_unsafe_fn)]
pub mod math;
#[cfg(feature = "c-symbols")]
mod scalar;
#[cfg(feature = "c-symbols")]
mod symbols;
#[cfg(feature = "eko-shim")]
mod eko_shim;
pub mod vector;

use core::{f32, f64};

pub(crate) use self::math::support;
pub use libm_helper::*;
#[cfg(not(feature = "c-symbols"))]
pub use self::math::*;
#[cfg(feature = "c-symbols")]
pub use scalar::*;
