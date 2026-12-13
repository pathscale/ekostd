//! C standard math symbol definitions backed by `libm`, used when nothing better is linked.
//!
//! A platform or compiler-provided math library, when linked ahead of these symbols,
//! takes precedence over these fallback definitions.

use core::ffi::c_int;

// f32 C symbols

#[unsafe(no_mangle)]
pub extern "C" fn expf(x: f32) -> f32 {
    crate::math::expf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn exp2f(x: f32) -> f32 {
    crate::math::exp2f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn expm1f(x: f32) -> f32 {
    crate::math::expm1f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn logf(x: f32) -> f32 {
    crate::math::logf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log2f(x: f32) -> f32 {
    crate::math::log2f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log10f(x: f32) -> f32 {
    crate::math::log10f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log1pf(x: f32) -> f32 {
    crate::math::log1pf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn powf(x: f32, y: f32) -> f32 {
    crate::math::powf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn sinf(x: f32) -> f32 {
    crate::math::sinf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn cosf(x: f32) -> f32 {
    crate::math::cosf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn tanf(x: f32) -> f32 {
    crate::math::tanf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn asinf(x: f32) -> f32 {
    crate::math::asinf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn acosf(x: f32) -> f32 {
    crate::math::acosf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atanf(x: f32) -> f32 {
    crate::math::atanf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atan2f(y: f32, x: f32) -> f32 {
    crate::math::atan2f(y, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn sinhf(x: f32) -> f32 {
    crate::math::sinhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn coshf(x: f32) -> f32 {
    crate::math::coshf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn tanhf(x: f32) -> f32 {
    crate::math::tanhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn cbrtf(x: f32) -> f32 {
    crate::math::cbrtf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn hypotf(x: f32, y: f32) -> f32 {
    crate::math::hypotf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn erff(x: f32) -> f32 {
    crate::math::erff(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmodf(x: f32, y: f32) -> f32 {
    crate::math::fmodf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn rintf(x: f32) -> f32 {
    crate::math::rintf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn roundf(x: f32) -> f32 {
    crate::math::roundf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn roundevenf(x: f32) -> f32 {
    crate::math::roundevenf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn floorf(x: f32) -> f32 {
    crate::math::floorf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn ceilf(x: f32) -> f32 {
    crate::math::ceilf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn truncf(x: f32) -> f32 {
    crate::math::truncf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaf(x: f32, y: f32, z: f32) -> f32 {
    crate::math::fmaf(x, y, z)
}

#[unsafe(no_mangle)]
pub extern "C" fn sqrtf(x: f32) -> f32 {
    crate::math::sqrtf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn acoshf(x: f32) -> f32 {
    crate::math::acoshf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn asinhf(x: f32) -> f32 {
    crate::math::asinhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atanhf(x: f32) -> f32 {
    crate::math::atanhf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn copysignf(x: f32, y: f32) -> f32 {
    crate::math::copysignf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn erfcf(x: f32) -> f32 {
    crate::math::erfcf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn exp10f(x: f32) -> f32 {
    crate::math::exp10f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fabsf(x: f32) -> f32 {
    crate::math::fabsf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fdimf(x: f32, y: f32) -> f32 {
    crate::math::fdimf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaxf(x: f32, y: f32) -> f32 {
    crate::math::fmaxf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fminf(x: f32, y: f32) -> f32 {
    crate::math::fminf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaximumf(x: f32, y: f32) -> f32 {
    crate::math::fmaximumf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fminimumf(x: f32, y: f32) -> f32 {
    crate::math::fminimumf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaximum_numf(x: f32, y: f32) -> f32 {
    crate::math::fmaximum_numf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fminimum_numf(x: f32, y: f32) -> f32 {
    crate::math::fminimum_numf(x, y)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn frexpf(x: f32, exp: *mut c_int) -> f32 {
    let (m, e) = crate::math::frexpf(x);
    unsafe {
        *exp = e as c_int;
    }
    m
}

#[unsafe(no_mangle)]
pub extern "C" fn ilogbf(x: f32) -> c_int {
    crate::math::ilogbf(x) as c_int
}

#[unsafe(no_mangle)]
pub extern "C" fn j0f(x: f32) -> f32 {
    crate::math::j0f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn j1f(x: f32) -> f32 {
    crate::math::j1f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn jnf(n: c_int, x: f32) -> f32 {
    crate::math::jnf(n as i32, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn ldexpf(x: f32, n: c_int) -> f32 {
    crate::math::ldexpf(x, n as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn lgammaf(x: f32) -> f32 {
    crate::math::lgammaf(x)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lgammaf_r(x: f32, signp: *mut c_int) -> f32 {
    let (v, s) = crate::math::lgammaf_r(x);
    unsafe {
        *signp = s as c_int;
    }
    v
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn modff(x: f32, iptr: *mut f32) -> f32 {
    let (frac, int) = crate::math::modff(x);
    unsafe {
        *iptr = int;
    }
    frac
}

#[unsafe(no_mangle)]
pub extern "C" fn nextafterf(x: f32, y: f32) -> f32 {
    crate::math::nextafterf(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn remainderf(x: f32, y: f32) -> f32 {
    crate::math::remainderf(x, y)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn remquof(x: f32, y: f32, quo: *mut c_int) -> f32 {
    let (r, q) = crate::math::remquof(x, y);
    unsafe {
        *quo = q as c_int;
    }
    r
}

#[unsafe(no_mangle)]
pub extern "C" fn scalbnf(x: f32, n: c_int) -> f32 {
    crate::math::scalbnf(x, n as i32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sincosf(x: f32, s: *mut f32, c: *mut f32) {
    let (sv, cv) = crate::math::sincosf(x);
    unsafe {
        *s = sv;
        *c = cv;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn tgammaf(x: f32) -> f32 {
    crate::math::tgammaf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn y0f(x: f32) -> f32 {
    crate::math::y0f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn y1f(x: f32) -> f32 {
    crate::math::y1f(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn ynf(n: c_int, x: f32) -> f32 {
    crate::math::ynf(n as i32, x)
}

// f64 C symbols

#[unsafe(no_mangle)]
pub extern "C" fn exp(x: f64) -> f64 {
    crate::math::exp(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn exp2(x: f64) -> f64 {
    crate::math::exp2(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn expm1(x: f64) -> f64 {
    crate::math::expm1(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log(x: f64) -> f64 {
    crate::math::log(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log2(x: f64) -> f64 {
    crate::math::log2(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log10(x: f64) -> f64 {
    crate::math::log10(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn log1p(x: f64) -> f64 {
    crate::math::log1p(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn pow(x: f64, y: f64) -> f64 {
    crate::math::pow(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn sin(x: f64) -> f64 {
    crate::math::sin(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn cos(x: f64) -> f64 {
    crate::math::cos(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn tan(x: f64) -> f64 {
    crate::math::tan(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn asin(x: f64) -> f64 {
    crate::math::asin(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn acos(x: f64) -> f64 {
    crate::math::acos(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atan(x: f64) -> f64 {
    crate::math::atan(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atan2(y: f64, x: f64) -> f64 {
    crate::math::atan2(y, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn sinh(x: f64) -> f64 {
    crate::math::sinh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn cosh(x: f64) -> f64 {
    crate::math::cosh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn tanh(x: f64) -> f64 {
    crate::math::tanh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn cbrt(x: f64) -> f64 {
    crate::math::cbrt(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn hypot(x: f64, y: f64) -> f64 {
    crate::math::hypot(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn erf(x: f64) -> f64 {
    crate::math::erf(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmod(x: f64, y: f64) -> f64 {
    crate::math::fmod(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn rint(x: f64) -> f64 {
    crate::math::rint(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn round(x: f64) -> f64 {
    crate::math::round(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn roundeven(x: f64) -> f64 {
    crate::math::roundeven(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn floor(x: f64) -> f64 {
    crate::math::floor(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn ceil(x: f64) -> f64 {
    crate::math::ceil(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn trunc(x: f64) -> f64 {
    crate::math::trunc(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fma(x: f64, y: f64, z: f64) -> f64 {
    crate::math::fma(x, y, z)
}

#[unsafe(no_mangle)]
pub extern "C" fn sqrt(x: f64) -> f64 {
    crate::math::sqrt(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn acosh(x: f64) -> f64 {
    crate::math::acosh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn asinh(x: f64) -> f64 {
    crate::math::asinh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn atanh(x: f64) -> f64 {
    crate::math::atanh(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn copysign(x: f64, y: f64) -> f64 {
    crate::math::copysign(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn erfc(x: f64) -> f64 {
    crate::math::erfc(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn exp10(x: f64) -> f64 {
    crate::math::exp10(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fabs(x: f64) -> f64 {
    crate::math::fabs(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn fdim(x: f64, y: f64) -> f64 {
    crate::math::fdim(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmax(x: f64, y: f64) -> f64 {
    crate::math::fmax(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmin(x: f64, y: f64) -> f64 {
    crate::math::fmin(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaximum(x: f64, y: f64) -> f64 {
    crate::math::fmaximum(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fminimum(x: f64, y: f64) -> f64 {
    crate::math::fminimum(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fmaximum_num(x: f64, y: f64) -> f64 {
    crate::math::fmaximum_num(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn fminimum_num(x: f64, y: f64) -> f64 {
    crate::math::fminimum_num(x, y)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn frexp(x: f64, exp: *mut c_int) -> f64 {
    let (m, e) = crate::math::frexp(x);
    unsafe {
        *exp = e as c_int;
    }
    m
}

#[unsafe(no_mangle)]
pub extern "C" fn ilogb(x: f64) -> c_int {
    crate::math::ilogb(x) as c_int
}

#[unsafe(no_mangle)]
pub extern "C" fn j0(x: f64) -> f64 {
    crate::math::j0(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn j1(x: f64) -> f64 {
    crate::math::j1(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn jn(n: c_int, x: f64) -> f64 {
    crate::math::jn(n as i32, x)
}

#[unsafe(no_mangle)]
pub extern "C" fn ldexp(x: f64, n: c_int) -> f64 {
    crate::math::ldexp(x, n as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn lgamma(x: f64) -> f64 {
    crate::math::lgamma(x)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lgamma_r(x: f64, signp: *mut c_int) -> f64 {
    let (v, s) = crate::math::lgamma_r(x);
    unsafe {
        *signp = s as c_int;
    }
    v
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn modf(x: f64, iptr: *mut f64) -> f64 {
    let (frac, int) = crate::math::modf(x);
    unsafe {
        *iptr = int;
    }
    frac
}

#[unsafe(no_mangle)]
pub extern "C" fn nextafter(x: f64, y: f64) -> f64 {
    crate::math::nextafter(x, y)
}

#[unsafe(no_mangle)]
pub extern "C" fn remainder(x: f64, y: f64) -> f64 {
    crate::math::remainder(x, y)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn remquo(x: f64, y: f64, quo: *mut c_int) -> f64 {
    let (r, q) = crate::math::remquo(x, y);
    unsafe {
        *quo = q as c_int;
    }
    r
}

#[unsafe(no_mangle)]
pub extern "C" fn scalbn(x: f64, n: c_int) -> f64 {
    crate::math::scalbn(x, n as i32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sincos(x: f64, s: *mut f64, c: *mut f64) {
    let (sv, cv) = crate::math::sincos(x);
    unsafe {
        *s = sv;
        *c = cv;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn tgamma(x: f64) -> f64 {
    crate::math::tgamma(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn y0(x: f64) -> f64 {
    crate::math::y0(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn y1(x: f64) -> f64 {
    crate::math::y1(x)
}

#[unsafe(no_mangle)]
pub extern "C" fn yn(n: c_int, x: f64) -> f64 {
    crate::math::yn(n as i32, x)
}
