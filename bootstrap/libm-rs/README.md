# libm-rs

`libm-rs` is a `#![no_std]` pure-Rust math library whose public API mirrors the `libm` crate while routing calls through standard C scalar math symbols and Vector Function ABI (`_ZGV`) symbols.

In-crate fallback definitions backed by `libm` are provided so builds work standalone without external math libraries. A compiler that recognizes these symbols may lower them directly as intrinsics, and a platform or vector math library linked ahead of these symbols can replace the fallback definitions.

## Symbol Conventions

### Scalar C Symbols

All 124 scalar functions (`62 f32` and `62 f64`) are declared as `extern "C"` symbols using their standard C names (such as `expf`, `logf`, `sinf`, `exp`, `log`, `sin`, `sincos`, `remquo`, `lgamma_r`) and exposed via `#[inline(always)]` Rust wrappers matching the `libm` API.

### Vector Function ABI (`_ZGV`) Symbols

Vector math routines follow the standard Vector Function ABI naming convention:

```text
_ZGV<isa><mask><lanes><params>_<name>
```

- `isa`: `n` for `aarch64` Advanced SIMD (NEON), `b` for `x86_64` SSE2, `d` for `x86_64` AVX2, `e` for `x86_64` AVX-512, `s` for `aarch64` SVE.
- `mask`: `N` for unmasked, `M` for masked.
- `lanes`: number of vector lanes (for example `2` for `f64x2`, `4` for `f32x4`, `x` for scalable SVE).
- `params`: parameter kind per argument (`v` for vector).

Public slice helpers in `libm_rs::vector` (`vexp`, `vlog`, `vexpf`, `vlogf`) follow the classic `libmvec` naming convention. Each slice routine loops over 128-bit vector chunks on supported targets (`aarch64` and `x86_64`), calling the corresponding `_ZGV*` symbol directly, and falls back to scalar calls for tail elements or unsupported targets.

## Vector coverage

Each function has both f32 and f64 implementations. The slice helpers expose
exp and log. The architecture modules expose the individual ABI functions.

| Target | Prefix | Functions |
| --- | --- | --- |
| [AArch64 NEON](src/vector/aarch64_neon.rs) | _ZGVnN | sin, cos, tanh, exp, exp2, log, log2 |
| [x86-64 SSE2](src/vector/x86_64.rs) | _ZGVbN | exp, log |
| x86-64 AVX2 | _ZGVdN | exp, log |
| x86-64 AVX-512F | _ZGVeN | exp, log |

AVX2 and AVX-512F require the corresponding compile-time target feature.
See [the accuracy checker](examples/ulp.rs) for test inputs and error bounds.

## Provenance and license

See [LICENSE](LICENSE) and [LICENSE.txt](LICENSE.txt) for licensing.
The vector implementations cite the Arm optimized-routines algorithms they port.
