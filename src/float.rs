//! Inherent float math methods on `f32` and `f64`, where upstream keeps them: in `std`.
//!
//! `f32` and `f64` are primitives owned by `core`, and `core` has no libm, so `x.sqrt()` and
//! friends are defined in `std` (`library/std/src/f32.rs`, `f64.rs`) inside an `impl f32` block,
//! with `#[rustc_allow_incoherent_impl]` on each method to let a crate other than `core` do that.
//! This is the same arrangement, and the same attribute `bootstrap/alloc` uses for `str` and `[T]`.
//!
//! Every method is a call to an existing intrinsic or to a function in [`crate::math`]; none carries
//! an algorithm of its own. Only compiled under our compiler (`cfg(eko)`): with stock rustc, `std`
//! already defines these and a second definition would be a duplicate.
//!
//! Not here, because `core` already defines them inherently (`bootstrap/core/src/num.rs`): `abs`,
//! `recip`. Not here, because the repo has no implementation to call: `exp2`, `log10`, `sin`,
//! `cos`, `round`, `mul_add`, and `f32::trunc` has only the `f64` routine (used via a widening cast,
//! which is exact).

use crate::math;

impl f32 {
    /// The non-negative square root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sqrt(self) -> f32 {
        math::sqrt_f32(self)
    }

    /// `e^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp(self) -> f32 {
        math::exp_f32(self)
    }

    /// The natural logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln(self) -> f32 {
        math::ln_f32(self)
    }

    /// `self` raised to `n`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn powf(self, n: f32) -> f32 {
        math::powf_f32(self, n)
    }

    /// `self` raised to the integer power `n`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn powi(self, n: i32) -> f32 {
        math::powi_f32(self, n)
    }

    /// The base-2 logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log2(self) -> f32 {
        math::log2_f32(self)
    }

    /// The hyperbolic tangent.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tanh(self) -> f32 {
        math::tanh_f32(self)
    }

    /// The largest integer not above `self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn floor(self) -> f32 {
        math::floor_f32(self)
    }

    /// The smallest integer not below `self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ceil(self) -> f32 {
        math::ceil_f32(self)
    }

    /// `self` with its fractional part dropped (rounded toward zero).
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn trunc(self) -> f32 {
        math::trunc(self as f64) as f32
    }
}

impl f64 {
    /// The non-negative square root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sqrt(self) -> f64 {
        math::sqrt(self)
    }

    /// `e^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp(self) -> f64 {
        math::exp(self)
    }

    /// The natural logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln(self) -> f64 {
        math::ln(self)
    }

    /// `self` raised to `n`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn powf(self, n: f64) -> f64 {
        math::powf(self, n)
    }

    /// `self` raised to the integer power `n`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn powi(self, n: i32) -> f64 {
        math::powi(self, n)
    }

    /// The base-2 logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log2(self) -> f64 {
        math::log2(self)
    }

    /// The largest integer not above `self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn floor(self) -> f64 {
        math::floor(self)
    }

    /// The smallest integer not below `self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ceil(self) -> f64 {
        math::ceil(self)
    }

    /// `self` with its fractional part dropped (rounded toward zero).
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn trunc(self) -> f64 {
        math::trunc(self)
    }
}
