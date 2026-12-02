//! Shared native surface types for sc++, Ro, Rython and Rortran.
//!
//! This module inherits the crate's no_std attribute. Static channels need only core;
//! reactive storage and the owned collection aliases use alloc.

pub use alloc::{boxed::Box, vec::Vec};
pub use core::{option::Option, result::Result};
use core::{
    any::Any,
    cell::{Cell, UnsafeCell},
    future::Future,
    marker::PhantomData,
    mem::MaybeUninit,
    pin::Pin,
    sync::atomic::{AtomicUsize, Ordering},
    task::{Context, Poll},
};

/// Shared ownership for surface languages. Assignment moves the handle;
/// a second owner requires an explicit clone. The payload is shared-only.
pub struct Arc<T: Send + Sync> {
    inner: alloc::sync::Arc<T>,
}

impl<T: Send + Sync> Arc<T> {
    pub fn new(value: T) -> Self {
        Self { inner: alloc::sync::Arc::new(value) }
    }

    pub fn get(&self) -> T where T: Copy {
        *core::ops::Deref::deref(self)
    }

    pub fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl<T: Send + Sync> core::ops::Deref for Arc<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inner
    }
}

/// Move-only awaitable handle to a spawned task.
///
/// The runtime supplies its existing join handle via `from_handle`.
/// The boxed handle avoids a dependency on the scheduler (which depends
/// on this crate). Awaiting preserves the runtime cancellation result:
/// Some(output) on completion, None on cancellation.
#[must_use]
pub struct Task<T: Send + 'static> {
    inner: Pin<Box<dyn Future<Output = Option<T>> + Send + 'static>>,
}

impl<T: Send + 'static> Task<T> {
    /// Wrap a runtime join handle, such as the one returned by nagoya spawn.
    /// This allocates storage for the handle; it does not spawn another task.
    pub fn from_handle(handle: impl Future<Output = Option<T>> + Send + 'static) -> Self {
        Self { inner: Box::pin(handle) }
    }
}

impl<T: Send + 'static> Future for Task<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        self.get_mut().inner.as_mut().poll(context)
    }
}

pub type Slice<'a, T> = &'a [T];
pub type MutSlice<'a, T> = &'a mut [T];
pub type Array<T, const N: usize> = [T; N];

/// A fixed-capacity, allocation-free single-producer single-consumer queue.
/// All N slots are usable. Cursors range over two laps to distinguish full from empty.
pub struct StaticRing<T, const N: usize> {
    slots: [UnsafeCell<MaybeUninit<T>>; N],
    head: AtomicUsize,
    tail: AtomicUsize,
}

// Each slot is owned by precisely one endpoint at a time. Release/Acquire
// transfers ownership, including the initialized value, between endpoints.
unsafe impl<T: Send, const N: usize> Sync for StaticRing<T, N> {}

impl<T, const N: usize> StaticRing<T, N> {
    pub const fn new() -> Self {
        assert!(N > 0 && N <= usize::MAX / 2);
        Self {
            slots: [const { UnsafeCell::new(MaybeUninit::uninit()) }; N],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    #[allow(non_snake_case)]
    pub fn Split(&mut self) -> (Producer<'_, T>, Consumer<'_, T>) { self.split() }

    /// Borrow the storage exclusively for the lifetime of both endpoints.
    /// Pending messages survive a subsequent split.
    pub fn split(&mut self) -> (Producer<'_, T>, Consumer<'_, T>) {
        let ring = RingRef {
            slots: &self.slots,
            head: &self.head,
            tail: &self.tail,
        };
        (
            Producer { ring: RingRef { ..ring }, affine: PhantomData },
            Consumer { ring, affine: PhantomData },
        )
    }
}

impl<T, const N: usize> Default for StaticRing<T, N> {
    fn default() -> Self { Self::new() }
}

fn advance(cursor: usize, capacity: usize) -> usize {
    if cursor + 1 == capacity * 2 { 0 } else { cursor + 1 }
}

impl<T, const N: usize> Drop for StaticRing<T, N> {
    fn drop(&mut self) {
        let mut head = *self.head.get_mut();
        let tail = *self.tail.get_mut();
        while head != tail {
            // Exclusive access and the published cursor delimit initialized slots.
            unsafe { self.slots[head % N].get_mut().assume_init_drop() };
            head = advance(head, N);
        }
    }
}

struct RingRef<'a, T> {
    slots: &'a [UnsafeCell<MaybeUninit<T>>],
    head: &'a AtomicUsize,
    tail: &'a AtomicUsize,
}

// RingRef is private and only used in the two affine endpoints.
unsafe impl<T: Send> Send for RingRef<'_, T> {}

/// The unique sending endpoint. Neither Clone nor Sync.
pub struct Producer<'a, T> {
    ring: RingRef<'a, T>,
    affine: PhantomData<Cell<()>>,
}

/// The unique receiving endpoint. Neither Clone nor Sync.
pub struct Consumer<'a, T> {
    ring: RingRef<'a, T>,
    affine: PhantomData<Cell<()>>,
}

impl<T> Producer<'_, T> {
    #[allow(non_snake_case)]
    pub fn GrantOne(&mut self) -> Option<GrantMut<'_, T>> { self.grant() }

    /// Reserve a slot without publishing it. Returns None immediately if full.
    pub fn grant(&mut self) -> Option<GrantMut<'_, T>> {
        let n = self.ring.slots.len();
        let tail = self.ring.tail.load(Ordering::Relaxed);
        let head = self.ring.head.load(Ordering::Acquire);
        if tail == if head < n { head + n } else { head - n } {
            return None;
        }
        // The consumer has released this slot, and the unique producer owns it.
        Some(GrantMut {
            slot: unsafe { &mut *self.ring.slots[tail % n].get() },
            tail: self.ring.tail,
            next: advance(tail, n),
            initialized: false,
        })
    }

    pub fn try_send(&mut self, value: T) -> Result<(), T> {
        match self.grant() {
            Some(mut slot) => {
                slot.write(value);
                slot.commit();
                Ok(())
            }
            None => Err(value),
        }
    }
}

impl<T> Consumer<'_, T> {
    #[allow(non_snake_case)]
    pub fn Pop(&mut self) -> Option<T> { self.try_recv() }

    /// Receive one published item, or return immediately if empty.
    pub fn try_recv(&mut self) -> Option<T> {
        let head = self.ring.head.load(Ordering::Relaxed);
        let tail = self.ring.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let n = self.ring.slots.len();
        // The producer published an initialized item and cannot reuse it yet.
        let value = unsafe { (*self.ring.slots[head % n].get()).assume_init_read() };
        self.ring.head.store(advance(head, n), Ordering::Release);
        Some(value)
    }
}

/// Exclusive unpublished access to one ring slot. Dropping cancels the grant.
#[must_use]
pub struct GrantMut<'a, T> {
    slot: &'a mut MaybeUninit<T>,
    tail: &'a AtomicUsize,
    next: usize,
    initialized: bool,
}

impl<T> GrantMut<'_, T> {
    #[allow(non_snake_case)]
    pub fn Write(&mut self, value: T) -> &mut T { self.write(value) }

    /// Initialize the slot (or replace its unpublished value).
    pub fn write(&mut self, value: T) -> &mut T {
        if self.initialized {
            self.initialized = false;
            unsafe { self.slot.assume_init_drop() };
        }
        let value = self.slot.write(value);
        self.initialized = true;
        value
    }

    /// Access the initialized value in place.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        if self.initialized {
            Some(unsafe { self.slot.assume_init_mut() })
        } else {
            None
        }
    }

    /// Access storage for direct in-place construction.
    /// # Safety
    /// The caller must not invalidate an already initialized value, and must
    /// call assume_initialized after successfully initializing a vacant slot.
    pub unsafe fn as_mut_ptr(&mut self) -> *mut T {
        self.slot.as_mut_ptr()
    }

    /// # Safety
    /// The slot must contain a valid, fully initialized T.
    pub unsafe fn assume_initialized(&mut self) {
        self.initialized = true;
    }

    #[allow(non_snake_case)]
    pub fn Commit(self) { self.commit() }

    /// Publish the initialized value. An empty grant is an error.
    pub fn commit(mut self) {
        assert!(self.initialized, "cannot commit an uninitialized slot");
        self.initialized = false;
        self.tail.store(self.next, Ordering::Release);
    }
}

impl<T> Drop for GrantMut<'_, T> {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { self.slot.assume_init_drop() };
        }
    }
}

/// A typed, eight-byte generational handle. Handles do not own their values.
#[repr(C)]
pub struct SignalId<T> {
    slot: u32,
    generation: u32,
    marker: PhantomData<fn() -> T>,
}

/// A typed, eight-byte handle to a revision-stamped memo table entry.
#[repr(C)]
pub struct MemoId<T> {
    slot: u32,
    generation: u32,
    marker: PhantomData<fn() -> T>,
}

macro_rules! copy_handle {
    ($name:ident) => {
        impl<T> Copy for $name<T> {}
        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self { *self }
        }
        impl<T> PartialEq for $name<T> {
            fn eq(&self, other: &Self) -> bool {
                self.slot == other.slot && self.generation == other.generation
            }
        }
        impl<T> Eq for $name<T> {}
    };
}
copy_handle!(SignalId);
copy_handle!(MemoId);
pub type Signal<T> = SignalId<T>;
pub type Memo<T> = MemoId<T>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Signal, Memo }

struct Entry {
    generation: u32,
    kind: Kind,
    value: Option<Box<dyn Any>>,
    revision: u64,
}

/// Owner of typed reactive cells, with conservative global memo invalidation.
/// Handles are local to the graph that created them. Reads share the graph;
/// mutations and memo refreshes require exclusive access.
pub struct ReactiveGraph {
    entries: Vec<Entry>,
    free: Vec<u32>,
    revision: u64,
}

impl ReactiveGraph {
    pub const fn new() -> Self {
        Self { entries: Vec::new(), free: Vec::new(), revision: 0 }
    }

    pub fn revision(&self) -> u64 { self.revision }

    fn bump(&mut self) {
        self.revision = self.revision.checked_add(1).expect("revision exhausted");
    }

    fn insert<T: 'static>(&mut self, kind: Kind, value: T) -> (u32, u32) {
        let value = Some(Box::new(value) as Box<dyn Any>);
        if let Some(slot) = self.free.pop() {
            let entry = &mut self.entries[slot as usize];
            entry.kind = kind;
            entry.value = value;
            entry.revision = self.revision;
            (slot, entry.generation)
        } else {
            let slot = u32::try_from(self.entries.len()).expect("arena exhausted");
            self.entries.push(Entry { generation: 0, kind, value, revision: self.revision });
            (slot, 0)
        }
    }

    fn entry(&self, slot: u32, generation: u32, kind: Kind) -> Option<&Entry> {
        let entry = self.entries.get(slot as usize)?;
        (entry.generation == generation && entry.kind == kind && entry.value.is_some())
            .then_some(entry)
    }

    pub fn signal<T: 'static>(&mut self, value: T) -> SignalId<T> {
        let (slot, generation) = self.insert(Kind::Signal, value);
        SignalId { slot, generation, marker: PhantomData }
    }

    pub fn get<T: 'static>(&self, id: SignalId<T>) -> Option<&T> {
        self.entry(id.slot, id.generation, Kind::Signal)?.value.as_ref()?.downcast_ref()
    }

    pub fn set<T: 'static>(&mut self, id: SignalId<T>, value: T) -> Result<(), T> {
        if self.get(id).is_none() { return Err(value); }
        self.bump();
        let entry = &mut self.entries[id.slot as usize];
        let old = entry.value.replace(Box::new(value));
        entry.revision = self.revision;
        drop(old);
        Ok(())
    }

    pub fn signal_revision<T: 'static>(&self, id: SignalId<T>) -> Option<u64> {
        self.get(id)?;
        Some(self.entries[id.slot as usize].revision)
    }

    pub fn memo<T: 'static>(&mut self, compute: impl FnOnce(&Self) -> T) -> MemoId<T> {
        let value = compute(self);
        let (slot, generation) = self.insert(Kind::Memo, value);
        MemoId { slot, generation, marker: PhantomData }
    }

    /// Return the cached result only when it is current.
    pub fn get_memo<T: 'static>(&self, id: MemoId<T>) -> Option<&T> {
        let entry = self.entry(id.slot, id.generation, Kind::Memo)?;
        if entry.revision != self.revision { return None; }
        entry.value.as_ref()?.downcast_ref()
    }

    /// Recompute a stale memo on demand. Invalid handles return None.
    pub fn query<T: 'static>(&mut self, id: MemoId<T>, compute: impl FnOnce(&Self) -> T) -> Option<&T> {
        let entry = self.entry(id.slot, id.generation, Kind::Memo)?;
        entry.value.as_ref()?.downcast_ref::<T>()?;
        if entry.revision != self.revision {
            let value = compute(self);
            let entry = &mut self.entries[id.slot as usize];
            let old = entry.value.replace(Box::new(value));
            entry.revision = self.revision;
            drop(old);
        }
        self.get_memo(id)
    }

    fn remove<T: 'static>(&mut self, slot: u32, generation: u32, kind: Kind) -> Option<T> {
        self.entry(slot, generation, kind)?.value.as_ref()?.downcast_ref::<T>()?;
        self.bump();
        let entry = &mut self.entries[slot as usize];
        let value = entry.value.take()?.downcast::<T>().ok()?;
        // Retire the slot instead of wrapping and reviving stale handles.
        if let Some(next) = entry.generation.checked_add(1) {
            entry.generation = next;
            self.free.push(slot);
        }
        Some(*value)
    }

    pub fn remove_signal<T: 'static>(&mut self, id: SignalId<T>) -> Option<T> {
        self.remove(id.slot, id.generation, Kind::Signal)
    }

    pub fn remove_memo<T: 'static>(&mut self, id: MemoId<T>) -> Option<T> {
        self.remove(id.slot, id.generation, Kind::Memo)
    }
}

impl Default for ReactiveGraph {
    fn default() -> Self { Self::new() }
}

fn offset(ext0: usize, ext1: usize, i: usize, j: usize) -> Option<usize> {
    if i == 0 || j == 0 || i > ext0 || j > ext1 { return None; }
    (j - 1).checked_mul(ext0)?.checked_add(i - 1)
}

/// Borrowed contiguous rank-two column-major array, with one-based indexing.
#[repr(C)]
pub struct RortranArray2<'a, T> {
    ptr: *const T,
    ext0: usize,
    ext1: usize,
    marker: PhantomData<&'a T>,
}

impl<'a, T> RortranArray2<'a, T> {
    pub fn new(data: &'a [T], ext0: usize, ext1: usize) -> Option<Self> {
        if ext0.checked_mul(ext1)? != data.len() { return None; }
        Some(Self { ptr: data.as_ptr(), ext0, ext1, marker: PhantomData })
    }

    pub fn extents(&self) -> (usize, usize) { (self.ext0, self.ext1) }

    pub fn at(&self, i: usize, j: usize) -> Option<&'a T> {
        let index = offset(self.ext0, self.ext1, i, j)?;
        Some(unsafe { &*self.ptr.add(index) })
    }
}

impl<T> Copy for RortranArray2<'_, T> {}
impl<T> Clone for RortranArray2<'_, T> {
    fn clone(&self) -> Self { *self }
}
unsafe impl<T: Sync> Send for RortranArray2<'_, T> {}
unsafe impl<T: Sync> Sync for RortranArray2<'_, T> {}

/// Exclusive rank-two column-major view. Not Copy or Clone.
#[repr(C)]
pub struct RortranArray2Mut<'a, T> {
    ptr: *mut T,
    ext0: usize,
    ext1: usize,
    marker: PhantomData<&'a mut T>,
}

impl<'a, T> RortranArray2Mut<'a, T> {
    pub fn new(data: &'a mut [T], ext0: usize, ext1: usize) -> Option<Self> {
        if ext0.checked_mul(ext1)? != data.len() { return None; }
        Some(Self { ptr: data.as_mut_ptr(), ext0, ext1, marker: PhantomData })
    }

    pub fn extents(&self) -> (usize, usize) { (self.ext0, self.ext1) }

    pub fn at(&self, i: usize, j: usize) -> Option<&T> {
        let index = offset(self.ext0, self.ext1, i, j)?;
        Some(unsafe { &*self.ptr.add(index) })
    }

    pub fn at_mut(&mut self, i: usize, j: usize) -> Option<&mut T> {
        let index = offset(self.ext0, self.ext1, i, j)?;
        Some(unsafe { &mut *self.ptr.add(index) })
    }
}

unsafe impl<T: Send> Send for RortranArray2Mut<'_, T> {}
unsafe impl<T: Sync> Sync for RortranArray2Mut<'_, T> {}

/// Native prelude for Ro.
pub mod ro_core {
    pub use super::{
        Arc, Array, Box, Consumer, GrantMut, Memo, MemoId, MutSlice, Option, Producer,
        ReactiveGraph, Result, Signal, SignalId, Slice, StaticRing, Task, Vec,
    };

    /// Construct a ring with the capacity supplied as a native const argument.
    #[allow(non_snake_case)]
    pub const fn NewStaticRing<T, const N: usize>() -> StaticRing<T, N> {
        StaticRing::new()
    }
}

/// Native prelude for Rortran.
pub mod rortran_core {
    pub use super::{
        Arc, Array, Box, Consumer, GrantMut, Memo, MemoId, MutSlice, Option, Producer,
        ReactiveGraph, Result, RortranArray2, RortranArray2Mut, Signal, SignalId, Slice,
        StaticRing, Task, Vec,
    };
}

/// Native prelude for Rython.
pub mod rython_core {
    pub use super::{
        Arc, Array, Box, Consumer, GrantMut, Memo, MemoId, MutSlice, Option, Producer,
        ReactiveGraph, Result, Signal, SignalId, Slice, StaticRing, Task, Vec,
    };
}

/// Native prelude for sc++.
pub mod sc_core {
    pub use super::{
        Arc, Array, Box, Consumer, GrantMut, Memo, MemoId, MutSlice, Option, Producer,
        ReactiveGraph, Result, Signal, SignalId, Slice, StaticRing, Task, Vec,
    };

    pub fn par_for<F: FnMut(i32)>(start: i32, end: i32, mut body: F) {
        let mut i = start;
        while i < end {
            body(i);
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_wrap_and_cancel() {
        let mut ring = StaticRing::<u32, 3>::new();
        let (mut tx, mut rx) = ring.split();
        for _ in 0..10 {
            let mut slot = tx.grant().unwrap();
            slot.write(99);
            drop(slot);
            assert_eq!(rx.try_recv(), None);
            for n in 0..3 {
                assert_eq!(tx.try_send(n), Ok(()));
            }
            assert_eq!(tx.try_send(3), Err(3));
            for n in 0..3 {
                assert_eq!(rx.try_recv(), Some(n));
            }
            assert_eq!(rx.try_recv(), None);
        }
    }

    #[test]
    fn ring_drops_pending_and_cancelled_values() {
        struct Count<'a>(&'a Cell<usize>);
        impl Drop for Count<'_> {
            fn drop(&mut self) { self.0.set(self.0.get() + 1); }
        }
        let count = Cell::new(0);
        {
            let mut ring = StaticRing::<Count<'_>, 1>::new();
            {
                let (mut tx, mut rx) = ring.split();
                let mut grant = tx.grant().unwrap();
                grant.write(Count(&count));
                drop(grant);
                assert_eq!(count.get(), 1);
                assert!(tx.try_send(Count(&count)).is_ok());
                drop(rx.try_recv());
                assert_eq!(count.get(), 2);
                assert!(tx.try_send(Count(&count)).is_ok());
            }
        }
        assert_eq!(count.get(), 3);
    }

    #[test]
    fn revisions_and_generations() {
        assert_eq!(core::mem::size_of::<SignalId<Box<u32>>>(), 8);
        assert_eq!(core::mem::size_of::<MemoId<Box<u32>>>(), 8);
        let mut graph = ReactiveGraph::new();
        let signal = graph.signal(3u32);
        let memo = graph.memo(|g| *g.get(signal).unwrap() * 2);
        assert_eq!(graph.get_memo(memo), Some(&6));
        graph.set(signal, 4).unwrap();
        assert_eq!(graph.get_memo(memo), None);
        assert_eq!(graph.query(memo, |g| *g.get(signal).unwrap() * 2), Some(&8));
        assert_eq!(graph.query(memo, |_| panic!("current memo")), Some(&8));
        assert_eq!(graph.remove_signal(signal), Some(4));
        let new_signal = graph.signal(5u32);
        assert_eq!(graph.get(signal), None);
        assert_eq!(graph.get(new_signal), Some(&5));
    }

    #[test]
    fn column_major_views() {
        let mut data = [1, 2, 3, 4, 5, 6];
        let mut view = RortranArray2Mut::new(&mut data, 2, 3).unwrap();
        assert_eq!(view.at(1, 2), Some(&3));
        assert_eq!(view.at(0, 1), None);
        assert_eq!(view.at(2, 4), None);
        *view.at_mut(2, 3).unwrap() = 42;
        let view = RortranArray2::new(&data, 2, 3).unwrap();
        assert_eq!(view.at(2, 3), Some(&42));
        assert!(RortranArray2::new(&data, usize::MAX, 2).is_none());
    }
}
