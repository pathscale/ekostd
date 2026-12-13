//! ULP accuracy and IEEE-754 special-value checker for all exported `_ZGV`
//! vector math symbols and `libm_rs::vector` slice fallbacks.
//!
//! Run as an ordinary program: `cargo run --release --example ulp`.

use std::process::ExitCode;

// ---------------------------------------------------------------------------
// Documented ULP bounds per function, from the ARM `optimized-routines`
// source each port cites in `src/vector/aarch64_neon.rs` and
// `src/vector/x86_64.rs`.
// ---------------------------------------------------------------------------

struct BoundSpec {
    base: &'static str,
    max_ulp: f64,
    #[allow(dead_code)]
    source: &'static str,
}

const BOUNDS: &[BoundSpec] = &[
    BoundSpec { base: "expf",  max_ulp: 1.5, source: "math/aarch64/advsimd/expf.c" },
    BoundSpec { base: "exp2f", max_ulp: 2.0, source: "math/aarch64/advsimd/exp2f.c" },
    BoundSpec { base: "logf",  max_ulp: 3.5, source: "math/aarch64/advsimd/logf.c" },
    BoundSpec { base: "log2f", max_ulp: 2.5, source: "math/aarch64/advsimd/log2f.c" },
    BoundSpec { base: "sinf",  max_ulp: 2.0, source: "math/aarch64/advsimd/sinf.c" },
    BoundSpec { base: "cosf",  max_ulp: 2.0, source: "math/aarch64/advsimd/cosf.c" },
    BoundSpec { base: "tanhf", max_ulp: 3.0, source: "math/aarch64/advsimd/tanhf.c" },
    BoundSpec { base: "exp",   max_ulp: 1.5, source: "math/aarch64/advsimd/exp.c" },
    BoundSpec { base: "exp2",  max_ulp: 1.5, source: "math/aarch64/advsimd/exp2.c" },
    BoundSpec { base: "log",   max_ulp: 2.5, source: "math/aarch64/advsimd/log.c" },
    BoundSpec { base: "log2",  max_ulp: 2.5, source: "math/aarch64/advsimd/log2.c" },
    BoundSpec { base: "sin",   max_ulp: 3.5, source: "math/aarch64/advsimd/sin.c" },
    BoundSpec { base: "cos",   max_ulp: 3.5, source: "math/aarch64/advsimd/cos.c" },
    BoundSpec { base: "tanh",  max_ulp: 3.0, source: "math/aarch64/advsimd/tanh.c" },
];

fn bound_for(base: &str) -> f64 {
    for entry in BOUNDS {
        if entry.base == base {
            return entry.max_ulp;
        }
    }
    panic!("missing ULP bound for {base}");
}

const FULL_SAMPLES: usize = 1 << 20;
const DOMAIN_SAMPLES: usize = 1 << 16;

// ---------------------------------------------------------------------------
// Deterministic PRNG (SplitMix64)
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
}

// ---------------------------------------------------------------------------
// ULP distance and IEEE-754 special-value class checks
// ---------------------------------------------------------------------------

fn f32_ulp_at(r: f64) -> f64 {
    let a = r.abs();
    if a < f32::MIN_POSITIVE as f64 {
        f32::from_bits(1) as f64
    } else {
        let exp_bits = (a.to_bits() >> 52) & 0x7ff;
        f64::from_bits((exp_bits - 23) << 52)
    }
}

fn ulp_diff_f64(a: f64, b: f64) -> u64 {
    fn to_ordered(x: f64) -> i128 {
        let bits = x.to_bits();
        if (bits & 0x8000_0000_0000_0000) != 0 {
            -((bits & 0x7fff_ffff_ffff_ffff) as i128)
        } else {
            bits as i128
        }
    }
    let d = (to_ordered(a) - to_ordered(b)).unsigned_abs();
    if d > u64::MAX as u128 {
        u64::MAX
    } else {
        d as u64
    }
}

enum Compare {
    Ulp(f64),
    SpecialOk,
    SpecialMismatch,
}

fn compare_f32(actual: f32, expected: f64) -> Compare {
    if expected.is_nan() {
        return if actual.is_nan() {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    if actual.is_nan() {
        return Compare::SpecialMismatch;
    }
    let expected_f32 = expected as f32;
    if expected_f32.is_infinite() || actual.is_infinite() {
        return if actual == expected_f32 {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    if expected == 0.0 && actual == 0.0 {
        return if actual.is_sign_negative() == expected.is_sign_negative() {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    Compare::Ulp(((actual as f64) - expected).abs() / f32_ulp_at(expected))
}

fn compare_f64(actual: f64, expected: f64) -> Compare {
    if expected.is_nan() {
        return if actual.is_nan() {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    if actual.is_nan() {
        return Compare::SpecialMismatch;
    }
    if expected.is_infinite() || actual.is_infinite() {
        return if actual == expected {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    if expected == 0.0 && actual == 0.0 {
        return if actual.is_sign_negative() == expected.is_sign_negative() {
            Compare::SpecialOk
        } else {
            Compare::SpecialMismatch
        };
    }
    Compare::Ulp(ulp_diff_f64(actual, expected) as f64)
}

// ---------------------------------------------------------------------------
// Input generators: full range (2^20), dense primary domain, special values
// ---------------------------------------------------------------------------

fn special_f32() -> Vec<f32> {
    vec![
        f32::NAN,
        f32::from_bits(0x7fc0_0001),
        f32::from_bits(0xffc0_0000),
        0.0_f32,
        -0.0_f32,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::from_bits(1),
        f32::from_bits(0x8000_0001),
        f32::MIN_POSITIVE,
        -f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
        1.0_f32,
        -1.0_f32,
    ]
}

fn special_f64() -> Vec<f64> {
    vec![
        f64::NAN,
        f64::from_bits(0x7ff8_0000_0000_0001),
        f64::from_bits(0xfff8_0000_0000_0000),
        0.0_f64,
        -0.0_f64,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(1),
        f64::from_bits(0x8000_0000_0000_0001),
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::MAX,
        f64::MIN,
        1.0_f64,
        -1.0_f64,
    ]
}

fn inputs_f32(base: &str) -> Vec<f32> {
    let mut out = Vec::with_capacity(FULL_SAMPLES + DOMAIN_SAMPLES + 64);
    let mut rng = Rng::new(0x1234_5678_9abc_def0);
    for _ in 0..FULL_SAMPLES {
        out.push(f32::from_bits(rng.next_u32()));
    }

    // Dense sweep of the primary domain.
    let (lo, hi, log_space) = match base {
        "expf" => (-88.0_f32, 88.0_f32, false),
        "exp2f" => (-126.0_f32, 126.0_f32, false),
        "logf" | "log2f" => (f32::MIN_POSITIVE, f32::MAX, true),
        "sinf" | "cosf" => (-100.0_f32, 100.0_f32, false),
        "tanhf" => (-10.0_f32, 10.0_f32, false),
        _ => (-100.0_f32, 100.0_f32, false),
    };

    if log_space {
        let lo_bits = lo.to_bits() as u64;
        let hi_bits = hi.to_bits() as u64;
        let half = DOMAIN_SAMPLES / 2;
        for i in 0..half {
            let bits = lo_bits + ((hi_bits - lo_bits) * (i as u64)) / (half as u64);
            out.push(f32::from_bits(bits as u32));
        }
        for i in 0..(DOMAIN_SAMPLES - half) {
            let t = (i as f32) / ((DOMAIN_SAMPLES - half) as f32);
            out.push(0.5_f32 + 1.5_f32 * t);
        }
    } else {
        for i in 0..DOMAIN_SAMPLES {
            let t = (i as f64) / ((DOMAIN_SAMPLES - 1) as f64);
            out.push((lo as f64 + (hi as f64 - lo as f64) * t) as f32);
        }
    }

    // Special values: both uniform and mixed with normal lanes.
    let specials = special_f32();
    for &s in &specials {
        out.push(s);
        out.push(0.5_f32);
    }
    for &s in &specials {
        for _ in 0..16 {
            out.push(s);
        }
    }

    out
}

fn inputs_f64(base: &str) -> Vec<f64> {
    let mut out = Vec::with_capacity(FULL_SAMPLES + DOMAIN_SAMPLES + 64);
    let mut rng = Rng::new(0x0fed_cba9_8765_4321);
    for _ in 0..FULL_SAMPLES {
        out.push(f64::from_bits(rng.next_u64()));
    }

    // Dense sweep of the primary domain.
    let (lo, hi, log_space) = match base {
        "exp" => (-708.0_f64, 708.0_f64, false),
        "exp2" => (-1022.0_f64, 1022.0_f64, false),
        "log" | "log2" => (f64::MIN_POSITIVE, f64::MAX, true),
        "sin" | "cos" => (-100.0_f64, 100.0_f64, false),
        "tanh" => (-20.0_f64, 20.0_f64, false),
        _ => (-100.0_f64, 100.0_f64, false),
    };

    if log_space {
        let lo_bits = lo.to_bits() as u128;
        let hi_bits = hi.to_bits() as u128;
        let half = DOMAIN_SAMPLES / 2;
        for i in 0..half {
            let bits = lo_bits + ((hi_bits - lo_bits) * (i as u128)) / (half as u128);
            out.push(f64::from_bits(bits as u64));
        }
        for i in 0..(DOMAIN_SAMPLES - half) {
            let t = (i as f64) / ((DOMAIN_SAMPLES - half) as f64);
            out.push(0.5_f64 + 1.5_f64 * t);
        }
    } else {
        for i in 0..DOMAIN_SAMPLES {
            let t = (i as f64) / ((DOMAIN_SAMPLES - 1) as f64);
            out.push(lo + (hi - lo) * t);
        }
    }

    // Special values: both uniform and mixed with normal lanes.
    let specials = special_f64();
    for &s in &specials {
        out.push(s);
        out.push(0.5_f64);
    }
    for &s in &specials {
        for _ in 0..8 {
            out.push(s);
        }
    }

    out
}

// ---------------------------------------------------------------------------
// Per-function report and evaluation drivers
// ---------------------------------------------------------------------------

struct Report {
    name: &'static str,
    samples: usize,
    max_ulp: f64,
    bound: f64,
    worst_input: String,
    special_mismatches: usize,
}

impl Report {
    fn passed(&self) -> bool {
        self.max_ulp <= self.bound && self.special_mismatches == 0
    }

    fn print(&self) {
        let status = if self.passed() { "PASS" } else { "FAIL" };
        println!(
            "{:<18} samples={:<8} max_ulp={:<8.2} bound={:<4.1} worst_input={:<24} special_mismatches={:<6} [{}]",
            self.name,
            self.samples,
            self.max_ulp,
            self.bound,
            self.worst_input,
            self.special_mismatches,
            status,
        );
    }
}

#[allow(dead_code)]
fn eval_f32_lanes<const N: usize>(
    name: &'static str,
    base: &str,
    vec_fn: fn([f32; N]) -> [f32; N],
    ref_fn: fn(f64) -> f64,
) -> Report {
    let inputs = inputs_f32(base);
    let mut max_ulp: f64 = 0.0;
    let mut worst_in: f32 = 0.0;
    let mut special_mismatches: usize = 0;
    let mut total: usize = 0;

    let mut chunk = [0.0_f32; N];
    let mut i = 0;
    while i < inputs.len() {
        let mut lanes = 0;
        while lanes < N && i + lanes < inputs.len() {
            chunk[lanes] = inputs[i + lanes];
            lanes += 1;
        }
        let mut pad = lanes;
        while pad < N {
            chunk[pad] = 1.0_f32;
            pad += 1;
        }

        let got = vec_fn(chunk);
        for k in 0..lanes {
            let x = chunk[k];
            let exp = ref_fn(x as f64);
            match compare_f32(got[k], exp) {
                Compare::Ulp(u) => {
                    if u > max_ulp {
                        max_ulp = u;
                        worst_in = x;
                    }
                }
                Compare::SpecialOk => {}
                Compare::SpecialMismatch => {
                    special_mismatches += 1;
                }
            }
            total += 1;
        }
        i += N;
    }

    Report {
        name,
        samples: total,
        max_ulp,
        bound: bound_for(base),
        worst_input: format!("{worst_in:e} (0x{:08x})", worst_in.to_bits()),
        special_mismatches,
    }
}

#[allow(dead_code)]
fn eval_f64_lanes<const N: usize>(
    name: &'static str,
    base: &str,
    vec_fn: fn([f64; N]) -> [f64; N],
    scalar_fn: fn(f64) -> f64,
) -> Report {
    let inputs = inputs_f64(base);
    let mut max_ulp: f64 = 0.0;
    let mut worst_in: f64 = 0.0;
    let mut special_mismatches: usize = 0;
    let mut total: usize = 0;

    let mut chunk = [0.0_f64; N];
    let mut i = 0;
    while i < inputs.len() {
        let mut lanes = 0;
        while lanes < N && i + lanes < inputs.len() {
            chunk[lanes] = inputs[i + lanes];
            lanes += 1;
        }
        let mut pad = lanes;
        while pad < N {
            chunk[pad] = 1.0_f64;
            pad += 1;
        }

        let got = vec_fn(chunk);
        for k in 0..lanes {
            let x = chunk[k];
            let exp = scalar_fn(x);
            match compare_f64(got[k], exp) {
                Compare::Ulp(u) => {
                    if u > max_ulp {
                        max_ulp = u;
                        worst_in = x;
                    }
                }
                Compare::SpecialOk => {}
                Compare::SpecialMismatch => {
                    special_mismatches += 1;
                }
            }
            total += 1;
        }
        i += N;
    }

    Report {
        name,
        samples: total,
        max_ulp,
        bound: bound_for(base),
        worst_input: format!("{worst_in:e} (0x{:016x})", worst_in.to_bits()),
        special_mismatches,
    }
}

fn eval_slice_f32(
    name: &'static str,
    base: &str,
    slice_fn: fn(&[f32], &mut [f32]),
    ref_fn: fn(f64) -> f64,
) -> Report {
    let inputs = inputs_f32(base);
    let mut outputs = vec![0.0_f32; inputs.len()];
    slice_fn(&inputs, &mut outputs);

    let mut max_ulp: f64 = 0.0;
    let mut worst_in: f32 = 0.0;
    let mut special_mismatches: usize = 0;

    for (&x, &y) in inputs.iter().zip(outputs.iter()) {
        let exp = ref_fn(x as f64);
        match compare_f32(y, exp) {
            Compare::Ulp(u) => {
                if u > max_ulp {
                    max_ulp = u;
                    worst_in = x;
                }
            }
            Compare::SpecialOk => {}
            Compare::SpecialMismatch => {
                special_mismatches += 1;
            }
        }
    }

    Report {
        name,
        samples: inputs.len(),
        max_ulp,
        bound: bound_for(base),
        worst_input: format!("{worst_in:e} (0x{:08x})", worst_in.to_bits()),
        special_mismatches,
    }
}

fn eval_slice_f64(
    name: &'static str,
    base: &str,
    slice_fn: fn(&[f64], &mut [f64]),
    scalar_fn: fn(f64) -> f64,
) -> Report {
    let inputs = inputs_f64(base);
    let mut outputs = vec![0.0_f64; inputs.len()];
    slice_fn(&inputs, &mut outputs);

    let mut max_ulp: f64 = 0.0;
    let mut worst_in: f64 = 0.0;
    let mut special_mismatches: usize = 0;

    for (&x, &y) in inputs.iter().zip(outputs.iter()) {
        let exp = scalar_fn(x);
        match compare_f64(y, exp) {
            Compare::Ulp(u) => {
                if u > max_ulp {
                    max_ulp = u;
                    worst_in = x;
                }
            }
            Compare::SpecialOk => {}
            Compare::SpecialMismatch => {
                special_mismatches += 1;
            }
        }
    }

    Report {
        name,
        samples: inputs.len(),
        max_ulp,
        bound: bound_for(base),
        worst_input: format!("{worst_in:e} (0x{:016x})", worst_in.to_bits()),
        special_mismatches,
    }
}

// ---------------------------------------------------------------------------
// Target-specific `_ZGV` symbol bindings and runners
// ---------------------------------------------------------------------------

#[cfg(target_arch = "aarch64")]
mod target_checks {
    use super::{eval_f32_lanes, eval_f64_lanes, Report};
    use core::mem::transmute;
    use libm_rs::vector::aarch64_neon::{
        _ZGVnN2v_cos, _ZGVnN2v_exp, _ZGVnN2v_exp2, _ZGVnN2v_log, _ZGVnN2v_log2, _ZGVnN2v_sin,
        _ZGVnN2v_tanh, _ZGVnN4v_cosf, _ZGVnN4v_exp2f, _ZGVnN4v_expf, _ZGVnN4v_log2f,
        _ZGVnN4v_logf, _ZGVnN4v_sinf, _ZGVnN4v_tanhf,
    };

    pub fn run() -> Vec<Report> {
        vec![
            eval_f32_lanes::<4>("_ZGVnN4v_expf", "expf", |v| unsafe { transmute(_ZGVnN4v_expf(transmute(v))) }, libm_rs::math::exp),
            eval_f32_lanes::<4>("_ZGVnN4v_exp2f", "exp2f", |v| unsafe { transmute(_ZGVnN4v_exp2f(transmute(v))) }, libm_rs::math::exp2),
            eval_f32_lanes::<4>("_ZGVnN4v_logf", "logf", |v| unsafe { transmute(_ZGVnN4v_logf(transmute(v))) }, libm_rs::math::log),
            eval_f32_lanes::<4>("_ZGVnN4v_log2f", "log2f", |v| unsafe { transmute(_ZGVnN4v_log2f(transmute(v))) }, libm_rs::math::log2),
            eval_f32_lanes::<4>("_ZGVnN4v_sinf", "sinf", |v| unsafe { transmute(_ZGVnN4v_sinf(transmute(v))) }, libm_rs::math::sin),
            eval_f32_lanes::<4>("_ZGVnN4v_cosf", "cosf", |v| unsafe { transmute(_ZGVnN4v_cosf(transmute(v))) }, libm_rs::math::cos),
            eval_f32_lanes::<4>("_ZGVnN4v_tanhf", "tanhf", |v| unsafe { transmute(_ZGVnN4v_tanhf(transmute(v))) }, libm_rs::math::tanh),
            eval_f64_lanes::<2>("_ZGVnN2v_exp", "exp", |v| unsafe { transmute(_ZGVnN2v_exp(transmute(v))) }, libm_rs::math::exp),
            eval_f64_lanes::<2>("_ZGVnN2v_exp2", "exp2", |v| unsafe { transmute(_ZGVnN2v_exp2(transmute(v))) }, libm_rs::math::exp2),
            eval_f64_lanes::<2>("_ZGVnN2v_log", "log", |v| unsafe { transmute(_ZGVnN2v_log(transmute(v))) }, libm_rs::math::log),
            eval_f64_lanes::<2>("_ZGVnN2v_log2", "log2", |v| unsafe { transmute(_ZGVnN2v_log2(transmute(v))) }, libm_rs::math::log2),
            eval_f64_lanes::<2>("_ZGVnN2v_sin", "sin", |v| unsafe { transmute(_ZGVnN2v_sin(transmute(v))) }, libm_rs::math::sin),
            eval_f64_lanes::<2>("_ZGVnN2v_cos", "cos", |v| unsafe { transmute(_ZGVnN2v_cos(transmute(v))) }, libm_rs::math::cos),
            eval_f64_lanes::<2>("_ZGVnN2v_tanh", "tanh", |v| unsafe { transmute(_ZGVnN2v_tanh(transmute(v))) }, libm_rs::math::tanh),
        ]
    }
}

#[cfg(target_arch = "x86_64")]
mod target_checks {
    use super::{eval_f32_lanes, eval_f64_lanes, Report};
    use core::mem::transmute;
    use libm_rs::vector::x86_64::{_ZGVbN2v_exp, _ZGVbN2v_log, _ZGVbN4v_expf, _ZGVbN4v_logf};
    #[cfg(target_feature = "avx2")]
    use libm_rs::vector::x86_64::{_ZGVdN4v_exp, _ZGVdN4v_log, _ZGVdN8v_expf, _ZGVdN8v_logf};
    #[cfg(target_feature = "avx512f")]
    use libm_rs::vector::x86_64::{_ZGVeN16v_expf, _ZGVeN16v_logf, _ZGVeN8v_exp, _ZGVeN8v_log};

    pub fn run() -> Vec<Report> {
        let mut reports = vec![
            eval_f32_lanes::<4>("_ZGVbN4v_expf", "expf", |v| unsafe { transmute(_ZGVbN4v_expf(transmute(v))) }, libm_rs::math::exp),
            eval_f32_lanes::<4>("_ZGVbN4v_logf", "logf", |v| unsafe { transmute(_ZGVbN4v_logf(transmute(v))) }, libm_rs::math::log),
            eval_f64_lanes::<2>("_ZGVbN2v_exp", "exp", |v| unsafe { transmute(_ZGVbN2v_exp(transmute(v))) }, libm_rs::math::exp),
            eval_f64_lanes::<2>("_ZGVbN2v_log", "log", |v| unsafe { transmute(_ZGVbN2v_log(transmute(v))) }, libm_rs::math::log),
        ];

        #[cfg(target_feature = "avx2")]
        {
            reports.push(eval_f32_lanes::<8>("_ZGVdN8v_expf", "expf", |v| unsafe { transmute(_ZGVdN8v_expf(transmute(v))) }, libm_rs::math::exp));
            reports.push(eval_f32_lanes::<8>("_ZGVdN8v_logf", "logf", |v| unsafe { transmute(_ZGVdN8v_logf(transmute(v))) }, libm_rs::math::log));
            reports.push(eval_f64_lanes::<4>("_ZGVdN4v_exp", "exp", |v| unsafe { transmute(_ZGVdN4v_exp(transmute(v))) }, libm_rs::math::exp));
            reports.push(eval_f64_lanes::<4>("_ZGVdN4v_log", "log", |v| unsafe { transmute(_ZGVdN4v_log(transmute(v))) }, libm_rs::math::log));
        }

        #[cfg(target_feature = "avx512f")]
        {
            reports.push(eval_f32_lanes::<16>("_ZGVeN16v_expf", "expf", |v| unsafe { transmute(_ZGVeN16v_expf(transmute(v))) }, libm_rs::math::exp));
            reports.push(eval_f32_lanes::<16>("_ZGVeN16v_logf", "logf", |v| unsafe { transmute(_ZGVeN16v_logf(transmute(v))) }, libm_rs::math::log));
            reports.push(eval_f64_lanes::<8>("_ZGVeN8v_exp", "exp", |v| unsafe { transmute(_ZGVeN8v_exp(transmute(v))) }, libm_rs::math::exp));
            reports.push(eval_f64_lanes::<8>("_ZGVeN8v_log", "log", |v| unsafe { transmute(_ZGVeN8v_log(transmute(v))) }, libm_rs::math::log));
        }

        reports
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
mod target_checks {
    use super::Report;

    pub fn run() -> Vec<Report> {
        Vec::new()
    }
}

fn main() -> ExitCode {
    let mut reports = target_checks::run();

    // Slice entry points in `src/vector.rs` (also covers scalar fallbacks on other targets).
    reports.push(eval_slice_f64("vector::vexp", "exp", libm_rs::vector::vexp, libm_rs::math::exp));
    reports.push(eval_slice_f64("vector::vlog", "log", libm_rs::vector::vlog, libm_rs::math::log));
    reports.push(eval_slice_f32("vector::vexpf", "expf", libm_rs::vector::vexpf, libm_rs::math::exp));
    reports.push(eval_slice_f32("vector::vlogf", "logf", libm_rs::vector::vlogf, libm_rs::math::log));

    let mut failed = false;
    for report in &reports {
        report.print();
        if !report.passed() {
            failed = true;
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
