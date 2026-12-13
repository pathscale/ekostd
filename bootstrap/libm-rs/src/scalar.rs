//! Public scalar math API mirroring `libm`.
//!
//! Each wrapper is `#[inline(always)]` and calls the corresponding standard C
//! symbol so a compiler that treats these C names as intrinsics can lower them.

use core::ffi::c_int;

mod ffi {
    use core::ffi::c_int;

    unsafe extern "C" {
        // f32 entry points
        pub fn expf(x: f32) -> f32;
        pub fn exp2f(x: f32) -> f32;
        pub fn expm1f(x: f32) -> f32;
        pub fn logf(x: f32) -> f32;
        pub fn log2f(x: f32) -> f32;
        pub fn log10f(x: f32) -> f32;
        pub fn log1pf(x: f32) -> f32;
        pub fn powf(x: f32, y: f32) -> f32;
        pub fn sinf(x: f32) -> f32;
        pub fn cosf(x: f32) -> f32;
        pub fn tanf(x: f32) -> f32;
        pub fn asinf(x: f32) -> f32;
        pub fn acosf(x: f32) -> f32;
        pub fn atanf(x: f32) -> f32;
        pub fn atan2f(y: f32, x: f32) -> f32;
        pub fn sinhf(x: f32) -> f32;
        pub fn coshf(x: f32) -> f32;
        pub fn tanhf(x: f32) -> f32;
        pub fn cbrtf(x: f32) -> f32;
        pub fn hypotf(x: f32, y: f32) -> f32;
        pub fn erff(x: f32) -> f32;
        pub fn fmodf(x: f32, y: f32) -> f32;
        pub fn rintf(x: f32) -> f32;
        pub fn roundf(x: f32) -> f32;
        pub fn roundevenf(x: f32) -> f32;
        pub fn floorf(x: f32) -> f32;
        pub fn ceilf(x: f32) -> f32;
        pub fn truncf(x: f32) -> f32;
        pub fn fmaf(x: f32, y: f32, z: f32) -> f32;
        pub fn sqrtf(x: f32) -> f32;
        pub fn acoshf(x: f32) -> f32;
        pub fn asinhf(x: f32) -> f32;
        pub fn atanhf(x: f32) -> f32;
        pub fn copysignf(x: f32, y: f32) -> f32;
        pub fn erfcf(x: f32) -> f32;
        pub fn exp10f(x: f32) -> f32;
        pub fn fabsf(x: f32) -> f32;
        pub fn fdimf(x: f32, y: f32) -> f32;
        pub fn fmaxf(x: f32, y: f32) -> f32;
        pub fn fminf(x: f32, y: f32) -> f32;
        pub fn fmaximumf(x: f32, y: f32) -> f32;
        pub fn fminimumf(x: f32, y: f32) -> f32;
        pub fn fmaximum_numf(x: f32, y: f32) -> f32;
        pub fn fminimum_numf(x: f32, y: f32) -> f32;
        pub fn frexpf(x: f32, exp: *mut c_int) -> f32;
        pub fn ilogbf(x: f32) -> c_int;
        pub fn j0f(x: f32) -> f32;
        pub fn j1f(x: f32) -> f32;
        pub fn jnf(n: c_int, x: f32) -> f32;
        pub fn ldexpf(x: f32, n: c_int) -> f32;
        pub fn lgammaf(x: f32) -> f32;
        pub fn lgammaf_r(x: f32, signp: *mut c_int) -> f32;
        pub fn modff(x: f32, iptr: *mut f32) -> f32;
        pub fn nextafterf(x: f32, y: f32) -> f32;
        pub fn remainderf(x: f32, y: f32) -> f32;
        pub fn remquof(x: f32, y: f32, quo: *mut c_int) -> f32;
        pub fn scalbnf(x: f32, n: c_int) -> f32;
        pub fn sincosf(x: f32, s: *mut f32, c: *mut f32);
        pub fn tgammaf(x: f32) -> f32;
        pub fn y0f(x: f32) -> f32;
        pub fn y1f(x: f32) -> f32;
        pub fn ynf(n: c_int, x: f32) -> f32;

        // f64 entry points
        pub fn exp(x: f64) -> f64;
        pub fn exp2(x: f64) -> f64;
        pub fn expm1(x: f64) -> f64;
        pub fn log(x: f64) -> f64;
        pub fn log2(x: f64) -> f64;
        pub fn log10(x: f64) -> f64;
        pub fn log1p(x: f64) -> f64;
        pub fn pow(x: f64, y: f64) -> f64;
        pub fn sin(x: f64) -> f64;
        pub fn cos(x: f64) -> f64;
        pub fn tan(x: f64) -> f64;
        pub fn asin(x: f64) -> f64;
        pub fn acos(x: f64) -> f64;
        pub fn atan(x: f64) -> f64;
        pub fn atan2(y: f64, x: f64) -> f64;
        pub fn sinh(x: f64) -> f64;
        pub fn cosh(x: f64) -> f64;
        pub fn tanh(x: f64) -> f64;
        pub fn cbrt(x: f64) -> f64;
        pub fn hypot(x: f64, y: f64) -> f64;
        pub fn erf(x: f64) -> f64;
        pub fn fmod(x: f64, y: f64) -> f64;
        pub fn rint(x: f64) -> f64;
        pub fn round(x: f64) -> f64;
        pub fn roundeven(x: f64) -> f64;
        pub fn floor(x: f64) -> f64;
        pub fn ceil(x: f64) -> f64;
        pub fn trunc(x: f64) -> f64;
        pub fn fma(x: f64, y: f64, z: f64) -> f64;
        pub fn sqrt(x: f64) -> f64;
        pub fn acosh(x: f64) -> f64;
        pub fn asinh(x: f64) -> f64;
        pub fn atanh(x: f64) -> f64;
        pub fn copysign(x: f64, y: f64) -> f64;
        pub fn erfc(x: f64) -> f64;
        pub fn exp10(x: f64) -> f64;
        pub fn fabs(x: f64) -> f64;
        pub fn fdim(x: f64, y: f64) -> f64;
        pub fn fmax(x: f64, y: f64) -> f64;
        pub fn fmin(x: f64, y: f64) -> f64;
        pub fn fmaximum(x: f64, y: f64) -> f64;
        pub fn fminimum(x: f64, y: f64) -> f64;
        pub fn fmaximum_num(x: f64, y: f64) -> f64;
        pub fn fminimum_num(x: f64, y: f64) -> f64;
        pub fn frexp(x: f64, exp: *mut c_int) -> f64;
        pub fn ilogb(x: f64) -> c_int;
        pub fn j0(x: f64) -> f64;
        pub fn j1(x: f64) -> f64;
        pub fn jn(n: c_int, x: f64) -> f64;
        pub fn ldexp(x: f64, n: c_int) -> f64;
        pub fn lgamma(x: f64) -> f64;
        pub fn lgamma_r(x: f64, signp: *mut c_int) -> f64;
        pub fn modf(x: f64, iptr: *mut f64) -> f64;
        pub fn nextafter(x: f64, y: f64) -> f64;
        pub fn remainder(x: f64, y: f64) -> f64;
        pub fn remquo(x: f64, y: f64, quo: *mut c_int) -> f64;
        pub fn scalbn(x: f64, n: c_int) -> f64;
        pub fn sincos(x: f64, s: *mut f64, c: *mut f64);
        pub fn tgamma(x: f64) -> f64;
        pub fn y0(x: f64) -> f64;
        pub fn y1(x: f64) -> f64;
        pub fn yn(n: c_int, x: f64) -> f64;
    }
}

// f32 wrappers

#[inline(always)]
pub fn expf(x: f32) -> f32 {
    unsafe { ffi::expf(x) }
}

#[inline(always)]
pub fn exp2f(x: f32) -> f32 {
    unsafe { ffi::exp2f(x) }
}

#[inline(always)]
pub fn expm1f(x: f32) -> f32 {
    unsafe { ffi::expm1f(x) }
}

#[inline(always)]
pub fn logf(x: f32) -> f32 {
    unsafe { ffi::logf(x) }
}

#[inline(always)]
pub fn log2f(x: f32) -> f32 {
    unsafe { ffi::log2f(x) }
}

#[inline(always)]
pub fn log10f(x: f32) -> f32 {
    unsafe { ffi::log10f(x) }
}

#[inline(always)]
pub fn log1pf(x: f32) -> f32 {
    unsafe { ffi::log1pf(x) }
}

#[inline(always)]
pub fn powf(x: f32, y: f32) -> f32 {
    unsafe { ffi::powf(x, y) }
}

#[inline(always)]
pub fn sinf(x: f32) -> f32 {
    unsafe { ffi::sinf(x) }
}

#[inline(always)]
pub fn cosf(x: f32) -> f32 {
    unsafe { ffi::cosf(x) }
}

#[inline(always)]
pub fn tanf(x: f32) -> f32 {
    unsafe { ffi::tanf(x) }
}

#[inline(always)]
pub fn asinf(x: f32) -> f32 {
    unsafe { ffi::asinf(x) }
}

#[inline(always)]
pub fn acosf(x: f32) -> f32 {
    unsafe { ffi::acosf(x) }
}

#[inline(always)]
pub fn atanf(x: f32) -> f32 {
    unsafe { ffi::atanf(x) }
}

#[inline(always)]
pub fn atan2f(y: f32, x: f32) -> f32 {
    unsafe { ffi::atan2f(y, x) }
}

#[inline(always)]
pub fn sinhf(x: f32) -> f32 {
    unsafe { ffi::sinhf(x) }
}

#[inline(always)]
pub fn coshf(x: f32) -> f32 {
    unsafe { ffi::coshf(x) }
}

#[inline(always)]
pub fn tanhf(x: f32) -> f32 {
    unsafe { ffi::tanhf(x) }
}

#[inline(always)]
pub fn cbrtf(x: f32) -> f32 {
    unsafe { ffi::cbrtf(x) }
}

#[inline(always)]
pub fn hypotf(x: f32, y: f32) -> f32 {
    unsafe { ffi::hypotf(x, y) }
}

#[inline(always)]
pub fn erff(x: f32) -> f32 {
    unsafe { ffi::erff(x) }
}

#[inline(always)]
pub fn fmodf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fmodf(x, y) }
}

#[inline(always)]
pub fn rintf(x: f32) -> f32 {
    unsafe { ffi::rintf(x) }
}

#[inline(always)]
pub fn roundf(x: f32) -> f32 {
    unsafe { ffi::roundf(x) }
}

#[inline(always)]
pub fn roundevenf(x: f32) -> f32 {
    unsafe { ffi::roundevenf(x) }
}

#[inline(always)]
pub fn floorf(x: f32) -> f32 {
    unsafe { ffi::floorf(x) }
}

#[inline(always)]
pub fn ceilf(x: f32) -> f32 {
    unsafe { ffi::ceilf(x) }
}

#[inline(always)]
pub fn truncf(x: f32) -> f32 {
    unsafe { ffi::truncf(x) }
}

#[inline(always)]
pub fn fmaf(x: f32, y: f32, z: f32) -> f32 {
    unsafe { ffi::fmaf(x, y, z) }
}

#[inline(always)]
pub fn sqrtf(x: f32) -> f32 {
    unsafe { ffi::sqrtf(x) }
}

#[inline(always)]
pub fn acoshf(x: f32) -> f32 {
    unsafe { ffi::acoshf(x) }
}

#[inline(always)]
pub fn asinhf(x: f32) -> f32 {
    unsafe { ffi::asinhf(x) }
}

#[inline(always)]
pub fn atanhf(x: f32) -> f32 {
    unsafe { ffi::atanhf(x) }
}

#[inline(always)]
pub fn copysignf(x: f32, y: f32) -> f32 {
    unsafe { ffi::copysignf(x, y) }
}

#[inline(always)]
pub fn erfcf(x: f32) -> f32 {
    unsafe { ffi::erfcf(x) }
}

#[inline(always)]
pub fn exp10f(x: f32) -> f32 {
    unsafe { ffi::exp10f(x) }
}

#[inline(always)]
pub fn fabsf(x: f32) -> f32 {
    unsafe { ffi::fabsf(x) }
}

#[inline(always)]
pub fn fdimf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fdimf(x, y) }
}

#[inline(always)]
pub fn fmaxf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fmaxf(x, y) }
}

#[inline(always)]
pub fn fminf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fminf(x, y) }
}

#[inline(always)]
pub fn fmaximumf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fmaximumf(x, y) }
}

#[inline(always)]
pub fn fminimumf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fminimumf(x, y) }
}

#[inline(always)]
pub fn fmaximum_numf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fmaximum_numf(x, y) }
}

#[inline(always)]
pub fn fminimum_numf(x: f32, y: f32) -> f32 {
    unsafe { ffi::fminimum_numf(x, y) }
}

#[inline(always)]
pub fn frexpf(x: f32) -> (f32, i32) {
    let mut exp: c_int = 0;
    let m = unsafe { ffi::frexpf(x, &mut exp) };
    (m, exp as i32)
}

#[inline(always)]
pub fn ilogbf(x: f32) -> i32 {
    unsafe { ffi::ilogbf(x) as i32 }
}

#[inline(always)]
pub fn j0f(x: f32) -> f32 {
    unsafe { ffi::j0f(x) }
}

#[inline(always)]
pub fn j1f(x: f32) -> f32 {
    unsafe { ffi::j1f(x) }
}

#[inline(always)]
pub fn jnf(n: i32, x: f32) -> f32 {
    unsafe { ffi::jnf(n as c_int, x) }
}

#[inline(always)]
pub fn ldexpf(x: f32, n: i32) -> f32 {
    unsafe { ffi::ldexpf(x, n as c_int) }
}

#[inline(always)]
pub fn lgammaf(x: f32) -> f32 {
    unsafe { ffi::lgammaf(x) }
}

#[inline(always)]
pub fn lgammaf_r(x: f32) -> (f32, i32) {
    let mut sign: c_int = 0;
    let v = unsafe { ffi::lgammaf_r(x, &mut sign) };
    (v, sign as i32)
}

#[inline(always)]
pub fn modff(x: f32) -> (f32, f32) {
    let mut int: f32 = 0.0;
    let frac = unsafe { ffi::modff(x, &mut int) };
    (frac, int)
}

#[inline(always)]
pub fn nextafterf(x: f32, y: f32) -> f32 {
    unsafe { ffi::nextafterf(x, y) }
}

#[inline(always)]
pub fn remainderf(x: f32, y: f32) -> f32 {
    unsafe { ffi::remainderf(x, y) }
}

#[inline(always)]
pub fn remquof(x: f32, y: f32) -> (f32, i32) {
    let mut quo: c_int = 0;
    let r = unsafe { ffi::remquof(x, y, &mut quo) };
    (r, quo as i32)
}

#[inline(always)]
pub fn scalbnf(x: f32, n: i32) -> f32 {
    unsafe { ffi::scalbnf(x, n as c_int) }
}

#[inline(always)]
pub fn sincosf(x: f32) -> (f32, f32) {
    let mut s: f32 = 0.0;
    let mut c: f32 = 0.0;
    unsafe { ffi::sincosf(x, &mut s, &mut c) };
    (s, c)
}

#[inline(always)]
pub fn tgammaf(x: f32) -> f32 {
    unsafe { ffi::tgammaf(x) }
}

#[inline(always)]
pub fn y0f(x: f32) -> f32 {
    unsafe { ffi::y0f(x) }
}

#[inline(always)]
pub fn y1f(x: f32) -> f32 {
    unsafe { ffi::y1f(x) }
}

#[inline(always)]
pub fn ynf(n: i32, x: f32) -> f32 {
    unsafe { ffi::ynf(n as c_int, x) }
}

// f64 wrappers

#[inline(always)]
pub fn exp(x: f64) -> f64 {
    unsafe { ffi::exp(x) }
}

#[inline(always)]
pub fn exp2(x: f64) -> f64 {
    unsafe { ffi::exp2(x) }
}

#[inline(always)]
pub fn expm1(x: f64) -> f64 {
    unsafe { ffi::expm1(x) }
}

#[inline(always)]
pub fn log(x: f64) -> f64 {
    unsafe { ffi::log(x) }
}

#[inline(always)]
pub fn log2(x: f64) -> f64 {
    unsafe { ffi::log2(x) }
}

#[inline(always)]
pub fn log10(x: f64) -> f64 {
    unsafe { ffi::log10(x) }
}

#[inline(always)]
pub fn log1p(x: f64) -> f64 {
    unsafe { ffi::log1p(x) }
}

#[inline(always)]
pub fn pow(x: f64, y: f64) -> f64 {
    unsafe { ffi::pow(x, y) }
}

#[inline(always)]
pub fn sin(x: f64) -> f64 {
    unsafe { ffi::sin(x) }
}

#[inline(always)]
pub fn cos(x: f64) -> f64 {
    unsafe { ffi::cos(x) }
}

#[inline(always)]
pub fn tan(x: f64) -> f64 {
    unsafe { ffi::tan(x) }
}

#[inline(always)]
pub fn asin(x: f64) -> f64 {
    unsafe { ffi::asin(x) }
}

#[inline(always)]
pub fn acos(x: f64) -> f64 {
    unsafe { ffi::acos(x) }
}

#[inline(always)]
pub fn atan(x: f64) -> f64 {
    unsafe { ffi::atan(x) }
}

#[inline(always)]
pub fn atan2(y: f64, x: f64) -> f64 {
    unsafe { ffi::atan2(y, x) }
}

#[inline(always)]
pub fn sinh(x: f64) -> f64 {
    unsafe { ffi::sinh(x) }
}

#[inline(always)]
pub fn cosh(x: f64) -> f64 {
    unsafe { ffi::cosh(x) }
}

#[inline(always)]
pub fn tanh(x: f64) -> f64 {
    unsafe { ffi::tanh(x) }
}

#[inline(always)]
pub fn cbrt(x: f64) -> f64 {
    unsafe { ffi::cbrt(x) }
}

#[inline(always)]
pub fn hypot(x: f64, y: f64) -> f64 {
    unsafe { ffi::hypot(x, y) }
}

#[inline(always)]
pub fn erf(x: f64) -> f64 {
    unsafe { ffi::erf(x) }
}

#[inline(always)]
pub fn fmod(x: f64, y: f64) -> f64 {
    unsafe { ffi::fmod(x, y) }
}

#[inline(always)]
pub fn rint(x: f64) -> f64 {
    unsafe { ffi::rint(x) }
}

#[inline(always)]
pub fn round(x: f64) -> f64 {
    unsafe { ffi::round(x) }
}

#[inline(always)]
pub fn roundeven(x: f64) -> f64 {
    unsafe { ffi::roundeven(x) }
}

#[inline(always)]
pub fn floor(x: f64) -> f64 {
    unsafe { ffi::floor(x) }
}

#[inline(always)]
pub fn ceil(x: f64) -> f64 {
    unsafe { ffi::ceil(x) }
}

#[inline(always)]
pub fn trunc(x: f64) -> f64 {
    unsafe { ffi::trunc(x) }
}

#[inline(always)]
pub fn fma(x: f64, y: f64, z: f64) -> f64 {
    unsafe { ffi::fma(x, y, z) }
}

#[inline(always)]
pub fn sqrt(x: f64) -> f64 {
    unsafe { ffi::sqrt(x) }
}

#[inline(always)]
pub fn acosh(x: f64) -> f64 {
    unsafe { ffi::acosh(x) }
}

#[inline(always)]
pub fn asinh(x: f64) -> f64 {
    unsafe { ffi::asinh(x) }
}

#[inline(always)]
pub fn atanh(x: f64) -> f64 {
    unsafe { ffi::atanh(x) }
}

#[inline(always)]
pub fn copysign(x: f64, y: f64) -> f64 {
    unsafe { ffi::copysign(x, y) }
}

#[inline(always)]
pub fn erfc(x: f64) -> f64 {
    unsafe { ffi::erfc(x) }
}

#[inline(always)]
pub fn exp10(x: f64) -> f64 {
    unsafe { ffi::exp10(x) }
}

#[inline(always)]
pub fn fabs(x: f64) -> f64 {
    unsafe { ffi::fabs(x) }
}

#[inline(always)]
pub fn fdim(x: f64, y: f64) -> f64 {
    unsafe { ffi::fdim(x, y) }
}

#[inline(always)]
pub fn fmax(x: f64, y: f64) -> f64 {
    unsafe { ffi::fmax(x, y) }
}

#[inline(always)]
pub fn fmin(x: f64, y: f64) -> f64 {
    unsafe { ffi::fmin(x, y) }
}

#[inline(always)]
pub fn fmaximum(x: f64, y: f64) -> f64 {
    unsafe { ffi::fmaximum(x, y) }
}

#[inline(always)]
pub fn fminimum(x: f64, y: f64) -> f64 {
    unsafe { ffi::fminimum(x, y) }
}

#[inline(always)]
pub fn fmaximum_num(x: f64, y: f64) -> f64 {
    unsafe { ffi::fmaximum_num(x, y) }
}

#[inline(always)]
pub fn fminimum_num(x: f64, y: f64) -> f64 {
    unsafe { ffi::fminimum_num(x, y) }
}

#[inline(always)]
pub fn frexp(x: f64) -> (f64, i32) {
    let mut exp: c_int = 0;
    let m = unsafe { ffi::frexp(x, &mut exp) };
    (m, exp as i32)
}

#[inline(always)]
pub fn ilogb(x: f64) -> i32 {
    unsafe { ffi::ilogb(x) as i32 }
}

#[inline(always)]
pub fn j0(x: f64) -> f64 {
    unsafe { ffi::j0(x) }
}

#[inline(always)]
pub fn j1(x: f64) -> f64 {
    unsafe { ffi::j1(x) }
}

#[inline(always)]
pub fn jn(n: i32, x: f64) -> f64 {
    unsafe { ffi::jn(n as c_int, x) }
}

#[inline(always)]
pub fn ldexp(x: f64, n: i32) -> f64 {
    unsafe { ffi::ldexp(x, n as c_int) }
}

#[inline(always)]
pub fn lgamma(x: f64) -> f64 {
    unsafe { ffi::lgamma(x) }
}

#[inline(always)]
pub fn lgamma_r(x: f64) -> (f64, i32) {
    let mut sign: c_int = 0;
    let v = unsafe { ffi::lgamma_r(x, &mut sign) };
    (v, sign as i32)
}

#[inline(always)]
pub fn modf(x: f64) -> (f64, f64) {
    let mut int: f64 = 0.0;
    let frac = unsafe { ffi::modf(x, &mut int) };
    (frac, int)
}

#[inline(always)]
pub fn nextafter(x: f64, y: f64) -> f64 {
    unsafe { ffi::nextafter(x, y) }
}

#[inline(always)]
pub fn remainder(x: f64, y: f64) -> f64 {
    unsafe { ffi::remainder(x, y) }
}

#[inline(always)]
pub fn remquo(x: f64, y: f64) -> (f64, i32) {
    let mut quo: c_int = 0;
    let r = unsafe { ffi::remquo(x, y, &mut quo) };
    (r, quo as i32)
}

#[inline(always)]
pub fn scalbn(x: f64, n: i32) -> f64 {
    unsafe { ffi::scalbn(x, n as c_int) }
}

#[inline(always)]
pub fn sincos(x: f64) -> (f64, f64) {
    let mut s: f64 = 0.0;
    let mut c: f64 = 0.0;
    unsafe { ffi::sincos(x, &mut s, &mut c) };
    (s, c)
}

#[inline(always)]
pub fn tgamma(x: f64) -> f64 {
    unsafe { ffi::tgamma(x) }
}

#[inline(always)]
pub fn y0(x: f64) -> f64 {
    unsafe { ffi::y0(x) }
}

#[inline(always)]
pub fn y1(x: f64) -> f64 {
    unsafe { ffi::y1(x) }
}

#[inline(always)]
pub fn yn(n: i32, x: f64) -> f64 {
    unsafe { ffi::yn(n as c_int, x) }
}
