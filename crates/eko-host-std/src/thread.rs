//! Thread identity, sleeping, yielding, and thread-local storage over `eko::thread`.

pub use eko::thread::{scope, Scope, ThreadId};

use core::any::Any;
use core::cell::{Cell, RefCell};
use core::fmt;
use core::num::NonZeroUsize;
use core::time::Duration;
use alloc_crate::boxed::Box;
use alloc_crate::string::String;
use alloc_crate::sync::Arc;
use eko::libc_lite as libc;

use crate::io;

pub type Result<T> = core::result::Result<T, Box<dyn Any + Send + 'static>>;

struct Parker {
    token: eko::thread::Mutex<bool>,
    cvar: eko::thread::Condvar,
}

impl Parker {
    fn new() -> Self {
        Self {
            token: eko::thread::Mutex::new(false),
            cvar: eko::thread::Condvar::new(),
        }
    }

    fn park(&self) {
        let mut guard = self.token.lock();
        while !*guard {
            guard = self.cvar.wait(guard);
        }
        *guard = false;
    }

    fn park_timeout(&self, dur: Duration) {
        let mut guard = self.token.lock();
        if *guard {
            *guard = false;
            return;
        }
        let (mut guard, _) = self.cvar.wait_timeout(guard, dur);
        *guard = false;
    }

    fn unpark(&self) {
        let mut guard = self.token.lock();
        *guard = true;
        drop(guard);
        self.cvar.notify_one();
    }
}

static CURRENT_THREAD: eko::thread::LocalKey<Thread> = eko::thread::LocalKey::new(|| Thread {
    id: eko::thread::current_id(),
    parker: Arc::new(Parker::new()),
});

pub struct JoinHandle<T> {
    inner: eko::thread::JoinHandle<T>,
    thread: Thread,
}

impl<T> JoinHandle<T> {
    pub fn is_finished(&self) -> bool {
        self.inner.is_finished()
    }

    pub fn thread(&self) -> &Thread {
        &self.thread
    }

    pub fn join(self) -> Result<T> {
        match self.inner.join() {
            Ok(val) => Ok(val),
            Err(err) => Err(Box::new(err)),
        }
    }
}

impl<T> fmt::Debug for JoinHandle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JoinHandle").finish_non_exhaustive()
    }
}

#[derive(Default)]
pub struct Builder {
    inner: eko::thread::Builder,
}

impl Builder {
    pub fn new() -> Builder {
        Builder { inner: eko::thread::Builder::new() }
    }

    pub fn name(self, name: String) -> Builder {
        Builder { inner: self.inner.name(name) }
    }

    pub fn stack_size(self, size: usize) -> Builder {
        Builder { inner: self.inner.stack_size(size) }
    }

    pub fn spawn<F, T>(self, f: F) -> io::Result<JoinHandle<T>>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let child_parker = Arc::new(Parker::new());
        let parker_for_child = Arc::clone(&child_parker);
        let id_pair = Arc::new((eko::thread::Mutex::new(None), eko::thread::Condvar::new()));
        let id_pair_child = Arc::clone(&id_pair);
        match self.inner.spawn(move || {
            let tid = CURRENT_THREAD.with_mut(|t| {
                t.id = eko::thread::current_id();
                t.parker = parker_for_child;
                t.id
            });
            {
                let (lock, cvar) = &*id_pair_child;
                let mut g = lock.lock();
                *g = Some(tid);
                drop(g);
                cvar.notify_one();
            }
            f()
        }) {
            Ok(inner) => {
                let (lock, cvar) = &*id_pair;
                let mut g = lock.lock();
                let child_id = loop {
                    if let Some(tid) = *g {
                        break tid;
                    }
                    g = cvar.wait(g);
                };
                drop(g);
                Ok(JoinHandle {
                    inner,
                    thread: Thread {
                        id: child_id,
                        parker: child_parker,
                    },
                })
            }
            Err(err) => Err(io::Error::from_raw_os_error(err.0)),
        }
    }
}

pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    Builder::new().spawn(f).expect("failed to spawn thread")
}

#[derive(Clone)]
pub struct Thread {
    id: ThreadId,
    parker: Arc<Parker>,
}

impl fmt::Debug for Thread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Thread").field("id", &self.id).finish()
    }
}

impl Thread {
    pub fn id(&self) -> ThreadId {
        self.id
    }

    pub fn name(&self) -> Option<&str> {
        None
    }

    pub fn unpark(&self) {
        self.parker.unpark();
    }
}

pub fn current() -> Thread {
    CURRENT_THREAD.with(|t| t.clone())
}

pub fn park() {
    CURRENT_THREAD.with(|t| t.parker.park());
}

pub fn park_timeout(dur: Duration) {
    CURRENT_THREAD.with(|t| t.parker.park_timeout(dur));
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

    pub fn try_with<F, R>(&'static self, f: F) -> core::result::Result<R, AccessError>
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
