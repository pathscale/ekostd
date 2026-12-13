//! What the host processor can do, asked at run time.
//!
//! `std::arch::is_aarch64_feature_detected!` and `std::is_x86_feature_detected!` are the two
//! reasons `cranelift-native` was not `#![no_std]`. There is no `core` equivalent: the macros are
//! `std_detect`, which `core` deliberately does not carry because the answer comes from the
//! operating system on every architecture except x86.
//!
//! So it comes from the operating system here instead. This is not a reimplementation of feature
//! detection in general; it is the nine aarch64 predicates and the twenty x86-64 predicates that
//! the backend actually reads, and nothing else. Adding one is adding a field.
//!
//! **Not cached.** `std_detect` memoises because `is_x86_feature_detected!` can sit in a hot
//! loop; the only caller here is `cranelift_native::infer_native_flags`, which runs twice per
//! compilation unit. Eleven `sysctl` calls at that rate are not worth a static to get wrong. A
//! caller that does put this in a loop should cache it itself, or this should grow one.
//!
//! The bit positions and sysctl names are the ones `std_detect` uses, which are in turn the ones
//! the kernel headers and the Intel and AMD manuals document. A wrong bit here does not fail
//! loudly: it silently tells the backend a feature is present that is not, and the first symptom
//! is `SIGILL` in generated code. That is why each block names its source.

#[cfg(target_arch = "aarch64")]
use crate::libc_lite as libc;

/// What the host aarch64 processor supports, of the features the backend asks about.
///
/// Fields, not methods, because every one of them costs a syscall on Darwin and the callers want
/// all of them at once.
#[cfg(target_arch = "aarch64")]
#[derive(Debug, Clone, Copy, Default)]
pub struct Aarch64Features {
    /// FEAT_LSE: the large-system atomics, `CAS`/`SWP`/`LDADD` and friends.
    pub lse: bool,
    /// FEAT_PAuth: pointer authentication, which is what `sign_return_address` needs.
    pub pauth: bool,
    /// FEAT_FP16: half-precision floating point as an arithmetic type.
    pub fp16: bool,
    /// FEAT_DotProd: `SDOT`/`UDOT`.
    pub dotprod: bool,
    /// FEAT_I8MM: the 8-bit integer matrix-multiply instructions.
    pub i8mm: bool,
    /// FEAT_BTI: branch target identification, which changes how pages are mapped executable.
    pub bti: bool,
    /// FEAT_BF16: BFloat16 arithmetic and `BFMMLA` / `BFDOT` matrix-multiply instructions.
    pub bf16: bool,
    /// FEAT_SME with `SME_F32F32` (`FMOPA` 32-bit float outer products).
    pub sme: bool,
    /// FEAT_SME2 with `SME_B16F32` (`BFMOPA` BFloat16-to-FP32 outer products).
    pub sme2: bool,
}

#[cfg(target_arch = "aarch64")]
impl Aarch64Features {
    /// Ask the operating system.
    pub fn detect() -> Aarch64Features {
        detect_aarch64()
    }
}

/// Darwin publishes CPU features as `sysctl` nodes.
///
/// The names are the modern `hw.optional.arm.FEAT_*` spelling, which macOS has exposed since
/// 12.3. A node that does not exist returns an error, which reads as "not present" - the correct
/// answer on an older kernel for every feature the backend asks about, since none of them existed
/// on a Mac before Apple Silicon.
///
/// Source: Apple's "Determining Instruction Set Characteristics", and `std_detect`'s
/// `os/darwin/aarch64.rs`, which is where these exact names come from.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple", not(any(target_os = "none", target_os = "uefi"))))]
fn detect_aarch64() -> Aarch64Features {
    let sme = sysctl_flag(c"hw.optional.arm.FEAT_SME")
        && sysctl_flag(c"hw.optional.arm.SME_F32F32");
    let sme2 = sme
        && sysctl_flag(c"hw.optional.arm.FEAT_SME2")
        && sysctl_flag(c"hw.optional.arm.SME_B16F32");
    Aarch64Features {
        lse: sysctl_flag(c"hw.optional.arm.FEAT_LSE"),
        pauth: sysctl_flag(c"hw.optional.arm.FEAT_PAuth"),
        fp16: sysctl_flag(c"hw.optional.arm.FEAT_FP16"),
        dotprod: sysctl_flag(c"hw.optional.arm.FEAT_DotProd"),
        i8mm: sysctl_flag(c"hw.optional.arm.FEAT_I8MM"),
        bti: sysctl_flag(c"hw.optional.arm.FEAT_BTI"),
        bf16: sysctl_flag(c"hw.optional.arm.FEAT_BF16"),
        sme,
        sme2,
    }
}

/// Read one `sysctl` node as a boolean.
///
/// # Safety
///
/// `sysctlbyname` writes at most `len` bytes into the buffer and updates `len` with what it
/// wrote. The buffer is a local `i32` and `len` starts at its size, so the call cannot write past
/// it whatever the node's real width is.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple", not(any(target_os = "none", target_os = "uefi"))))]
fn sysctl_flag(name: &core::ffi::CStr) -> bool {
    let mut enabled: i32 = 0;
    let mut len: usize = core::mem::size_of::<i32>();
    let ok = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&raw mut enabled).cast(),
            &mut len,
            core::ptr::null_mut(),
            0,
        )
    };
    ok == 0 && enabled != 0
}

/// Linux publishes CPU features in the auxiliary vector.
///
/// Bit positions are `arch/arm64/include/uapi/asm/hwcap.h`. `fp16` is two bits, not one: the
/// scalar half-precision support (`FPHP`) and the base floating point unit both have to be there
/// before the type is usable.
#[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi", target_os = "linux")))]
fn detect_aarch64() -> Aarch64Features {
    const AT_HWCAP: libc::c_ulong = 16;
    const AT_HWCAP2: libc::c_ulong = 26;

    let hwcap = unsafe { libc::getauxval(AT_HWCAP) };
    let hwcap2 = unsafe { libc::getauxval(AT_HWCAP2) };
    let bit = |word: libc::c_ulong, n: u32| ((word as u64) & (1u64 << n)) != 0;
    let sme = bit(hwcap2, 23) && bit(hwcap2, 31);
    let sme2 = sme && bit(hwcap2, 37) && bit(hwcap2, 34);

    Aarch64Features {
        lse: bit(hwcap, 8),
        pauth: bit(hwcap, 30),
        fp16: bit(hwcap, 0) && bit(hwcap, 9),
        dotprod: bit(hwcap, 20),
        i8mm: bit(hwcap2, 13),
        bti: bit(hwcap2, 17),
        bf16: bit(hwcap2, 14),
        sme,
        sme2,
    }
}

/// An aarch64 host that is neither Darwin nor Linux.
///
/// Every field false. That is the conservative answer and not a silent stub: claiming a feature
/// the processor lacks produces `SIGILL` in emitted code, whereas claiming none produces
/// baseline Armv8.0 code that runs everywhere. A port that wants the features adds its own
/// branch above.
#[cfg(all(
    target_arch = "aarch64",
    not(any(target_os = "none", target_os = "uefi")),
    not(target_vendor = "apple"),
    not(target_os = "linux")
))]
fn detect_aarch64() -> Aarch64Features {
    Aarch64Features::default()
}

/// Memoized runtime feature check backing `std::arch::is_aarch64_feature_detected!`.
#[cfg(target_arch = "aarch64")]
pub fn aarch64_feature_detected(feature: &str) -> bool {
    use core::sync::atomic::{AtomicU64, Ordering};

    const INIT: u64 = 1u64 << 63;
    const BIT_NEON: u32 = 0;
    const BIT_FP: u32 = 1;
    const BIT_CRC: u32 = 2;
    const BIT_PMULL: u32 = 3;
    const BIT_AES: u32 = 4;
    const BIT_SHA2: u32 = 5;
    const BIT_SHA3: u32 = 6;
    const BIT_LSE: u32 = 7;
    const BIT_FP16: u32 = 8;
    const BIT_DOTPROD: u32 = 9;
    const BIT_I8MM: u32 = 10;
    const BIT_BF16: u32 = 11;
    const BIT_BTI: u32 = 12;
    const BIT_PAUTH: u32 = 13;
    const BIT_SME: u32 = 14;
    const BIT_SME2: u32 = 15;
    const BIT_RDM: u32 = 16;
    const BIT_RCPC: u32 = 17;
    const BIT_RCPC2: u32 = 18;
    const BIT_FCMA: u32 = 19;
    const BIT_JSCVT: u32 = 20;
    const BIT_FHM: u32 = 21;
    const BIT_DIT: u32 = 22;
    const BIT_DPB: u32 = 23;
    const BIT_DPB2: u32 = 24;
    const BIT_SB: u32 = 25;
    const BIT_SSBS: u32 = 26;
    const BIT_FRINTTS: u32 = 27;
    const BIT_FLAGM: u32 = 28;

    static CACHE: AtomicU64 = AtomicU64::new(0);

    let mut mask = CACHE.load(Ordering::Relaxed);
    if (mask & INIT) == 0 {
        let base = detect_aarch64();
        let mut m = INIT;
        let mut set = |b: u32, v: bool| {
            if v {
                m |= 1u64 << b;
            }
        };
        set(BIT_LSE, base.lse);
        set(BIT_FP16, base.fp16);
        set(BIT_DOTPROD, base.dotprod);
        set(BIT_I8MM, base.i8mm);
        set(BIT_BF16, base.bf16);
        set(BIT_BTI, base.bti);
        set(BIT_PAUTH, base.pauth);
        set(BIT_SME, base.sme);
        set(BIT_SME2, base.sme2);

        #[cfg(all(target_vendor = "apple", not(any(target_os = "none", target_os = "uefi"))))]
        {
            set(BIT_NEON, sysctl_flag(c"hw.optional.arm.AdvSIMD") || sysctl_flag(c"hw.optional.neon"));
            set(BIT_FP, sysctl_flag(c"hw.optional.floatingpoint"));
            set(BIT_CRC, sysctl_flag(c"hw.optional.arm.FEAT_CRC32") || sysctl_flag(c"hw.optional.armv8_crc32"));
            set(BIT_PMULL, sysctl_flag(c"hw.optional.arm.FEAT_PMULL"));
            set(BIT_AES, sysctl_flag(c"hw.optional.arm.FEAT_AES"));
            set(BIT_SHA2, sysctl_flag(c"hw.optional.arm.FEAT_SHA1") && sysctl_flag(c"hw.optional.arm.FEAT_SHA256"));
            set(BIT_SHA3, sysctl_flag(c"hw.optional.arm.FEAT_SHA512") && sysctl_flag(c"hw.optional.arm.FEAT_SHA3"));
            set(BIT_RDM, sysctl_flag(c"hw.optional.arm.FEAT_RDM"));
            set(BIT_RCPC, sysctl_flag(c"hw.optional.arm.FEAT_LRCPC"));
            set(BIT_RCPC2, sysctl_flag(c"hw.optional.arm.FEAT_LRCPC2"));
            set(BIT_FCMA, sysctl_flag(c"hw.optional.arm.FEAT_FCMA"));
            set(BIT_JSCVT, sysctl_flag(c"hw.optional.arm.FEAT_JSCVT"));
            set(BIT_FHM, sysctl_flag(c"hw.optional.arm.FEAT_FHM"));
            set(BIT_DIT, sysctl_flag(c"hw.optional.arm.FEAT_DIT"));
            set(BIT_DPB, sysctl_flag(c"hw.optional.arm.FEAT_DPB"));
            set(BIT_DPB2, sysctl_flag(c"hw.optional.arm.FEAT_DPB2"));
            set(BIT_SB, sysctl_flag(c"hw.optional.arm.FEAT_SB"));
            set(BIT_SSBS, sysctl_flag(c"hw.optional.arm.FEAT_SSBS"));
            set(BIT_FRINTTS, sysctl_flag(c"hw.optional.arm.FEAT_FRINTTS"));
            set(BIT_FLAGM, sysctl_flag(c"hw.optional.arm.FEAT_FlagM"));
        }

        #[cfg(any(target_os = "none", target_os = "uefi", target_os = "linux"))]
        {
            const AT_HWCAP: libc::c_ulong = 16;
            const AT_HWCAP2: libc::c_ulong = 26;
            let hwcap = unsafe { libc::getauxval(AT_HWCAP) };
            let hwcap2 = unsafe { libc::getauxval(AT_HWCAP2) };
            let bit = |word: libc::c_ulong, n: u32| ((word as u64) & (1u64 << n)) != 0;
            set(BIT_FP, bit(hwcap, 0));
            set(BIT_NEON, bit(hwcap, 1));
            set(BIT_AES, bit(hwcap, 3));
            set(BIT_PMULL, bit(hwcap, 4));
            set(BIT_SHA2, bit(hwcap, 5) && bit(hwcap, 6));
            set(BIT_CRC, bit(hwcap, 7));
            set(BIT_RDM, bit(hwcap, 12));
            set(BIT_JSCVT, bit(hwcap, 13));
            set(BIT_FCMA, bit(hwcap, 14));
            set(BIT_RCPC, bit(hwcap, 15));
            set(BIT_DPB, bit(hwcap, 16));
            set(BIT_SHA3, bit(hwcap, 17) && bit(hwcap, 21));
            set(BIT_FHM, bit(hwcap, 23));
            set(BIT_DIT, bit(hwcap, 24));
            set(BIT_RCPC2, bit(hwcap, 26));
            set(BIT_FLAGM, bit(hwcap, 27));
            set(BIT_SSBS, bit(hwcap, 28));
            set(BIT_SB, bit(hwcap, 29));
            set(BIT_DPB2, bit(hwcap2, 0));
            set(BIT_FRINTTS, bit(hwcap2, 5));
        }

        CACHE.store(m, Ordering::Relaxed);
        mask = m;
    }

    let idx = match feature {
        "neon" | "asimd" => BIT_NEON,
        "fp" => BIT_FP,
        "crc" => BIT_CRC,
        "pmull" => BIT_PMULL,
        "aes" => BIT_AES,
        "sha2" => BIT_SHA2,
        "sha3" => BIT_SHA3,
        "lse" => BIT_LSE,
        "fp16" => BIT_FP16,
        "dotprod" => BIT_DOTPROD,
        "i8mm" => BIT_I8MM,
        "bf16" => BIT_BF16,
        "bti" => BIT_BTI,
        "paca" | "pacg" => BIT_PAUTH,
        "sme" => BIT_SME,
        "sme2" => BIT_SME2,
        "rdm" => BIT_RDM,
        "rcpc" => BIT_RCPC,
        "rcpc2" => BIT_RCPC2,
        "fcma" => BIT_FCMA,
        "jscvt" => BIT_JSCVT,
        "fhm" => BIT_FHM,
        "dit" => BIT_DIT,
        "dpb" => BIT_DPB,
        "dpb2" => BIT_DPB2,
        "sb" => BIT_SB,
        "ssbs" => BIT_SSBS,
        "frintts" => BIT_FRINTTS,
        "flagm" => BIT_FLAGM,
        _ => return false,
    };
    (mask & (1u64 << idx)) != 0
}

#[cfg(not(target_arch = "aarch64"))]
pub fn aarch64_feature_detected(_feature: &str) -> bool {
    false
}

/// What the host x86-64 processor supports, of the features the backend asks about.
#[cfg(target_arch = "x86_64")]
#[derive(Debug, Clone, Copy, Default)]
pub struct X86Features {
    /// SSE2. Baseline for the target, but the backend still refuses to run without it.
    pub sse2: bool,
    /// `CMPXCHG16B`, which is how a 128-bit atomic is done without FEAT_LSE's equivalent.
    pub cmpxchg16b: bool,
    /// SSE3.
    pub sse3: bool,
    /// SSSE3.
    pub ssse3: bool,
    /// SSE4.1.
    pub sse41: bool,
    /// SSE4.2.
    pub sse42: bool,
    /// `POPCNT`.
    pub popcnt: bool,
    /// AVX. Requires the OS to have opted into saving the wide registers.
    pub avx: bool,
    /// AVX2.
    pub avx2: bool,
    /// FMA.
    pub fma: bool,
    /// AVX-VNNI, the VEX-encoded dot products.
    pub avx_vnni: bool,
    /// AVX-512 VNNI.
    pub avx512vnni: bool,
    /// BMI1.
    pub bmi1: bool,
    /// BMI2.
    pub bmi2: bool,
    /// AVX-512 BITALG.
    pub avx512bitalg: bool,
    /// AVX-512 DQ.
    pub avx512dq: bool,
    /// AVX-512 F, the foundation the rest of AVX-512 sits on.
    pub avx512f: bool,
    /// AVX-512 VL.
    pub avx512vl: bool,
    /// AVX-512 VBMI.
    pub avx512vbmi: bool,
    /// `LZCNT`, which is ABM on AMD.
    pub lzcnt: bool,
}

#[cfg(target_arch = "x86_64")]
impl X86Features {
    /// Ask the processor.
    pub fn detect() -> X86Features {
        detect_x86()
    }
}

/// x86 feature detection is the `CPUID` instruction and needs no operating system, which is why
/// this is the one architecture `core` could have carried and did not.
///
/// The leaves and bit positions are Intel SDM Volume 2 "CPUID", cross-checked against
/// `std_detect`'s `os/x86.rs`.
///
/// The `XCR0` dance is the part that is easy to get wrong and matters most. A processor can
/// report AVX while the operating system has not enabled saving the wide registers across a
/// context switch, and using AVX then corrupts state rather than trapping. So AVX and everything
/// above it is gated on `OSXSAVE` plus the `XCR0` bits, exactly as the SDM requires.
///
/// `__cpuid` became a safe function in recent Rust and was `unsafe` before, so the blocks below
/// are needed on an older toolchain and redundant on a newer one. Allowed rather than removed,
/// so the crate builds on both without a warning.
#[cfg(target_arch = "x86_64")]
#[allow(unused_unsafe)]
fn detect_x86() -> X86Features {
    use core::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv, CpuidResult};

    let mut f = X86Features::default();

    // `CPUID` is unconditionally present on x86-64, so every call below is defined.
    let CpuidResult { eax: max_leaf, .. } = unsafe { __cpuid(0) };
    if max_leaf < 1 {
        return f;
    }

    let CpuidResult { ecx: info_ecx, edx: info_edx, .. } = unsafe { __cpuid(1) };
    let (ext_ebx, ext_ecx, ext_eax_1) = if max_leaf >= 7 {
        let CpuidResult { ebx, ecx, .. } = unsafe { __cpuid(7) };
        let CpuidResult { eax, .. } = unsafe { __cpuid_count(7, 1) };
        (ebx, ecx, eax)
    } else {
        (0, 0, 0)
    };
    let CpuidResult { eax: max_ext_leaf, .. } = unsafe { __cpuid(0x8000_0000) };
    let ext_info_ecx = if max_ext_leaf >= 0x8000_0001 {
        let CpuidResult { ecx, .. } = unsafe { __cpuid(0x8000_0001) };
        ecx
    } else {
        0
    };

    let bit = |word: u32, n: u32| word & (1 << n) != 0;

    f.sse3 = bit(info_ecx, 0);
    f.ssse3 = bit(info_ecx, 9);
    f.cmpxchg16b = bit(info_ecx, 13);
    f.sse41 = bit(info_ecx, 19);
    f.sse42 = bit(info_ecx, 20);
    f.popcnt = bit(info_ecx, 23);
    f.sse2 = bit(info_edx, 26);
    f.bmi1 = bit(ext_ebx, 3);
    f.bmi2 = bit(ext_ebx, 8);
    f.lzcnt = bit(ext_info_ecx, 5);

    let f16c = bit(info_ecx, 29);
    let xsave = bit(info_ecx, 26);
    let osxsave = bit(info_ecx, 27);
    if !(xsave && osxsave) {
        return f;
    }

    // Reading `XCR0` is defined here and only here: `XGETBV` raises #UD unless `CR4.OSXSAVE` is
    // set, which is exactly what the `osxsave` bit reports.
    let xcr0 = unsafe { _xgetbv(0) };
    // `XCR0.SSE[1]` and `XCR0.AVX[2]`.
    let os_avx = xcr0 & 0b110 == 0b110;
    // `XCR0.opmask[5]`, `XCR0.ZMM_hi256[6]`, `XCR0.Hi16_ZMM[7]`.
    let os_avx512 = xcr0 & 0xe0 == 0xe0;
    if !os_avx {
        return f;
    }

    f.fma = bit(info_ecx, 12);
    f.avx = bit(info_ecx, 28);
    f.avx2 = bit(ext_ebx, 5);
    f.avx_vnni = bit(ext_eax_1, 4);

    // Rust's own detection makes AVX-512F imply FMA and F16C, on the grounds that the instruction
    // set does not formally require them but no processor ships one without the others. The
    // backend inherits that, so that a flag set here means the same thing it meant before.
    if os_avx512 && f16c && f.fma {
        f.avx512f = bit(ext_ebx, 16);
        f.avx512dq = bit(ext_ebx, 17);
        f.avx512vl = bit(ext_ebx, 31);
        f.avx512vbmi = bit(ext_ecx, 1);
        f.avx512vnni = bit(ext_ecx, 11);
        f.avx512bitalg = bit(ext_ecx, 12);
    }

    f
}

/// Memoized runtime feature check backing `std::arch::is_x86_feature_detected!`.
#[cfg(target_arch = "x86_64")]
pub fn x86_feature_detected(feature: &str) -> bool {
    use core::sync::atomic::{AtomicU64, Ordering};

    const INIT: u64 = 1u64 << 63;
    static CACHE: AtomicU64 = AtomicU64::new(0);

    let mut mask = CACHE.load(Ordering::Relaxed);
    if (mask & INIT) == 0 {
        let f = detect_x86();
        let mut m = INIT;
        let mut set = |b: u32, v: bool| {
            if v {
                m |= 1u64 << b;
            }
        };
        set(0, f.sse2);
        set(1, f.cmpxchg16b);
        set(2, f.sse3);
        set(3, f.ssse3);
        set(4, f.sse41);
        set(5, f.sse42);
        set(6, f.popcnt);
        set(7, f.avx);
        set(8, f.avx2);
        set(9, f.fma);
        set(10, f.avx_vnni);
        set(11, f.avx512vnni);
        set(12, f.bmi1);
        set(13, f.bmi2);
        set(14, f.avx512bitalg);
        set(15, f.avx512dq);
        set(16, f.avx512f);
        set(17, f.avx512vl);
        set(18, f.avx512vbmi);
        set(19, f.lzcnt);
        CACHE.store(m, Ordering::Relaxed);
        mask = m;
    }

    let idx: u32 = match feature {
        "sse" | "sse2" => 0,
        "cmpxchg16b" => 1,
        "sse3" => 2,
        "ssse3" => 3,
        "sse4.1" => 4,
        "sse4.2" => 5,
        "popcnt" => 6,
        "avx" => 7,
        "avx2" => 8,
        "fma" => 9,
        "avxvnni" => 10,
        "avx512vnni" => 11,
        "bmi1" => 12,
        "bmi2" => 13,
        "avx512bitalg" => 14,
        "avx512dq" => 15,
        "avx512f" => 16,
        "avx512vl" => 17,
        "avx512vbmi" => 18,
        "lzcnt" => 19,
        _ => return false,
    };
    (mask & (1u64 << idx)) != 0
}

#[cfg(not(target_arch = "x86_64"))]
pub fn x86_feature_detected(_feature: &str) -> bool {
    false
}
