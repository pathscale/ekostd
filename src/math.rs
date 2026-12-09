//! The platform's `libm`, and pure-Rust IEEE-754 routines for the rest.
//!
//! `f64::ln` and `f64::powf` are `std` rather than `core`, and the reason is not that they are
//! hard: it is that they are not Rust. `std` declares the C symbols and calls them, and every
//! process that links `libc` already has them. So a `no_std` caller that wants a logarithm has
//! two choices, and one of them is a second implementation of the same arithmetic.
//!
//! **The Rust `libm` crate is that second implementation.** It is a port of MUSL's, it is
//! correct, and it is still a different set of bits from the one `std` would have called on this
//! machine. Two implementations agreeing to the last ulp is a thing to verify rather than assume,
//! and a scoring function that changes answers when a crate stops linking `std` is a bug nobody
//! goes looking for. Declaring the symbol is smaller than vendoring the algorithm.
//!
//! Where a symbol is absent on freestanding targets or has no C counterpart (`powi`), standard
//! IEEE-754 and FDLIBM algorithms provide deterministic answers across every backend.

// libm is a separate library on Linux and part of libSystem on Apple targets, so `m` is linked
// only off Apple. On Apple the symbols come from libSystem, which every image already links.
#[cfg(not(any(target_os = "none", target_os = "uefi")))]
#[cfg_attr(not(target_vendor = "apple"), link(name = "m"))]
extern "C" {
    #[cfg(all(target_arch = "x86_64", target_os = "linux", not(feature = "native-sqrt")))]
    #[link_name = "sqrt"]
    fn c_sqrt(x: f64) -> f64;
    #[cfg(all(target_arch = "x86_64", target_os = "linux", not(feature = "native-sqrt")))]
    #[link_name = "sqrtf"]
    fn c_sqrtf(x: f32) -> f32;
    fn log(x: f64) -> f64;
    fn pow(x: f64, y: f64) -> f64;
    #[link_name = "floor"]
    fn c_floor(x: f64) -> f64;
    #[link_name = "ceil"]
    fn c_ceil(x: f64) -> f64;
    #[link_name = "trunc"]
    fn c_trunc(x: f64) -> f64;
}

const LN2_HI: f64 = f64::from_bits(0x3fe6_2e42_fefa_0000);
const LN2_LO: f64 = f64::from_bits(0x3dea_39ef_3579_3c76);
const INV_LN2: f64 = core::f64::consts::LOG2_E;
const IVLN2HI: f64 = f64::from_bits(0x3ff7_1547_6520_0000);
const IVLN2LO: f64 = 1.675_171_316_488_651_1e-10;

const LG1: f64 = f64::from_bits(0x3fe5_5555_5555_5593);
const LG2: f64 = f64::from_bits(0x3fd9_9999_9997_fa04);
const LG3: f64 = f64::from_bits(0x3fd2_4924_9422_9359);
const LG4: f64 = f64::from_bits(0x3fcc_71c5_1d8e_78af);
const LG5: f64 = f64::from_bits(0x3fc7_4664_96cb_03de);
const LG6: f64 = f64::from_bits(0x3fc3_9a09_d078_c69f);
const LG7: f64 = f64::from_bits(0x3fc2_f112_df3e_5244);

const EXP_P1: f64 = f64::from_bits(0x3fc5_5555_5555_553e);
const EXP_P2: f64 = f64::from_bits(0xbf66_c16c_16be_bd93);
const EXP_P3: f64 = f64::from_bits(0x3f11_566a_af25_de2c);
const EXP_P4: f64 = f64::from_bits(0xbebb_bd41_c5d2_6bf1);
const EXP_P5: f64 = f64::from_bits(0x3e66_3769_72be_a4d0);

/// The natural logarithm.
///
/// Rust calls this `ln` and C calls it `log`, which is worth the rename: C's `log10` and Rust's
/// `log` mean different things, so a binding that kept the C spelling would read as the wrong
/// function to anyone who knows the other language.
///
/// Edge cases are the platform's and are the ones `std` documents, because they are the same
/// call: `ln(0.0)` is negative infinity, a negative argument is NaN.
pub fn ln(x: f64) -> f64 {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::math::ln(x)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        ln_pure(x)
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { log(x) }
    }
}

/// `x` raised to `y`.
pub fn powf(x: f64, y: f64) -> f64 {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::math::powf(x, y)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        powf_pure(x, y)
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { pow(x, y) }
    }
}

/// The largest integer not above `x`, as `f64::floor` would give it with `std`.
pub fn floor(x: f64) -> f64 {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::math::floor(x)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        if x.is_nan() || x.is_infinite() || x == 0.0 {
            return x;
        }
        let t = trunc_f64_bits(x);
        if x < t { t - 1.0 } else { t }
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { c_floor(x) }
    }
}

/// The smallest integer not below `x`, as `f64::ceil` would give it with `std`.
pub fn ceil(x: f64) -> f64 {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::math::ceil(x)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        if x.is_nan() || x.is_infinite() || x == 0.0 {
            return x;
        }
        let t = trunc_f64_bits(x);
        if x > t { t + 1.0 } else { t }
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { c_ceil(x) }
    }
}

/// `x` with its fractional part dropped, rounding toward zero, as `f64::trunc` would.
pub fn trunc(x: f64) -> f64 {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        ::libc_rs::math::trunc(x)
    }
    #[cfg(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")))]
    {
        if x.is_nan() || x.is_infinite() || x == 0.0 {
            return x;
        }
        trunc_f64_bits(x)
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi")))]
    {
        unsafe { c_trunc(x) }
    }
}

#[cfg(any(
    not(any(target_arch = "aarch64", target_arch = "x86_64")),
    all(target_arch = "aarch64", not(target_feature = "neon")),
    all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi"))
))]
fn isqrt_u128(mut n: u128) -> u128 {
    let mut res: u128 = 0;
    let mut bit: u128 = 1u128 << 106;
    while bit > n {
        bit >>= 2;
    }
    while bit != 0 {
        if n >= res + bit {
            n -= res + bit;
            res = (res >> 1) + bit;
        } else {
            res >>= 1;
        }
        bit >>= 2;
    }
    res
}

/// The non-negative square root of `x`, rounded to nearest-even under IEEE-754.
// Under our compiler this is the sqrt intrinsic; the blocks below are the rustc fallbacks.
#[inline]
pub fn sqrt(x: f64) -> f64 {
    #[cfg(eko)]
    {
        core::intrinsics::sqrtf64(x)
    }
    #[cfg(all(not(eko), target_arch = "aarch64", target_feature = "neon"))]
    {
        let out: f64;
        // SAFETY: `fsqrt` is a pure scalar IEEE-754 square root instruction on aarch64.
        unsafe {
            core::arch::asm!(
                "fsqrt {out:d}, {x:d}",
                x = in(vreg) x,
                out = lateout(vreg) out,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        out
    }
    #[cfg(all(not(eko), target_arch = "x86_64", target_os = "linux", feature = "native-sqrt"))]
    {
        core::intrinsics::sqrtf64(x)
    }
    #[cfg(all(not(eko), target_arch = "x86_64", target_os = "linux", not(feature = "native-sqrt")))]
    {
        // SAFETY: the platform libm accepts and returns a scalar of this type.
        unsafe { c_sqrt(x) }
    }
    #[cfg(all(
        not(eko),
        target_arch = "x86_64",
        not(any(target_os = "linux", target_os = "none", target_os = "uefi"))
    ))]
    {
        let out: f64;
        // SAFETY: `sqrtsd` is a pure scalar IEEE-754 square root instruction in baseline x86-64 SSE2.
        unsafe {
            core::arch::asm!(
                "sqrtsd {out}, {x}",
                x = in(xmm_reg) x,
                out = lateout(xmm_reg) out,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        out
    }
    #[cfg(all(
        not(eko),
        any(
            not(any(target_arch = "aarch64", target_arch = "x86_64")),
            all(target_arch = "aarch64", not(target_feature = "neon")),
            all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi"))
        )
    ))]
    {
        let bits = x.to_bits();
        let sign = bits >> 63;
        let exp_raw = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & 0x000f_ffff_ffff_ffff;

        if exp_raw == 0x7ff {
            if frac != 0 {
                return f64::from_bits(bits | 0x0008_0000_0000_0000);
            }
            return if sign == 0 { x } else { f64::NAN };
        }
        if (bits & 0x7fff_ffff_ffff_ffff) == 0 {
            return x;
        }
        if sign != 0 {
            return f64::NAN;
        }

        let (mut m, mut e) = if exp_raw == 0 {
            let shift = frac.leading_zeros() - 11;
            (frac << shift, 1 - 1023 - (shift as i32))
        } else {
            (frac | (1u64 << 52), exp_raw - 1023)
        };

        if (e & 1) != 0 {
            m <<= 1;
            e -= 1;
        }
        let e_out = e / 2;

        let scaled = (m as u128) << 54;
        let q = isqrt_u128(scaled);
        let q_sig = (q >> 1) as u64;
        let q_rounded = q_sig + ((q & 1) as u64);

        let out_bits = (((e_out + 1023) as u64) << 52) + (q_rounded - (1u64 << 52));
        f64::from_bits(out_bits)
    }
}

/// The non-negative square root of `x` (`f32`), rounded to nearest-even under IEEE-754.
// Under our compiler this is the sqrt intrinsic; the blocks below are the rustc fallbacks.
#[inline]
pub fn sqrt_f32(x: f32) -> f32 {
    #[cfg(eko)]
    {
        core::intrinsics::sqrtf32(x)
    }
    #[cfg(all(not(eko), target_arch = "aarch64", target_feature = "neon"))]
    {
        let out: f32;
        // SAFETY: `fsqrt` is a pure scalar IEEE-754 square root instruction on aarch64.
        unsafe {
            core::arch::asm!(
                "fsqrt {out:s}, {x:s}",
                x = in(vreg) x,
                out = lateout(vreg) out,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        out
    }
    #[cfg(all(not(eko), target_arch = "x86_64", target_os = "linux", feature = "native-sqrt"))]
    {
        core::intrinsics::sqrtf32(x)
    }
    #[cfg(all(not(eko), target_arch = "x86_64", target_os = "linux", not(feature = "native-sqrt")))]
    {
        // SAFETY: the platform libm accepts and returns a scalar of this type.
        unsafe { c_sqrtf(x) }
    }
    #[cfg(all(
        not(eko),
        target_arch = "x86_64",
        not(any(target_os = "linux", target_os = "none", target_os = "uefi"))
    ))]
    {
        let out: f32;
        // SAFETY: `sqrtss` is a pure scalar IEEE-754 square root instruction in baseline x86-64 SSE.
        unsafe {
            core::arch::asm!(
                "sqrtss {out}, {x}",
                x = in(xmm_reg) x,
                out = lateout(xmm_reg) out,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        out
    }
    #[cfg(all(
        not(eko),
        any(
            not(any(target_arch = "aarch64", target_arch = "x86_64")),
            all(target_arch = "aarch64", not(target_feature = "neon")),
            all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi"))
        )
    ))]
    {
        sqrt(x as f64) as f32
    }
}

fn trunc_f64_bits(x: f64) -> f64 {
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1023;
    if exp < 0 {
        return f64::from_bits(bits & (1u64 << 63));
    }
    if exp >= 52 {
        return x;
    }
    let mask = (1u64 << (52 - exp)) - 1;
    f64::from_bits(bits & !mask)
}

fn trunc_f32_bits(x: f32) -> f32 {
    let bits = x.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    if exp < 0 {
        return f32::from_bits(bits & (1u32 << 31));
    }
    if exp >= 23 {
        return x;
    }
    let mask = (1u32 << (23 - exp)) - 1;
    f32::from_bits(bits & !mask)
}

/// The largest integer not above `x` (`f32`).
pub fn floor_f32(x: f32) -> f32 {
    if x.is_nan() || x.is_infinite() || x == 0.0 {
        return x;
    }
    let t = trunc_f32_bits(x);
    if x < t { t - 1.0 } else { t }
}

/// The smallest integer not below `x` (`f32`).
pub fn ceil_f32(x: f32) -> f32 {
    if x.is_nan() || x.is_infinite() || x == 0.0 {
        return x;
    }
    let t = trunc_f32_bits(x);
    if x > t { t + 1.0 } else { t }
}

fn decompose_log_arg(x: f64) -> Result<(i32, f64), f64> {
    if x.is_nan() || x < 0.0 {
        return Err(f64::NAN);
    }
    if x == 0.0 {
        return Err(f64::NEG_INFINITY);
    }
    if x == f64::INFINITY {
        return Err(f64::INFINITY);
    }
    if x == 1.0 {
        return Err(0.0);
    }
    let mut ux = x.to_bits();
    let mut k = ((ux >> 52) as i32) - 1023;
    if (ux >> 52) == 0 {
        ux = (x * ((1u64 << 52) as f64)).to_bits();
        k = ((ux >> 52) as i32) - 1023 - 52;
    }
    let mant_hi = ((ux >> 32) as u32) & 0x000f_ffff;
    let offset = (mant_hi + 0x95f64) & 0x0010_0000;
    let m_bits = (ux & 0x000f_ffff_ffff_ffff) | (((offset ^ 0x3ff0_0000) as u64) << 32);
    k += (offset >> 20) as i32;
    Ok((k, f64::from_bits(m_bits) - 1.0))
}

fn log_poly(f: f64) -> (f64, f64, f64) {
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let t1 = w * (LG2 + w * (LG4 + w * LG6));
    let t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    let r = t2 + t1;
    let hfsq = 0.5 * f * f;
    (s, hfsq, r)
}

fn ln_pure(x: f64) -> f64 {
    let (k, f) = match decompose_log_arg(x) {
        Ok(v) => v,
        Err(special) => return special,
    };
    let (s, hfsq, r) = log_poly(f);
    let dk = k as f64;
    dk * LN2_HI - ((hfsq - (s * (hfsq + r) + dk * LN2_LO)) - f)
}

/// The base-2 logarithm of `x`.
pub fn log2(x: f64) -> f64 {
    let (k, f) = match decompose_log_arg(x) {
        Ok(v) => v,
        Err(special) => return special,
    };
    let (s, hfsq, r) = log_poly(f);
    let f_hfsq = f - hfsq;
    let hi = f64::from_bits(f_hfsq.to_bits() & 0xffff_ffff_0000_0000);
    let lo = (f - hi) - hfsq + s * (hfsq + r);
    let val_hi = hi * IVLN2HI;
    let val_lo = (lo + hi) * IVLN2LO + lo * IVLN2HI;
    let dk = k as f64;
    let w = dk + val_hi;
    let tail = val_lo + ((dk - w) + val_hi);
    tail + w
}

/// The base-2 logarithm of `x` (`f32`).
pub fn log2_f32(x: f32) -> f32 {
    log2(x as f64) as f32
}

/// The natural logarithm of `x` (`f32`).
#[inline]
pub fn ln_f32(x: f32) -> f32 {
    #[cfg(all(eko, not(any(target_os = "uefi", target_os = "none"))))]
    {
        core::intrinsics::logf32(x)
    }
    #[cfg(not(all(eko, not(any(target_os = "uefi", target_os = "none")))))]
    {
        ln_pure(x as f64) as f32
    }
}

fn scale_pow2(y: f64, k: i32) -> f64 {
    if (-1021..=1023).contains(&k) {
        return y * f64::from_bits(((k + 1023) as u64) << 52);
    }
    if k == 1024 {
        return (y * f64::from_bits(2046u64 << 52)) * 2.0;
    }
    (y * f64::from_bits(((k + 1000 + 1023) as u64) << 52)) * f64::from_bits(23u64 << 52)
}

/// The exponential `e^x`.
pub fn exp(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x > f64::from_bits(0x4086_2e42_fefa_39ef) {
        return f64::INFINITY;
    }
    if x < f64::from_bits(0xc087_4910_d52d_3051) {
        return 0.0;
    }
    let ax_bits = x.to_bits() & 0x7fff_ffff_ffff_ffff;
    if ax_bits < 0x3e30_0000_0000_0000 {
        return 1.0 + x;
    }

    let (k, hi, lo) = if ax_bits > 0x3fd6_2e42_fefa_39ef {
        let k = if ax_bits < 0x3ff0_a2b2_3f3b_ab74 {
            if x > 0.0 { 1 } else { -1 }
        } else {
            (INV_LN2 * x + if x > 0.0 { 0.5 } else { -0.5 }) as i32
        };
        let dk = k as f64;
        (k, x - dk * LN2_HI, dk * LN2_LO)
    } else {
        (0, x, 0.0)
    };

    let r = hi - lo;
    let z = r * r;
    let c = r - z * (EXP_P1 + z * (EXP_P2 + z * (EXP_P3 + z * (EXP_P4 + z * EXP_P5))));
    if k == 0 {
        1.0 - ((r * c) / (c - 2.0) - r)
    } else {
        let y = 1.0 - ((lo - (r * c) / (2.0 - c)) - hi);
        scale_pow2(y, k)
    }
}

/// The exponential `e^x` (`f32`).
#[inline]
pub fn exp_f32(x: f32) -> f32 {
    #[cfg(all(eko, not(any(target_os = "uefi", target_os = "none"))))]
    {
        core::intrinsics::expf32(x)
    }
    #[cfg(not(all(eko, not(any(target_os = "uefi", target_os = "none")))))]
    {
        if x.is_nan() {
            return x;
        }
        if x > 89.0 {
            return f32::INFINITY;
        }
        if x < -105.0 {
            return 0.0;
        }
        exp(x as f64) as f32
    }
}

/// `x` raised to an integer power `n`.
pub fn powi(mut x: f64, n: i32) -> f64 {
    let recip = n < 0;
    let mut exp_u = n.unsigned_abs();
    let mut r = 1.0_f64;
    while exp_u != 0 {
        if (exp_u & 1) != 0 {
            r *= x;
        }
        exp_u >>= 1;
        if exp_u != 0 {
            x *= x;
        }
    }
    if recip { 1.0 / r } else { r }
}

/// `x` raised to an integer power `n` (`f32`).
pub fn powi_f32(mut x: f32, n: i32) -> f32 {
    let recip = n < 0;
    let mut exp_u = n.unsigned_abs();
    let mut r = 1.0_f32;
    while exp_u != 0 {
        if (exp_u & 1) != 0 {
            r *= x;
        }
        exp_u >>= 1;
        if exp_u != 0 {
            x *= x;
        }
    }
    if recip { 1.0 / r } else { r }
}

fn classify_integer_f64(y: f64) -> u8 {
    let ay = if y < 0.0 { -y } else { y };
    if ay >= 9_007_199_254_740_992.0 {
        return 2;
    }
    let t = trunc_f64_bits(ay);
    if t != ay {
        return 0;
    }
    if ((t as u64) & 1) == 1 { 1 } else { 2 }
}

fn powf_pure(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if y.is_infinite() {
        let ax = if x < 0.0 { -x } else { x };
        if ax == 1.0 {
            return 1.0;
        }
        return if (ax > 1.0) == (y > 0.0) { f64::INFINITY } else { 0.0 };
    }

    let y_int = classify_integer_f64(y);

    if x.is_infinite() {
        if x > 0.0 {
            return if y > 0.0 { f64::INFINITY } else { 0.0 };
        }
        return if y > 0.0 {
            if y_int == 1 { f64::NEG_INFINITY } else { f64::INFINITY }
        } else if y_int == 1 {
            -0.0
        } else {
            0.0
        };
    }

    if x == 0.0 {
        let neg_zero = (x.to_bits() >> 63) != 0;
        return if y > 0.0 {
            if neg_zero && y_int == 1 { -0.0 } else { 0.0 }
        } else if neg_zero && y_int == 1 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }

    let mut sign = 1.0;
    let ax = if x < 0.0 {
        if y_int == 0 {
            return f64::NAN;
        }
        if y_int == 1 {
            sign = -1.0;
        }
        -x
    } else {
        x
    };

    if y_int != 0 && (-64.0..=64.0).contains(&y) {
        return sign * powi(ax, y as i32);
    }

    sign * exp(y * ln_pure(ax))
}

/// `x` raised to `y` (`f32`).
pub fn powf_f32(x: f32, y: f32) -> f32 {
    powf_pure(x as f64, y as f64) as f32
}

/// The logistic sigmoid `1 / (1 + e^-x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn sigmoid_f32(x: f32) -> f32 {
    1.0 / (1.0 + exp_f32(-x))
}

/// The SiLU (Swish) activation `x * sigmoid(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn silu_f32(x: f32) -> f32 {
    x * sigmoid_f32(x)
}

/// The reciprocal square root `1 / sqrt(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn rsqrt_f32(x: f32) -> f32 {
    1.0 / sqrt_f32(x)
}

/// The reciprocal `1 / x` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn recip_f32(x: f32) -> f32 {
    1.0 / x
}

/// The hyperbolic tangent `tanh(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn tanh_f32(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    if x > 20.0 {
        return 1.0;
    }
    if x < -20.0 {
        return -1.0;
    }
    let e2x = exp_f32(2.0 * x);
    (e2x - 1.0) / (e2x + 1.0)
}

/// The Gauss error function `erf(x)` (`f32`).
#[cfg_attr(eko, inline(never))]
#[cfg_attr(not(eko), inline)]
pub fn erf_f32(x: f32) -> f32 {
    if x.is_nan() {
        return x;
    }
    let sign = if x < 0.0 { -1.0_f32 } else { 1.0_f32 };
    let ax = if x < 0.0 { -x } else { x };
    if ax > 4.0 {
        return sign;
    }
    let t = 1.0 / (1.0 + 0.3275911 * ax);
    let y = 1.0
        - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * exp_f32(-ax * ax);
    sign * y
}
