//! A monotonic clock reading.
//!
//! `core::time::Duration` is already `no_std`; only the *reading* is not, because taking one is a
//! syscall. This is `std::time::Instant` and nothing else: the compiler measures elapsed time and
//! never asks the wall clock what day it is.

use core::time::Duration;

#[cfg(not(target_os = "solana"))]
use crate::libc_lite as libc;

/// A point on the monotonic clock.
///
/// Monotonic, so it does not move when the system clock is adjusted - which is the property the
/// measurements need and the reason this is not `gettimeofday`.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Instant {
    nanos: u128,
}

impl Instant {
    /// Read the clock.
    pub fn now() -> Instant {
        #[cfg(target_os = "solana")]
        {
            Instant { nanos: 0 }
        }
        #[cfg(not(target_os = "solana"))]
        #[cfg(target_os = "windows")]
        {
            Instant { nanos: crate::clock::now_ns() as u128 }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
            Instant { nanos: (ts.tv_sec as u128) * 1_000_000_000 + (ts.tv_nsec as u128) }
        }
    }

    /// Time since an earlier reading.
    ///
    /// Saturates at zero rather than panicking. `std` panics here when `earlier` is later, which
    /// on a monotonic clock means the caller compared two readings in the wrong order - a bug
    /// worth a wrong number rather than a killed compilation.
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        let d = self.nanos.saturating_sub(earlier.nanos);
        Duration::new((d / 1_000_000_000) as u64, (d % 1_000_000_000) as u32)
    }

    /// Time since this reading.
    pub fn elapsed(&self) -> Duration {
        Instant::now().duration_since(*self)
    }

    /// Time since an earlier reading, or `None` when `earlier` is the later of the two.
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        let d = self.nanos.checked_sub(earlier.nanos)?;
        Some(Duration::new((d / 1_000_000_000) as u64, (d % 1_000_000_000) as u32))
    }

    /// Time since an earlier reading, zero when `earlier` is the later of the two.
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }

    /// This reading moved later by `duration`, or `None` when the result does not fit.
    pub fn checked_add(&self, duration: Duration) -> Option<Instant> {
        self.nanos.checked_add(duration.as_nanos()).map(|nanos| Instant { nanos })
    }

    /// This reading moved earlier by `duration`, or `None` when that is before the origin of the clock.
    pub fn checked_sub(&self, duration: Duration) -> Option<Instant> {
        self.nanos.checked_sub(duration.as_nanos()).map(|nanos| Instant { nanos })
    }
}

impl core::ops::Sub for Instant {
    type Output = Duration;
    fn sub(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }
}

/// A reading moved later. Saturates rather than panicking, for the reason `duration_since` does.
impl core::ops::Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, duration: Duration) -> Instant {
        Instant { nanos: self.nanos.saturating_add(duration.as_nanos()) }
    }
}

impl core::ops::AddAssign<Duration> for Instant {
    fn add_assign(&mut self, duration: Duration) {
        *self = *self + duration;
    }
}

/// A reading moved earlier. Saturates at the origin of the clock.
impl core::ops::Sub<Duration> for Instant {
    type Output = Instant;
    fn sub(self, duration: Duration) -> Instant {
        Instant { nanos: self.nanos.saturating_sub(duration.as_nanos()) }
    }
}

/// A reading of the processor time the calling thread has consumed.
///
/// Unlike `Instant` it does not advance while the thread is descheduled, blocked or waiting in a
/// queue, so a span measured with it is the work the thread did and nothing else. Two readings
/// are comparable only when taken on the same thread. On a target with no per-thread clock it is
/// the monotonic clock.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ThreadCpuInstant {
    // Signed: a reading moved earlier than the thread's start is still a valid origin for a span.
    nanos: i128,
}

impl ThreadCpuInstant {
    /// Read the calling thread's processor clock.
    pub fn now() -> ThreadCpuInstant {
        #[cfg(target_os = "solana")]
        {
            ThreadCpuInstant { nanos: 0 }
        }
        #[cfg(not(target_os = "solana"))]
        #[cfg(target_os = "windows")]
        {
            let mut c = libc::win32::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let mut e = libc::win32::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let mut k = libc::win32::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let mut u = libc::win32::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let ok = unsafe {
                libc::win32::GetThreadTimes(
                    libc::win32::GetCurrentThread(),
                    &mut c,
                    &mut e,
                    &mut k,
                    &mut u,
                )
            };
            if ok != 0 {
                let kt = (u64::from(k.dwHighDateTime) << 32) | u64::from(k.dwLowDateTime);
                let ut = (u64::from(u.dwHighDateTime) << 32) | u64::from(u.dwLowDateTime);
                ThreadCpuInstant { nanos: ((kt as i128) + (ut as i128)) * 100 }
            } else {
                ThreadCpuInstant { nanos: crate::clock::now_ns() as i128 }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // CLOCK_THREAD_CPUTIME_ID: 16 on Darwin, 3 on Linux.
            #[cfg(target_os = "macos")]
            unsafe {
                libc::clock_gettime(16 as _, &mut ts)
            };
            #[cfg(target_os = "linux")]
            unsafe {
                libc::clock_gettime(3 as _, &mut ts)
            };
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            unsafe {
                libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts)
            };
            ThreadCpuInstant { nanos: (ts.tv_sec as i128) * 1_000_000_000 + (ts.tv_nsec as i128) }
        }
    }

    /// Processor time the calling thread has consumed since this reading. Saturates at zero.
    pub fn elapsed(&self) -> Duration {
        let d = ThreadCpuInstant::now().nanos.saturating_sub(self.nanos).max(0);
        Duration::new((d / 1_000_000_000) as u64, (d % 1_000_000_000) as u32)
    }

    /// This reading moved earlier by `duration`, so a span resumed on any thread carries the
    /// processor time already charged to it. `None` only when the result does not fit.
    pub fn checked_sub(&self, duration: Duration) -> Option<ThreadCpuInstant> {
        let earlier = i128::try_from(duration.as_nanos()).ok()?;
        self.nanos.checked_sub(earlier).map(|nanos| ThreadCpuInstant { nanos })
    }
}

/// Seconds since the Unix epoch.
///
/// Not an `Instant`: this is the wall clock, it moves when the system clock is adjusted, and the
/// two must not be confused. Whole seconds because both callers - a timestamp stamped into a file
/// and a file-modification comparison - are working at that resolution already.
pub fn epoch_secs() -> i64 {
    #[cfg(target_os = "solana")]
    {
        0
    }
    #[cfg(not(target_os = "solana"))]
    #[cfg(target_os = "windows")]
    {
        let mut ft = libc::win32::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        unsafe { libc::win32::GetSystemTimeAsFileTime(&mut ft) };
        let ticks_100ns = (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime);
        const WINDOWS_TO_UNIX_EPOCH_100NS: u64 = 116_444_736_000_000_000;
        ((ticks_100ns as i64) - (WINDOWS_TO_UNIX_EPOCH_100NS as i64)) / 10_000_000
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        unsafe { libc::clock_gettime(libc::CLOCK_REALTIME, &mut ts) };
        // As in `file::Metadata::modified_secs`: `time_t` is `i64` here, and a target where it is
        // not gets a type error rather than a cast that quietly loses the top half.
        ts.tv_sec
    }
}
