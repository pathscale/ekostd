//! The process: its id, and how many threads the machine will usefully run.

use crate::libc_lite as libc;

/// This process's id.
pub fn id() -> u32 {
    (unsafe { libc::getpid() }) as u32
}

/// How many threads this machine will usefully run at once.
///
/// `std::thread::available_parallelism` returns a `Result<NonZero<usize>>` because it can fail to
/// ask. This returns 1 in that case, which is what every caller here does with the error anyway,
/// and 1 is the answer that cannot be wrong.
#[cfg(all(target_os = "macos", not(any(target_os = "none", target_os = "uefi"))))]
fn macos_perf_level0_cpus() -> Option<usize> {
    let include_ecores = unsafe { libc::getenv(c"EKO_INCLUDE_ECORES".as_ptr()) };
    if !include_ecores.is_null() {
        let b0 = unsafe { *include_ecores } as u8;
        if b0 == b'1' && (unsafe { *include_ecores.add(1) } as u8) == 0 {
            return None;
        }
    }
    let mut raw = [0u8; 8];
    let mut len = raw.len();
    let rc = unsafe {
        libc::sysctlbyname(
            c"hw.perflevel0.logicalcpu".as_ptr(),
            raw.as_mut_ptr().cast(),
            &mut len,
            core::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return None;
    }
    let val: i64 = match len {
        4 => i64::from(i32::from_ne_bytes([raw[0], raw[1], raw[2], raw[3]])),
        8 => i64::from_ne_bytes(raw),
        _ => return None,
    };
    (val >= 1).then_some(val as usize)
}

pub fn available_parallelism() -> usize {
    static CACHED: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    let cached = CACHED.load(core::sync::atomic::Ordering::Relaxed);
    if cached != 0 {
        return cached;
    }
    #[cfg(all(target_os = "macos", not(any(target_os = "none", target_os = "uefi"))))]
    let resolved = if let Some(pcores) = macos_perf_level0_cpus() {
        pcores
    } else {
        let n = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
        if n < 1 { 1 } else { n as usize }
    };
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows", all(target_os = "macos", not(any(target_os = "none", target_os = "uefi"))))))]
    let resolved = {
        let n = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
        if n < 1 { 1 } else { n as usize }
    };
    #[cfg(target_os = "windows")]
    let resolved = {
        let mut info: libc::win32::SYSTEM_INFO = unsafe { core::mem::zeroed() };
        unsafe { libc::win32::GetSystemInfo(&mut info) };
        if info.dwNumberOfProcessors < 1 { 1 } else { info.dwNumberOfProcessors as usize }
    };
    #[cfg(any(target_os = "none", target_os = "uefi"))]
    let resolved = 1usize;
    CACHED.store(resolved, core::sync::atomic::Ordering::Relaxed);
    resolved
}

/// End the process with `code`.
///
/// `libc::exit`, so atexit handlers and stdio flushing happen. It is the entry point's way of
/// reporting failure: `main` in a `no_std` binary returns `()`, because `Termination` - the trait
/// that turns a `Result` into an exit status - is std's.
pub fn exit(code: i32) -> ! {
    // Safe: `exit` does not return, and the process is being torn down either way.
    unsafe { libc::exit(code) }
}

/// Terminate immediately without unwinding or running Rust destructors.
pub fn abort() -> ! {
    let msg = b"trap: cause=eko::proc::abort\n";
    // Safe: writes a static slice to stderr before terminating without returning.
    unsafe {
        let _ = libc::write(2, msg.as_ptr().cast(), msg.len());
        libc::abort()
    }
}

/// Real user ID of the calling process.
pub fn getuid() -> u32 {
    #[cfg(target_os = "windows")]
    { 0 }
    #[cfg(not(target_os = "windows"))]
    unsafe { libc::getuid() }
}

/// Effective user ID of the calling process.
pub fn geteuid() -> u32 {
    #[cfg(target_os = "windows")]
    { 0 }
    #[cfg(not(target_os = "windows"))]
    unsafe { libc::geteuid() }
}

/// Real group ID of the calling process.
pub fn getgid() -> u32 {
    #[cfg(target_os = "windows")]
    { 0 }
    #[cfg(not(target_os = "windows"))]
    unsafe { libc::getgid() }
}

/// Effective group ID of the calling process.
pub fn getegid() -> u32 {
    #[cfg(target_os = "windows")]
    { 0 }
    #[cfg(not(target_os = "windows"))]
    unsafe { libc::getegid() }
}

/// Send signal `sig` to process `pid`.
pub fn kill(pid: i32, sig: i32) -> Result<(), crate::Errno> {
    #[cfg(target_os = "windows")]
    {
        let _ = (pid, sig);
        Err(crate::Errno(libc::ENOSYS))
    }
    #[cfg(not(target_os = "windows"))]
    crate::checked(unsafe { libc::kill(pid, sig) }).map(|_| ())
}

/// Sentinel representing no resource limit.
pub const RLIM_INFINITY: u64 = u64::MAX;

/// Resource kinds supported by [`getrlimit`] and [`setrlimit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    /// CPU time limit in seconds.
    Cpu,
    /// Maximum number of open file descriptors.
    NoFile,
}

#[allow(dead_code)]
impl Resource {
    fn as_raw(self) -> libc::rlimit_resource_t {
        match self {
            Resource::Cpu => libc::RLIMIT_CPU,
            Resource::NoFile => libc::RLIMIT_NOFILE,
        }
    }
}

/// Soft and hard resource limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rlimit {
    /// Soft limit.
    pub cur: u64,
    /// Hard limit.
    pub max: u64,
}

/// Query the current soft and hard limits for `resource`.
pub fn getrlimit(resource: Resource) -> Result<Rlimit, crate::Errno> {
    #[cfg(target_os = "windows")]
    {
        let _ = resource;
        Err(crate::Errno(libc::ENOSYS))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut raw: libc::rlimit = unsafe { core::mem::zeroed() };
        crate::checked(unsafe { libc::getrlimit(resource.as_raw(), &mut raw) })?;
        let cur = if raw.rlim_cur == libc::RLIM_INFINITY { RLIM_INFINITY } else { raw.rlim_cur as u64 };
        let max = if raw.rlim_max == libc::RLIM_INFINITY { RLIM_INFINITY } else { raw.rlim_max as u64 };
        Ok(Rlimit { cur, max })
    }
}

/// Set the soft and hard limits for `resource`.
pub fn setrlimit(resource: Resource, limit: Rlimit) -> Result<(), crate::Errno> {
    #[cfg(target_os = "windows")]
    {
        let _ = (resource, limit);
        Err(crate::Errno(libc::ENOSYS))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let raw = libc::rlimit {
            rlim_cur: if limit.cur == RLIM_INFINITY {
                libc::RLIM_INFINITY
            } else {
                limit.cur as libc::rlim_t
            },
            rlim_max: if limit.max == RLIM_INFINITY {
                libc::RLIM_INFINITY
            } else {
                limit.max as libc::rlim_t
            },
        };
        crate::checked(unsafe { libc::setrlimit(resource.as_raw(), &raw) }).map(|_| ())
    }
}

/// Process resource usage summary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rusage {
    /// User CPU time in microseconds.
    pub user_micros: u64,
    /// System CPU time in microseconds.
    pub system_micros: u64,
    /// Maximum resident set size in bytes.
    pub max_rss_bytes: u64,
}

/// Replace the current process image with `path`, passing `args` (`argv`) and `envs` (`envp`).
pub fn execve(
    path: &str,
    args: &[&str],
    envs: &[&str],
) -> Result<core::convert::Infallible, crate::Errno> {
    #[cfg(all(target_arch = "aarch64", any(target_os = "none", target_os = "uefi")))]
    {
        let mut arg_slices: alloc::vec::Vec<&[u8]> = alloc::vec::Vec::with_capacity(args.len());
        let mut i = 0usize;
        while i < args.len() {
            arg_slices.push(args[i].as_bytes());
            i += 1;
        }
        let mut env_slices: alloc::vec::Vec<&[u8]> = alloc::vec::Vec::with_capacity(envs.len());
        let mut j = 0usize;
        while j < envs.len() {
            env_slices.push(envs[j].as_bytes());
            j += 1;
        }
        ::libc_rs::process::execve_bytes(path.as_bytes(), &arg_slices, &env_slices)
            .map_err(|e| crate::Errno(e.0))
    }
    #[cfg(any(all(target_arch = "x86_64", any(target_os = "none", target_os = "uefi")), target_os = "windows"))]
    {
        let _ = (path, args, envs);
        Err(crate::Errno(libc::ENOSYS))
    }
    #[cfg(not(any(target_os = "none", target_os = "uefi", target_os = "windows")))]
    {
        if path.is_empty() || path.as_bytes().contains(&0) {
            return Err(crate::Errno(libc::EINVAL));
        }
        let path_c = crate::path::Path::new(path).as_c();
        let mut arg_bufs: alloc::vec::Vec<alloc::vec::Vec<u8>> =
            alloc::vec::Vec::with_capacity(args.len());
        let mut i = 0usize;
        while i < args.len() {
            let b = args[i].as_bytes();
            if b.contains(&0) {
                return Err(crate::Errno(libc::EINVAL));
            }
            let mut v = alloc::vec::Vec::with_capacity(b.len() + 1);
            v.extend_from_slice(b);
            v.push(0);
            arg_bufs.push(v);
            i += 1;
        }
        let mut argv_ptrs: alloc::vec::Vec<*const libc::c_char> =
            alloc::vec::Vec::with_capacity(arg_bufs.len() + 1);
        let mut k = 0usize;
        while k < arg_bufs.len() {
            argv_ptrs.push(arg_bufs[k].as_ptr().cast());
            k += 1;
        }
        argv_ptrs.push(core::ptr::null());

        let mut env_bufs: alloc::vec::Vec<alloc::vec::Vec<u8>> =
            alloc::vec::Vec::with_capacity(envs.len());
        let mut m = 0usize;
        while m < envs.len() {
            let b = envs[m].as_bytes();
            if b.contains(&0) {
                return Err(crate::Errno(libc::EINVAL));
            }
            let mut v = alloc::vec::Vec::with_capacity(b.len() + 1);
            v.extend_from_slice(b);
            v.push(0);
            env_bufs.push(v);
            m += 1;
        }
        let mut envp_ptrs: alloc::vec::Vec<*const libc::c_char> =
            alloc::vec::Vec::with_capacity(env_bufs.len() + 1);
        let mut n = 0usize;
        while n < env_bufs.len() {
            envp_ptrs.push(env_bufs[n].as_ptr().cast());
            n += 1;
        }
        envp_ptrs.push(core::ptr::null());

        unsafe {
            libc::execve(path_c.as_ptr().cast(), argv_ptrs.as_ptr(), envp_ptrs.as_ptr());
        }
        Err(crate::Errno::current())
    }
}

/// Query resource usage for the calling process.
pub fn getrusage_self() -> Result<Rusage, crate::Errno> {
    #[cfg(target_os = "windows")]
    {
        Err(crate::Errno(libc::ENOSYS))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut raw: libc::rusage = unsafe { core::mem::zeroed() };
        crate::checked(unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut raw) })?;
        let user_micros = (raw.ru_utime.tv_sec.max(0) as u64)
            .saturating_mul(1_000_000)
            .saturating_add(raw.ru_utime.tv_usec.max(0) as u64);
        let system_micros = (raw.ru_stime.tv_sec.max(0) as u64)
            .saturating_mul(1_000_000)
            .saturating_add(raw.ru_stime.tv_usec.max(0) as u64);
        #[cfg(all(target_os = "macos", not(any(target_os = "none", target_os = "uefi"))))]
        let max_rss_bytes = raw.ru_maxrss.max(0) as u64;
        #[cfg(not(all(target_os = "macos", not(any(target_os = "none", target_os = "uefi")))))]
        let max_rss_bytes = (raw.ru_maxrss.max(0) as u64).saturating_mul(1024);
        Ok(Rusage { user_micros, system_micros, max_rss_bytes })
    }
}
