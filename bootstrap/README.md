# bootstrap

Source for the bootstrap units: `core/`, `alloc/`, `compiler_builtins/` and `libm-rs/`. `core` is
a `#![no_core]` subset, enough for the in-repo bootstrap units and not yet for arbitrary
third-party crates. `libm-rs` is the `#![no_std]` IEEE-754 scalar and SIMD vector math crate used
by `ekostd`, `compiler_builtins` and `ekod`.

There is no build harness here. The script that compiled a hand-made unit list with rustc and
then with ekod (`build.ts`, with `units-from-cargo.ts` and `sources.json`) was removed on
2026-11-12: it resolved features wrongly, wrote paths ekod refuses, and prepended these three
units to every crate by hand. Units come from Cargo through
`ekopathrs/tools/cargo-eko-source-driver`. How a build is given its `core` is the open design in
[../docs/CORE-AS-A-DEPENDENCY.md](../docs/CORE-AS-A-DEPENDENCY.md).

## Math package

The scalar functions and vector kernels live together in
[libm-rs](libm-rs/README.md). Its manifest defines an independent package in
this repository. Cargo uses the local path for development and the version
requirement on crates.io. Publish changed math releases before publishing
an ekostd release that requires them.
