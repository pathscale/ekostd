//! Inherent float math methods on `f32` and `f64`, where upstream keeps them: in `std`.
//!
//! `f32` and `f64` are primitives owned by `core`, and `core` has no libm, so `x.sqrt()` and
//! friends are defined in `std` (`library/std/src/f32.rs`, `f64.rs`) inside an `impl f32` block,
//! with `#[rustc_allow_incoherent_impl]` on each method to let a crate other than `core` do that.
//! This is the same arrangement, and the same attribute `bootstrap/alloc` uses for `str` and `[T]`.
//!
//! Where the repo has an intrinsic or a routine in [`crate::math`], the method calls it. The rest
//! delegate directly to vendored `libm`.
//! Only compiled under our compiler (`cfg(eko)`): with stock rustc, `std` already defines these
//! and a second definition would be a duplicate.
//!
//! Not here, because `core` already defines them inherently (`bootstrap/core/src/num.rs`): `abs`,
//! `signum`, `copysign`, `recip`, `min`, `max`, `clamp`, `to_degrees`, `to_radians`.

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
        libm_rs::truncf(self)
    }

    /// The nearest integer, halfway cases away from zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn round(self) -> f32 {
        libm_rs::roundf(self)
    }

    /// The fractional part, `self - self.trunc()`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn fract(self) -> f32 {
        self - self.trunc()
    }

    /// The sine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin(self) -> f32 {
        libm_rs::sinf(self)
    }

    /// The cosine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cos(self) -> f32 {
        libm_rs::cosf(self)
    }

    /// The tangent, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tan(self) -> f32 {
        libm_rs::tanf(self)
    }

    /// The sine and cosine together.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin_cos(self) -> (f32, f32) {
        libm_rs::sincosf(self)
    }

    /// The arcsine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn asin(self) -> f32 {
        libm_rs::asinf(self)
    }

    /// The arccosine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn acos(self) -> f32 {
        libm_rs::acosf(self)
    }

    /// The arctangent, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan(self) -> f32 {
        libm_rs::atanf(self)
    }

    /// The four-quadrant arctangent of `self` (y) and `other` (x), in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan2(self, other: f32) -> f32 {
        libm_rs::atan2f(self, other)
    }

    /// The hyperbolic sine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sinh(self) -> f32 {
        libm_rs::sinhf(self)
    }

    /// The hyperbolic cosine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cosh(self) -> f32 {
        libm_rs::coshf(self)
    }

    /// `2^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp2(self) -> f32 {
        libm_rs::exp2f(self)
    }

    /// `e^self - 1`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp_m1(self) -> f32 {
        libm_rs::expm1f(self)
    }

    /// The logarithm of `self` in the given `base`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log(self, base: f32) -> f32 {
        self.ln() / base.ln()
    }

    /// The base-10 logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log10(self) -> f32 {
        libm_rs::log10f(self)
    }

    /// `ln(1 + self)`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln_1p(self) -> f32 {
        libm_rs::log1pf(self)
    }

    /// The cube root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cbrt(self) -> f32 {
        libm_rs::cbrtf(self)
    }

    /// The length of the hypotenuse of a right triangle with legs `self` and `other`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn hypot(self, other: f32) -> f32 {
        libm_rs::hypotf(self, other)
    }

    /// `self * a + b`, rounded once.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn mul_add(self, a: f32, b: f32) -> f32 {
        libm_rs::fmaf(self, a, b)
    }

    /// Euclidean division, matching `self.rem_euclid(rhs)`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn div_euclid(self, rhs: f32) -> f32 {
        let q = (self / rhs).trunc();
        if self % rhs < 0.0 {
            if rhs > 0.0 { q - 1.0 } else { q + 1.0 }
        } else {
            q
        }
    }

    /// Least nonnegative remainder of `self` modulo `rhs`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn rem_euclid(self, rhs: f32) -> f32 {
        let r = self % rhs;
        if r < 0.0 { r + rhs.abs() } else { r }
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

    /// The nearest integer, halfway cases away from zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn round(self) -> f64 {
        libm_rs::round(self)
    }

    /// The fractional part, `self - self.trunc()`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn fract(self) -> f64 {
        self - self.trunc()
    }

    /// The sine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin(self) -> f64 {
        libm_rs::sin(self)
    }

    /// The cosine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cos(self) -> f64 {
        libm_rs::cos(self)
    }

    /// The tangent, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tan(self) -> f64 {
        libm_rs::tan(self)
    }

    /// The sine and cosine together.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin_cos(self) -> (f64, f64) {
        libm_rs::sincos(self)
    }

    /// The arcsine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn asin(self) -> f64 {
        libm_rs::asin(self)
    }

    /// The arccosine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn acos(self) -> f64 {
        libm_rs::acos(self)
    }

    /// The arctangent, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan(self) -> f64 {
        libm_rs::atan(self)
    }

    /// The four-quadrant arctangent of `self` (y) and `other` (x), in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan2(self, other: f64) -> f64 {
        libm_rs::atan2(self, other)
    }

    /// The hyperbolic sine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sinh(self) -> f64 {
        libm_rs::sinh(self)
    }

    /// The hyperbolic cosine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cosh(self) -> f64 {
        libm_rs::cosh(self)
    }

    /// The hyperbolic tangent.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tanh(self) -> f64 {
        libm_rs::tanh(self)
    }

    /// `2^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp2(self) -> f64 {
        libm_rs::exp2(self)
    }

    /// `e^self - 1`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp_m1(self) -> f64 {
        libm_rs::expm1(self)
    }

    /// The logarithm of `self` in the given `base`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log(self, base: f64) -> f64 {
        self.ln() / base.ln()
    }

    /// The base-10 logarithm.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn log10(self) -> f64 {
        libm_rs::log10(self)
    }

    /// `ln(1 + self)`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln_1p(self) -> f64 {
        libm_rs::log1p(self)
    }

    /// The cube root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cbrt(self) -> f64 {
        libm_rs::cbrt(self)
    }

    /// The length of the hypotenuse of a right triangle with legs `self` and `other`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn hypot(self, other: f64) -> f64 {
        libm_rs::hypot(self, other)
    }

    /// `self * a + b`, with the product kept exact before the addition.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn mul_add(self, a: f64, b: f64) -> f64 {
        libm_rs::fma(self, a, b)
    }

    /// Euclidean division, matching `self.rem_euclid(rhs)`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn div_euclid(self, rhs: f64) -> f64 {
        let q = (self / rhs).trunc();
        if self % rhs < 0.0 {
            if rhs > 0.0 { q - 1.0 } else { q + 1.0 }
        } else {
            q
        }
    }

    /// Least nonnegative remainder of `self` modulo `rhs`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn rem_euclid(self, rhs: f64) -> f64 {
        let r = self % rhs;
        if r < 0.0 { r + rhs.abs() } else { r }
    }

}
