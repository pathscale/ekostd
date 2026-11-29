//! Thread identity, sleeping, yielding, and thread-local storage over `eko::thread`.

pub use eko::thread::{scope, Scope, ThreadId};

use core::cell::{Cell, RefCell};
use core::fmt;
use core::num::NonZeroUsize;
use core::time::Duration;
use eko::libc_lite as libc;

use crate::io;

#[derive(Clone, Debug)]
pub struct Thread {
    id: ThreadId,
}

impl Thread {
    pub fn id(&self) -> ThreadId {
        self.id
    }

    pub fn name(&self) -> Option<&str> {
        None
    }
}

pub fn current() -> Thread {
    Thread { id: eko::thread::current_id() }
}

pub fn sleep(dur: Duration) {
    let spec = libc::timespec {
        tv_sec: dur.as_secs() as _,
        tv_nsec: dur.subsec_nanos() as _,
    };
    unsafe {
        libc::nanosleep(&spec, core::ptr::null_mut());
    }
}

pub fn yield_now() {
    unsafe {
        libc::sched_yield();
    }
}

pub fn panicking() -> bool {
    false
}

pub fn available_parallelism() -> io::Result<NonZeroUsize> {
    let n = eko::proc::available_parallelism().max(1);
    Ok(NonZeroUsize::new(n).unwrap())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AccessError {
    _priv: (),
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("already destroyed")
    }
}

impl core::error::Error for AccessError {}

pub struct LocalKey<T: 'static> {
    inner: eko::thread::LocalKey<T>,
}

unsafe impl<T: 'static> Send for LocalKey<T> {}
unsafe impl<T: 'static> Sync for LocalKey<T> {}

impl<T: 'static> LocalKey<T> {
    pub const fn new(init: fn() -> T) -> LocalKey<T> {
        LocalKey { inner: eko::thread::LocalKey::new(init) }
    }

    pub fn with<F, R>(&'static self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        self.inner.with(f)
    }

    pub fn try_with<F, R>(&'static self, f: F) -> Result<R, AccessError>
    where
        F: FnOnce(&T) -> R,
    {
        Ok(self.inner.with(f))
    }
}

impl<T: 'static> LocalKey<RefCell<T>> {
    pub fn with_borrow<F, R>(&'static self, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        self.with(|c| f(&c.borrow()))
    }

    pub fn with_borrow_mut<F, R>(&'static self, f: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        self.with(|c| f(&mut c.borrow_mut()))
    }

    pub fn set(&'static self, value: T) {
        self.with(|c| *c.borrow_mut() = value);
    }

    pub fn replace(&'static self, value: T) -> T {
        self.with(|c| c.replace(value))
    }

    pub fn take(&'static self) -> T
    where
        T: Default,
    {
        self.with(|c| c.take())
    }
}

impl<T: 'static + Copy> LocalKey<Cell<T>> {
    pub fn get(&'static self) -> T {
        self.with(|c| c.get())
    }

    pub fn set(&'static self, value: T) {
        self.with(|c| c.set(value));
    }

    pub fn replace(&'static self, value: T) -> T {
        self.with(|c| c.replace(value))
    }

    pub fn take(&'static self) -> T
    where
        T: Default,
    {
        self.with(|c| c.take())
    }
}
