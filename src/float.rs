//! Inherent float math methods on `f32` and `f64`, where upstream keeps them: in `std`.
//!
//! `f32` and `f64` are primitives owned by `core`, and `core` has no libm, so `x.sqrt()` and
//! friends are defined in `std` (`library/std/src/f32.rs`, `f64.rs`) inside an `impl f32` block,
//! with `#[rustc_allow_incoherent_impl]` on each method to let a crate other than `core` do that.
//! This is the same arrangement, and the same attribute `bootstrap/alloc` uses for `str` and `[T]`.
//!
//! Where the repo has an intrinsic or a routine in [`crate::math`], the method calls it. The rest
//! are pure Rust in the private `kern` module below: FDLIBM-style range reduction plus minimax
//! polynomials on `f64`, with the `f32` methods computed through `f64` and rounded once.
//! Only compiled under our compiler (`cfg(eko)`): with stock rustc, `std` already defines these
//! and a second definition would be a duplicate.
//!
//! Not here, because `core` already defines them inherently (`bootstrap/core/src/num.rs`): `abs`,
//! `signum`, `copysign`, `recip`, `min`, `max`, `clamp`, `to_degrees`, `to_radians`.
//!
//! Known limits: `sin`, `cos`, `tan` reduce with a three-part pi/2, exact for `|x|` below about
//! 1.6e6 (2^20 * pi/2). Beyond that the result stays in range but loses accuracy, because there
//! is no Payne-Hanek reduction. `mul_add` is an error-free product plus a compensated sum, not a
//! hardware fma, so it can differ from a true fused result in the last bit in rare cases.

use crate::math;

/// Pure-Rust `f64` kernels. Everything takes and returns `f64`; the `f32` methods widen.
mod kern {
    use crate::math;

    const NAN: f64 = f64::NAN;
    const INF: f64 = f64::INFINITY;

    const PIO2: f64 = 1.5707963267948965580e+00;
    const PIO2_LO: f64 = 6.12323399573676603587e-17;
    const PI: f64 = 3.1415926535897931160e+00;
    const PI_LO: f64 = 1.2246467991473531772e-16;
    const PIO4: f64 = 7.85398163397448278999e-01;
    const PIO4_LO: f64 = 3.06161699786838301793e-17;
    const THREE_PIO4: f64 = 2.3561944901923448370e+00;

    const LN2: f64 = 6.93147180559945286227e-01;
    const LN2_HI: f64 = 6.93147180369123816490e-01;
    const LN2_LO: f64 = 1.90821492927058770002e-10;
    const INVLN2: f64 = 1.44269504088896338700e+00;
    const INV_LN10: f64 = 4.34294481903251827651e-01;

    #[inline]
    fn hi_word(x: f64) -> u32 {
        (x.to_bits() >> 32) as u32
    }

    #[inline]
    fn clear_low(x: f64) -> f64 {
        f64::from_bits(x.to_bits() & 0xffff_ffff_0000_0000)
    }

    #[inline]
    fn exp_field(x: f64) -> i32 {
        ((x.to_bits() >> 52) & 0x7ff) as i32
    }

    /// `x * 2^n`, correct across the whole exponent range.
    fn scalbn(mut x: f64, mut n: i32) -> f64 {
        let p1023 = f64::from_bits(0x7fe0_0000_0000_0000);
        let pm969 = f64::from_bits(0x0010_0000_0000_0000) * f64::from_bits(0x4340_0000_0000_0000);
        if n > 1023 {
            x *= p1023;
            n -= 1023;
            if n > 1023 {
                x *= p1023;
                n -= 1023;
                if n > 1023 {
                    n = 1023;
                }
            }
        } else if n < -1022 {
            x *= pm969;
            n += 1022 - 53;
            if n < -1022 {
                x *= pm969;
                n += 1022 - 53;
                if n < -1022 {
                    n = -1022;
                }
            }
        }
        x * f64::from_bits(((0x3ff + n) as u64) << 52)
    }

    // ---- sin, cos, tan ----

    const S1: f64 = -1.66666666666666324348e-01;
    const S2: f64 = 8.33333333332248946124e-03;
    const S3: f64 = -1.98412698298579493134e-04;
    const S4: f64 = 2.75573137070700676789e-06;
    const S5: f64 = -2.50507602534068634195e-08;
    const S6: f64 = 1.58969099521155010221e-10;

    const C1: f64 = 4.16666666666666019037e-02;
    const C2: f64 = -1.38888888888741095749e-03;
    const C3: f64 = 2.48015872894767294178e-05;
    const C4: f64 = -2.75573143513906633035e-07;
    const C5: f64 = 2.08757232129817482790e-09;
    const C6: f64 = -1.13596475577881948265e-11;

    const T: [f64; 13] = [
        3.33333333333334091986e-01,
        1.33333333333201242699e-01,
        5.39682539762260521377e-02,
        2.18694882948595424599e-02,
        8.86323982359930005737e-03,
        3.59207910759131235356e-03,
        1.45620945432529025516e-03,
        5.88041240820264096874e-04,
        2.46463134818469906812e-04,
        7.81794442939557092300e-05,
        7.14072491382608190305e-05,
        -1.85586374855275456654e-05,
        2.59073051863633712884e-05,
    ];

    const INVPIO2: f64 = 6.36619772367581382433e-01;
    const PIO2_1: f64 = 1.57079632673412561417e+00;
    const PIO2_1T: f64 = 6.07710050650619224932e-11;
    const PIO2_2: f64 = 6.07710050630396597660e-11;
    const PIO2_2T: f64 = 2.02226624879595063154e-21;
    const PIO2_3: f64 = 2.02226624871116645580e-21;
    const PIO2_3T: f64 = 8.47842766036889956997e-32;

    /// Sine of `x + y` for `|x| <= pi/4`, `y` the tail of `x` when `has_tail`.
    fn ksin(x: f64, y: f64, has_tail: bool) -> f64 {
        let z = x * x;
        let w = z * z;
        let r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
        let v = z * x;
        if !has_tail {
            x + v * (S1 + z * r)
        } else {
            x - ((z * (0.5 * y - v * r) - y) - v * S1)
        }
    }

    /// Cosine of `x + y` for `|x| <= pi/4`.
    fn kcos(x: f64, y: f64) -> f64 {
        let z = x * x;
        let w = z * z;
        let r = z * (C1 + z * (C2 + z * C3)) + w * w * (C4 + z * (C5 + z * C6));
        let hz = 0.5 * z;
        let w = 1.0 - hz;
        w + (((1.0 - w) - hz) + (z * r - x * y))
    }

    /// Tangent of `x + y` for `|x| <= pi/4`, or `-1/tan` when `odd`.
    fn ktan(mut x: f64, mut y: f64, odd: bool) -> f64 {
        let hx = hi_word(x) & 0x7fff_ffff;
        if hx < 0x3e30_0000 {
            return if odd { -1.0 / x } else { x };
        }
        let big = hx >= 0x3fe5_9428;
        let mut neg = false;
        if big {
            neg = x.is_sign_negative();
            if neg {
                x = -x;
                y = -y;
            }
            x = (PIO4 - x) + (PIO4_LO - y);
            y = 0.0;
        }
        let z = x * x;
        let w = z * z;
        let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11]))));
        let v = z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))));
        let s = z * x;
        let r = y + z * (s * (r + v) + y) + s * T[0];
        let w = x + r;
        if big {
            let sgn = if odd { -1.0 } else { 1.0 };
            let v = sgn - 2.0 * (x + (r - w * w / (w + sgn)));
            return if neg { -v } else { v };
        }
        if !odd {
            return w;
        }
        let w0 = clear_low(w);
        let v = r - (w0 - x);
        let a = -1.0 / w;
        let a0 = clear_low(a);
        a0 + a * (1.0 + a0 * w0 + a0 * v)
    }

    /// Reduces finite `x` with `|x| > pi/4` to `(n, y0, y1)`, `x = n*pi/2 + y0 + y1`.
    fn reduce(x: f64) -> (i32, f64, f64) {
        let fnn = math::floor(x * INVPIO2 + 0.5);
        let mut r = x - fnn * PIO2_1;
        let mut w = fnn * PIO2_1T;
        let mut y0 = r - w;
        let ex = exp_field(x);
        let mut ey = exp_field(y0);
        if ex - ey > 16 {
            let t = r;
            w = fnn * PIO2_2;
            r = t - w;
            w = fnn * PIO2_2T - ((t - r) - w);
            y0 = r - w;
            ey = exp_field(y0);
            if ex - ey > 49 {
                let t = r;
                w = fnn * PIO2_3;
                r = t - w;
                w = fnn * PIO2_3T - ((t - r) - w);
                y0 = r - w;
            }
        }
        let y1 = (r - y0) - w;
        (fnn as i32, y0, y1)
    }

    pub fn sin(x: f64) -> f64 {
        let ax = hi_word(x) & 0x7fff_ffff;
        if ax <= 0x3fe9_21fb {
            if ax < 0x3e50_0000 {
                return x;
            }
            return ksin(x, 0.0, false);
        }
        if !x.is_finite() {
            return NAN;
        }
        let (n, y0, y1) = reduce(x);
        match n & 3 {
            0 => ksin(y0, y1, true),
            1 => kcos(y0, y1),
            2 => -ksin(y0, y1, true),
            _ => -kcos(y0, y1),
        }
    }

    pub fn cos(x: f64) -> f64 {
        let ax = hi_word(x) & 0x7fff_ffff;
        if ax <= 0x3fe9_21fb {
            return kcos(x, 0.0);
        }
        if !x.is_finite() {
            return NAN;
        }
        let (n, y0, y1) = reduce(x);
        match n & 3 {
            0 => kcos(y0, y1),
            1 => -ksin(y0, y1, true),
            2 => -kcos(y0, y1),
            _ => ksin(y0, y1, true),
        }
    }

    pub fn sin_cos(x: f64) -> (f64, f64) {
        let ax = hi_word(x) & 0x7fff_ffff;
        if ax <= 0x3fe9_21fb {
            let s = if ax < 0x3e50_0000 { x } else { ksin(x, 0.0, false) };
            return (s, kcos(x, 0.0));
        }
        if !x.is_finite() {
            return (NAN, NAN);
        }
        let (n, y0, y1) = reduce(x);
        let s = ksin(y0, y1, true);
        let c = kcos(y0, y1);
        match n & 3 {
            0 => (s, c),
            1 => (c, -s),
            2 => (-s, -c),
            _ => (-c, s),
        }
    }

    pub fn tan(x: f64) -> f64 {
        let ax = hi_word(x) & 0x7fff_ffff;
        if ax <= 0x3fe9_21fb {
            return ktan(x, 0.0, false);
        }
        if !x.is_finite() {
            return NAN;
        }
        let (n, y0, y1) = reduce(x);
        ktan(y0, y1, (n & 1) != 0)
    }

    // ---- atan, atan2, asin, acos ----

    const ATANHI: [f64; 4] = [
        4.63647609000806093515e-01,
        7.85398163397448278999e-01,
        9.82793723247329054082e-01,
        1.57079632679489655800e+00,
    ];
    const ATANLO: [f64; 4] = [
        2.26987774529616870924e-17,
        3.06161699786838301793e-17,
        1.39033110312309984516e-17,
        6.12323399573676603587e-17,
    ];
    const AT: [f64; 11] = [
        3.33333333333329318027e-01,
        -1.99999999998764832476e-01,
        1.42857142725034663711e-01,
        -1.11111104054623557880e-01,
        9.09088713343650656196e-02,
        -7.69187620504482999495e-02,
        6.66107313738753120669e-02,
        -5.83357013379057348645e-02,
        4.97687799461593236017e-02,
        -3.65315727442169155270e-02,
        1.62858201153657823623e-02,
    ];

    pub fn atan(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let neg = x.is_sign_negative();
        let mut ax = x.abs();
        if ax >= 7.378697629483821e19 {
            return if neg { -ATANHI[3] } else { ATANHI[3] };
        }
        let id: i32;
        if ax < 0.4375 {
            if ax < 7.450580596923828e-9 {
                return x;
            }
            id = -1;
        } else if ax < 1.1875 {
            if ax < 0.6875 {
                id = 0;
                ax = (2.0 * ax - 1.0) / (2.0 + ax);
            } else {
                id = 1;
                ax = (ax - 1.0) / (ax + 1.0);
            }
        } else if ax < 2.4375 {
            id = 2;
            ax = (ax - 1.5) / (1.0 + 1.5 * ax);
        } else {
            id = 3;
            ax = -1.0 / ax;
        }
        let z = ax * ax;
        let w = z * z;
        let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
        let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
        let r = if id < 0 {
            ax - ax * (s1 + s2)
        } else {
            let i = id as usize;
            ATANHI[i] - ((ax * (s1 + s2) - ATANLO[i]) - ax)
        };
        if neg { -r } else { r }
    }

    pub fn atan2(y: f64, x: f64) -> f64 {
        if x.is_nan() || y.is_nan() {
            return x + y;
        }
        if x == 1.0 {
            return atan(y);
        }
        let sx = x.is_sign_negative();
        let sy = y.is_sign_negative();
        let mut m = (if sx { 2 } else { 0 }) | (if sy { 1 } else { 0 });
        if y == 0.0 {
            return match m {
                0 | 1 => y,
                2 => PI,
                _ => -PI,
            };
        }
        if x == 0.0 {
            return if sy { -PIO2 } else { PIO2 };
        }
        if x.is_infinite() {
            if y.is_infinite() {
                return match m {
                    0 => PIO4,
                    1 => -PIO4,
                    2 => THREE_PIO4,
                    _ => -THREE_PIO4,
                };
            }
            return match m {
                0 => 0.0,
                1 => -0.0,
                2 => PI,
                _ => -PI,
            };
        }
        if y.is_infinite() {
            return if sy { -PIO2 } else { PIO2 };
        }
        let k = exp_field(y) - exp_field(x);
        let z = if k > 60 {
            m &= 1;
            PIO2 + 0.5 * PI_LO
        } else if sx && k < -60 {
            0.0
        } else {
            atan((y / x).abs())
        };
        match m {
            0 => z,
            1 => -z,
            2 => PI - (z - PI_LO),
            _ => (z - PI_LO) - PI,
        }
    }

    const PS0: f64 = 1.66666666666666657415e-01;
    const PS1: f64 = -3.25565818622400915405e-01;
    const PS2: f64 = 2.01212532134862925881e-01;
    const PS3: f64 = -4.00555345006794114027e-02;
    const PS4: f64 = 7.91534994289814532176e-04;
    const PS5: f64 = 3.47933107596021167570e-05;
    const QS1: f64 = -2.40339491173441421878e+00;
    const QS2: f64 = 2.02094576023350569471e+00;
    const QS3: f64 = -6.88283971605453293030e-01;
    const QS4: f64 = 7.70381505559019352791e-02;

    fn asin_r(z: f64) -> f64 {
        let p = z * (PS0 + z * (PS1 + z * (PS2 + z * (PS3 + z * (PS4 + z * PS5)))));
        let q = 1.0 + z * (QS1 + z * (QS2 + z * (QS3 + z * QS4)));
        p / q
    }

    pub fn asin(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let ax = x.abs();
        if ax >= 1.0 {
            if ax == 1.0 {
                return x * PIO2 + x * 7.52316384526264005100e-37;
            }
            return NAN;
        }
        if ax < 0.5 {
            if ax < 1.4901161193847656e-8 {
                return x;
            }
            let t = x * x;
            return x + x * asin_r(t);
        }
        let z = (1.0 - ax) * 0.5;
        let s = math::sqrt(z);
        let r = asin_r(z);
        let v = if ax > 0.975 {
            PIO2 - (2.0 * (s + s * r) - PIO2_LO)
        } else {
            let f = clear_low(s);
            let c = (z - f * f) / (s + f);
            0.5 * PIO2 - (2.0 * s * r - (PIO2_LO - 2.0 * c) - (0.5 * PIO2 - 2.0 * f))
        };
        if x.is_sign_negative() { -v } else { v }
    }

    pub fn acos(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let ax = x.abs();
        if ax >= 1.0 {
            if x == 1.0 {
                return 0.0;
            }
            if x == -1.0 {
                return 2.0 * PIO2 + 7.52316384526264005100e-37;
            }
            return NAN;
        }
        if ax < 0.5 {
            if ax <= 6.938893903907228e-18 {
                return PIO2 + 7.52316384526264005100e-37;
            }
            return PIO2 - (x - (PIO2_LO - x * asin_r(x * x)));
        }
        if x.is_sign_negative() {
            let z = (1.0 + x) * 0.5;
            let s = math::sqrt(z);
            let w = asin_r(z) * s - PIO2_LO;
            2.0 * (PIO2 - (s + w))
        } else {
            let z = (1.0 - x) * 0.5;
            let s = math::sqrt(z);
            let df = clear_low(s);
            let c = (z - df * df) / (s + df);
            let w = asin_r(z) * s + c;
            2.0 * (df + w)
        }
    }

    // ---- exp family ----

    const Q1: f64 = -3.33333333333331316428e-02;
    const Q2: f64 = 1.58730158725481460165e-03;
    const Q3: f64 = -7.93650757867487942473e-05;
    const Q4: f64 = 4.00821782732936239552e-06;
    const Q5: f64 = -2.01099218183624371326e-07;

    /// `e^x - 1`, accurate near zero.
    pub fn exp_m1(mut x: f64) -> f64 {
        let hx = hi_word(x) & 0x7fff_ffff;
        let neg = x.is_sign_negative();
        if hx >= 0x4043_687a {
            if x.is_nan() {
                return x;
            }
            if neg {
                return -1.0;
            }
            return math::exp(x) - 1.0;
        }
        let mut c = 0.0;
        let k: i32;
        if hx > 0x3fd6_2e42 {
            let (kk, hi, lo) = if hx < 0x3ff0_a2b2 {
                if !neg { (1, x - LN2_HI, LN2_LO) } else { (-1, x + LN2_HI, -LN2_LO) }
            } else {
                let kk = (INVLN2 * x + if neg { -0.5 } else { 0.5 }) as i32;
                let t = kk as f64;
                (kk, x - t * LN2_HI, t * LN2_LO)
            };
            k = kk;
            x = hi - lo;
            c = (hi - x) - lo;
        } else if hx < 0x3c90_0000 {
            return x;
        } else {
            k = 0;
        }
        let hfx = 0.5 * x;
        let hxs = x * hfx;
        let r1 = 1.0 + hxs * (Q1 + hxs * (Q2 + hxs * (Q3 + hxs * (Q4 + hxs * Q5))));
        let t = 3.0 - r1 * hfx;
        let mut e = hxs * ((r1 - t) / (6.0 - x * t));
        if k == 0 {
            return x - (x * e - hxs);
        }
        e = x * (e - c) - c;
        e -= hxs;
        if k == -1 {
            return 0.5 * (x - e) - 0.5;
        }
        if k == 1 {
            if x < -0.25 {
                return -2.0 * (e - (x + 0.5));
            }
            return 1.0 + 2.0 * (x - e);
        }
        let twopk = f64::from_bits(((0x3ff + k) as u64) << 52);
        if k < 0 || k > 56 {
            let y = (x - e + 1.0) * twopk;
            return y - 1.0;
        }
        let uf = f64::from_bits(((0x3ff - k) as u64) << 52);
        if k < 20 {
            (x - e + (1.0 - uf)) * twopk
        } else {
            (x - (e + uf) + 1.0) * twopk
        }
    }

    pub fn exp2(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        if x >= 1024.0 {
            return INF;
        }
        if x <= -1075.0 {
            return 0.0;
        }
        let k = math::floor(x + 0.5);
        let f = x - k;
        scalbn(math::exp(f * LN2), k as i32)
    }

    pub fn ln_1p(x: f64) -> f64 {
        if x.is_nan() || x == INF {
            return x;
        }
        let u = 1.0 + x;
        if u == 1.0 {
            return x;
        }
        math::ln(u) * x / (u - 1.0)
    }

    pub fn log10(x: f64) -> f64 {
        let l = math::ln(x);
        if !(x > 0.0) || x == INF {
            return l;
        }
        let y = l * INV_LN10;
        let r = math::floor(y + 0.5);
        if (y - r).abs() < 1e-9 && r >= 0.0 && r <= 22.0 {
            let mut p = 1.0;
            let mut i = 0;
            while (i as f64) < r {
                p *= 10.0;
                i += 1;
            }
            if p == x {
                return r;
            }
        }
        y
    }

    pub fn sinh(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let h = if x.is_sign_negative() { -0.5 } else { 0.5 };
        let ax = x.abs();
        if ax < 22.0 {
            if ax < 3.725290298461914e-9 {
                return x;
            }
            let t = exp_m1(ax);
            if ax < 1.0 {
                return h * (2.0 * t - t * t / (t + 1.0));
            }
            return h * (t + t / (t + 1.0));
        }
        if ax < 709.0 {
            return h * math::exp(ax);
        }
        let t = math::exp(0.5 * ax);
        h * t * t
    }

    pub fn cosh(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let ax = x.abs();
        if ax < 0.34657359027997264 {
            let t = exp_m1(ax);
            let w = 1.0 + t;
            if w < 2.7755575615628914e-17 {
                return w;
            }
            return 1.0 + t * t / (w + w);
        }
        if ax < 22.0 {
            let t = math::exp(ax);
            return 0.5 * t + 0.5 / t;
        }
        if ax < 709.0 {
            return 0.5 * math::exp(ax);
        }
        let t = math::exp(0.5 * ax);
        0.5 * t * t
    }

    pub fn tanh(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        let ax = x.abs();
        let t = if ax >= 0.5493061443340549 {
            if ax > 22.0 {
                1.0
            } else {
                let t = exp_m1(2.0 * ax);
                1.0 - 2.0 / (t + 2.0)
            }
        } else if ax >= 2.7755575615628914e-17 {
            let t = exp_m1(-2.0 * ax);
            -t / (t + 2.0)
        } else {
            ax
        };
        if x.is_sign_negative() { -t } else { t }
    }

    // ---- cbrt, hypot, rounding, fma ----

    pub fn cbrt(x: f64) -> f64 {
        const B1: u64 = 715094163;
        const P0: f64 = 1.87595182427177009643;
        const P1: f64 = -1.88497979543377169875;
        const P2: f64 = 1.621429720105354466140;
        const P3: f64 = -0.758397934778766047437;
        const P4: f64 = 0.145996192886612446982;
        let bits = x.to_bits();
        let hx = ((bits >> 32) as u32 & 0x7fff_ffff) as u64;
        if hx >= 0x7ff0_0000 {
            return x + x;
        }
        if hx < 0x0010_0000 {
            if (bits << 1) == 0 {
                return x;
            }
            // Subnormal: scale by 2^54, whose cube root is exactly 2^18.
            return cbrt(x * f64::from_bits(0x4350_0000_0000_0000)) * f64::from_bits(0x3ed0_0000_0000_0000);
        }
        let t0 = f64::from_bits((bits & (1u64 << 63)) | ((hx / 3 + B1) << 32));
        let r = (t0 * t0) * (t0 / x);
        let mut t = t0 * ((P0 + r * (P1 + r * P2)) + ((r * r) * r) * (P3 + r * P4));
        t = f64::from_bits((t.to_bits().wrapping_add(0x8000_0000)) & 0xffff_ffff_c000_0000);
        let s = t * t;
        let r = x / s;
        let w = t + t;
        let r = (r - t) / (w + r);
        t + t * r
    }

    fn split(a: f64) -> (f64, f64) {
        let c = 134217729.0 * a;
        let hi = c - (c - a);
        (hi, a - hi)
    }

    fn two_prod(a: f64, b: f64) -> (f64, f64) {
        let p = a * b;
        let (ah, al) = split(a);
        let (bh, bl) = split(b);
        let e = ((ah * bh - p) + ah * bl + al * bh) + al * bl;
        (p, e)
    }

    fn two_sum(a: f64, b: f64) -> (f64, f64) {
        let s = a + b;
        let bb = s - a;
        (s, (a - (s - bb)) + (b - bb))
    }

    pub fn hypot(x: f64, y: f64) -> f64 {
        if x.is_infinite() || y.is_infinite() {
            return INF;
        }
        if x.is_nan() || y.is_nan() {
            return NAN;
        }
        let mut a = x.abs();
        let mut b = y.abs();
        if a < b {
            let t = a;
            a = b;
            b = t;
        }
        if b == 0.0 {
            return a;
        }
        let big = f64::from_bits(0x5b30_0000_0000_0000); // 2^700
        let small = f64::from_bits(0x2530_0000_0000_0000); // 2^-700
        if a > 1.0e150 {
            return hypot_scaled(a * small, b * small) * big;
        }
        if a < 1.0e-150 {
            return hypot_scaled(a * big, b * big) * small;
        }
        hypot_scaled(a, b)
    }

    fn hypot_scaled(a: f64, b: f64) -> f64 {
        let h = math::sqrt(a * a + b * b);
        let (p1, e1) = two_prod(a, a);
        let (p2, e2) = two_prod(b, b);
        let (p3, e3) = two_prod(h, h);
        let d = ((p1 - p3) + p2) + ((e1 + e2) - e3);
        h + d / (2.0 * h)
    }

    /// Round half away from zero.
    pub fn round(x: f64) -> f64 {
        let t = math::trunc(x);
        if (x - t).abs() >= 0.5 {
            t + if x.is_sign_negative() { -1.0 } else { 1.0 }
        } else {
            t
        }
    }

    pub fn mul_add(a: f64, b: f64, c: f64) -> f64 {
        let p = a * b;
        let lim = 1.0e290;
        if !(a.is_finite() && b.is_finite() && c.is_finite())
            || a.abs() > lim
            || b.abs() > lim
            || !(p.abs() > 1.0e-290 && p.abs() < lim)
        {
            return p + c;
        }
        let (p, e) = two_prod(a, b);
        let (s, t) = two_sum(p, c);
        s + (t + e)
    }
}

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

    /// The nearest integer, halfway cases away from zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn round(self) -> f32 {
        kern::round(self as f64) as f32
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
        kern::sin(self as f64) as f32
    }

    /// The cosine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cos(self) -> f32 {
        kern::cos(self as f64) as f32
    }

    /// The tangent, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tan(self) -> f32 {
        kern::tan(self as f64) as f32
    }

    /// The sine and cosine together.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin_cos(self) -> (f32, f32) {
        let (s, c) = kern::sin_cos(self as f64);
        (s as f32, c as f32)
    }

    /// The arcsine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn asin(self) -> f32 {
        kern::asin(self as f64) as f32
    }

    /// The arccosine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn acos(self) -> f32 {
        kern::acos(self as f64) as f32
    }

    /// The arctangent, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan(self) -> f32 {
        kern::atan(self as f64) as f32
    }

    /// The four-quadrant arctangent of `self` (y) and `other` (x), in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan2(self, other: f32) -> f32 {
        kern::atan2(self as f64, other as f64) as f32
    }

    /// The hyperbolic sine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sinh(self) -> f32 {
        kern::sinh(self as f64) as f32
    }

    /// The hyperbolic cosine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cosh(self) -> f32 {
        kern::cosh(self as f64) as f32
    }

    /// `2^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp2(self) -> f32 {
        kern::exp2(self as f64) as f32
    }

    /// `e^self - 1`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp_m1(self) -> f32 {
        kern::exp_m1(self as f64) as f32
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
        kern::log10(self as f64) as f32
    }

    /// `ln(1 + self)`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln_1p(self) -> f32 {
        kern::ln_1p(self as f64) as f32
    }

    /// The cube root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cbrt(self) -> f32 {
        kern::cbrt(self as f64) as f32
    }

    /// The length of the hypotenuse of a right triangle with legs `self` and `other`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn hypot(self, other: f32) -> f32 {
        kern::hypot(self as f64, other as f64) as f32
    }

    /// `self * a + b`, rounded once.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn mul_add(self, a: f32, b: f32) -> f32 {
        // The f32 product is exact in f64, so one f64 addition and one narrowing round.
        ((self as f64) * (a as f64) + (b as f64)) as f32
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
        kern::round(self)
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
        kern::sin(self)
    }

    /// The cosine, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cos(self) -> f64 {
        kern::cos(self)
    }

    /// The tangent, `self` in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tan(self) -> f64 {
        kern::tan(self)
    }

    /// The sine and cosine together.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sin_cos(self) -> (f64, f64) {
        kern::sin_cos(self)
    }

    /// The arcsine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn asin(self) -> f64 {
        kern::asin(self)
    }

    /// The arccosine, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn acos(self) -> f64 {
        kern::acos(self)
    }

    /// The arctangent, in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan(self) -> f64 {
        kern::atan(self)
    }

    /// The four-quadrant arctangent of `self` (y) and `other` (x), in radians.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn atan2(self, other: f64) -> f64 {
        kern::atan2(self, other)
    }

    /// The hyperbolic sine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn sinh(self) -> f64 {
        kern::sinh(self)
    }

    /// The hyperbolic cosine.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cosh(self) -> f64 {
        kern::cosh(self)
    }

    /// The hyperbolic tangent.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn tanh(self) -> f64 {
        kern::tanh(self)
    }

    /// `2^self`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp2(self) -> f64 {
        kern::exp2(self)
    }

    /// `e^self - 1`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn exp_m1(self) -> f64 {
        kern::exp_m1(self)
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
        kern::log10(self)
    }

    /// `ln(1 + self)`, accurate near zero.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn ln_1p(self) -> f64 {
        kern::ln_1p(self)
    }

    /// The cube root.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn cbrt(self) -> f64 {
        kern::cbrt(self)
    }

    /// The length of the hypotenuse of a right triangle with legs `self` and `other`.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn hypot(self, other: f64) -> f64 {
        kern::hypot(self, other)
    }

    /// `self * a + b`, with the product kept exact before the addition.
    #[rustc_allow_incoherent_impl]
    #[inline]
    pub fn mul_add(self, a: f64, b: f64) -> f64 {
        kern::mul_add(self, a, b)
    }
}
