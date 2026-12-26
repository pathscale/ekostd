use crate::alloc;
use core::alloc::Layout;
use core::mem;
use core::ptr::{self, NonNull};
use core::slice;

#[repr(C)]
pub struct Vec<T> {
    pointer: NonNull<T>,
    length: usize,
    capacity: usize,
    /// The vector owns its elements and drops them.
    _owns: core::marker::PhantomData<T>,
}

impl<T> Vec<T> {
    pub const fn new() -> Self {
        Self {
            pointer: NonNull::dangling(),
            length: 0,
            capacity: 0,
            _owns: core::marker::PhantomData,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        if mem::size_of::<T>() == 0 {
            return Self {
                pointer: NonNull::dangling(),
                length: 0,
                capacity: usize::MAX,
                _owns: core::marker::PhantomData,
            };
        }
        if capacity == 0 {
            return Self::new();
        }
        let layout = Layout::array::<T>(capacity).expect("capacity overflow");
        let raw = unsafe { alloc::alloc(layout) };
        if raw.is_null() {
            alloc::handle_alloc_error(layout);
        }
        Self {
            pointer: unsafe { NonNull::new_unchecked(raw.cast::<T>()) },
            length: 0,
            capacity,
            _owns: core::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.length
    }
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.length == 0
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const T {
        self.pointer.as_ptr()
    }
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        self.pointer.as_ptr()
    }

    #[inline(always)]
    pub const fn as_slice(&self) -> &[T] {
        unsafe { slice::from_raw_parts(self.as_ptr(), self.length) }
    }

    #[inline(always)]
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.as_mut_ptr(), self.length) }
    }

    #[inline(always)]
    pub unsafe fn set_len(&mut self, length: usize) {
        self.length = length;
    }

    #[inline(always)]
    pub unsafe fn from_raw_parts(pointer: *mut T, length: usize, capacity: usize) -> Self {
        Self {
            pointer: unsafe { NonNull::new_unchecked(pointer) },
            length,
            capacity,
            _owns: core::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub fn into_raw_parts(self) -> (*mut T, usize, usize) {
        let mut this = mem::ManuallyDrop::new(self);
        (this.as_mut_ptr(), this.length, this.capacity)
    }

    pub fn push(&mut self, value: T) {
        if self.length == self.capacity {
            self.reserve(1);
        }
        unsafe { self.pointer.as_ptr().add(self.length).write(value) };
        self.length += 1;
    }

    pub fn push_mut(&mut self, value: T) -> &mut T {
        self.push(value);
        unsafe { &mut *self.pointer.as_ptr().add(self.length - 1) }
    }

    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.length, "insertion index out of bounds");
        self.reserve(1);
        unsafe {
            let p = self.pointer.as_ptr().add(index);
            ptr::copy(p, p.add(1), self.length - index);
            p.write(value);
        }
        self.length += 1;
    }

    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.length, "removal index out of bounds");
        unsafe {
            let p = self.pointer.as_ptr().add(index);
            let value = p.read();
            ptr::copy(p.add(1), p, self.length - index - 1);
            self.length -= 1;
            value
        }
    }

    pub fn swap_remove(&mut self, index: usize) -> T {
        assert!(index < self.length, "swap_remove index out of bounds");
        unsafe {
            let p = self.pointer.as_ptr();
            let value = p.add(index).read();
            self.length -= 1;
            if index != self.length {
                p.add(index).write(p.add(self.length).read());
            }
            value
        }
    }

    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut keep: F) {
        let mut write = 0;
        for read in 0..self.length {
            unsafe {
                let p = self.pointer.as_ptr();
                if keep(&*p.add(read)) {
                    if read != write {
                        p.add(write).write(p.add(read).read());
                    }
                    write += 1;
                } else {
                    ptr::drop_in_place(p.add(read));
                }
            }
        }
        self.length = write;
    }

    pub fn retain_mut<F: FnMut(&mut T) -> bool>(&mut self, mut keep: F) {
        let mut write = 0;
        for read in 0..self.length {
            unsafe {
                let p = self.pointer.as_ptr();
                if keep(&mut *p.add(read)) {
                    if read != write {
                        p.add(write).write(p.add(read).read());
                    }
                    write += 1;
                } else {
                    ptr::drop_in_place(p.add(read));
                }
            }
        }
        self.length = write;
    }

    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        if self.length < 2 {
            return;
        }
        let mut write = 1;
        for read in 1..self.length {
            unsafe {
                let p = self.pointer.as_ptr();
                if *p.add(write - 1) == *p.add(read) {
                    ptr::drop_in_place(p.add(read));
                } else {
                    if read != write {
                        p.add(write).write(p.add(read).read());
                    }
                    write += 1;
                }
            }
        }
        self.length = write;
    }

    pub fn append(&mut self, other: &mut Self) {
        self.reserve(other.length);
        unsafe {
            ptr::copy_nonoverlapping(
                other.as_ptr(),
                self.pointer.as_ptr().add(self.length),
                other.length,
            );
            self.length += other.length;
            other.length = 0;
        }
    }

    pub fn split_off(&mut self, at: usize) -> Self {
        assert!(at <= self.length, "split index out of bounds");
        let count = self.length - at;
        let mut result = Self::with_capacity(count);
        unsafe {
            ptr::copy_nonoverlapping(self.pointer.as_ptr().add(at), result.pointer.as_ptr(), count);
            result.length = count;
            self.length = at;
        }
        result
    }

    pub fn resize(&mut self, new_len: usize, value: T)
    where
        T: Clone,
    {
        if new_len <= self.length {
            self.truncate(new_len);
            return;
        }
        let count = new_len - self.length;
        self.reserve(count);
        if !mem::needs_drop::<T>() {
            unsafe {
                let dst = self.pointer.as_ptr().add(self.length);
                let mut i = 0usize;
                while i + 1 < count {
                    ptr::write(dst.add(i), value.clone());
                    i += 1;
                }
                if count != 0 {
                    ptr::write(dst.add(count - 1), value);
                }
            }
            self.length = new_len;
            return;
        }
        for _ in 1..count {
            self.push(value.clone());
        }
        if count != 0 {
            self.push(value);
        }
    }

    pub fn resize_with<F: FnMut() -> T>(&mut self, new_len: usize, mut make: F) {
        if new_len <= self.length {
            self.truncate(new_len);
            return;
        }
        self.reserve(new_len - self.length);
        while self.length < new_len {
            self.push(make());
        }
    }

    pub fn from_elem(elem: T, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        // `vec![0u8; n]` and `vec![false; n]`: zeroed memory from the allocator, which hands
        // out fresh pages without touching them. A one-byte type has no padding, so its one
        // byte is its whole value and reading it is reading the element.
        if n != 0
            && mem::size_of::<T>() == 1
            && mem::align_of::<T>() == 1
            && !mem::needs_drop::<T>()
        {
            // SAFETY: `elem` is a live one-byte value with no padding.
            let zero = unsafe { *(&elem as *const T).cast::<u8>() } == 0;
            if zero {
                let layout = Layout::array::<T>(n).expect("capacity overflow");
                // SAFETY: the layout has a nonzero size.
                let raw = unsafe { alloc::alloc_zeroed(layout) };
                if raw.is_null() {
                    alloc::handle_alloc_error(layout);
                }
                // SAFETY: `raw` holds `n` zero bytes, each a valid `T` equal to `elem`, in an
                // allocation of exactly the layout a vector of capacity `n` frees.
                return unsafe { Vec::from_raw_parts(raw.cast::<T>(), n, n) };
            }
        }
        let mut result = Vec::with_capacity(n);
        if !mem::needs_drop::<T>() {
            unsafe {
                let dst: *mut T = result.pointer.as_ptr();
                let mut i = 0usize;
                while i + 1 < n {
                    ptr::write(dst.add(i), elem.clone());
                    i += 1;
                }
                if n != 0 {
                    ptr::write(dst.add(n - 1), elem);
                }
            }
            result.length = n;
            return result;
        }
        for _ in 1..n {
            result.push(elem.clone());
        }
        if n != 0 {
            result.push(elem);
        }
        result
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.length == 0 {
            return None;
        }
        self.length -= 1;
        Some(unsafe { self.pointer.as_ptr().add(self.length).read() })
    }

    pub fn clear(&mut self) {
        self.truncate(0);
    }

    pub fn truncate(&mut self, length: usize) {
        if length >= self.length {
            return;
        }
        if !mem::needs_drop::<T>() {
            self.length = length;
            return;
        }
        while self.length > length {
            self.length -= 1;
            unsafe { ptr::drop_in_place(self.pointer.as_ptr().add(self.length)) };
        }
    }

    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        self.reserve_inner(additional, false);
    }

    pub fn try_reserve_exact(
        &mut self,
        additional: usize,
    ) -> Result<(), crate::collections::TryReserveError> {
        let required = match self.length.checked_add(additional) {
            Some(required) => required,
            None => return Err(crate::collections::TryReserveError::capacity_overflow()),
        };
        if mem::size_of::<T>() != 0 && Layout::array::<T>(required).is_err() {
            return Err(crate::collections::TryReserveError::capacity_overflow());
        }
        self.reserve_exact(additional);
        Ok(())
    }

    #[inline]
    pub fn reserve_exact(&mut self, additional: usize) {
        self.reserve_inner(additional, true);
    }

    #[inline]
    fn reserve_inner(&mut self, additional: usize, exact: bool) {
        if additional <= self.capacity - self.length {
            return;
        }
        self.grow_amortized_or_exact(additional, exact);
    }

    #[inline(never)]
    #[cold]
    fn grow_amortized_or_exact(&mut self, additional: usize, exact: bool) {
        let elem_size = mem::size_of::<T>();
        if elem_size == 0 {
            let _ = self.length.checked_add(additional).expect("capacity overflow");
            self.capacity = usize::MAX;
            return;
        }
        let new_capacity = compute_grow_capacity(self.capacity, self.length, additional, exact);
        let raw = unsafe {
            realloc_grow_raw(
                self.pointer.as_ptr().cast::<u8>(),
                self.capacity,
                new_capacity,
                elem_size,
                mem::align_of::<T>(),
            )
        };
        self.pointer = unsafe { NonNull::new_unchecked(raw.cast::<T>()) };
        self.capacity = new_capacity;
    }

    pub fn extend_from_slice(&mut self, values: &[T])
    where
        T: Clone,
    {
        let count = values.len();
        if count == 0 {
            return;
        }
        self.reserve(count);
        if !mem::needs_drop::<T>() {
            unsafe {
                let src = values.as_ptr();
                let dst = self.pointer.as_ptr().add(self.length);
                let mut i = 0usize;
                while i < count {
                    ptr::write(dst.add(i), (*src.add(i)).clone());
                    i += 1;
                }
            }
            self.length += count;
            return;
        }
        let mut i = 0usize;
        while i < count {
            let value = unsafe { (*values.as_ptr().add(i)).clone() };
            unsafe {
                self.pointer.as_ptr().add(self.length).write(value);
            }
            self.length += 1;
            i += 1;
        }
    }

    pub fn shrink_to_fit(&mut self) {
        self.shrink_to(self.length);
    }

    pub fn into_boxed_slice(mut self) -> crate::boxed::Box<[T]> {
        self.shrink_to_fit();
        let this = mem::ManuallyDrop::new(self);
        let slice_ptr = ptr::slice_from_raw_parts_mut(this.pointer.as_ptr(), this.length);
        unsafe { crate::boxed::Box::from_raw(slice_ptr) }
    }
}

impl Vec<u8> {
    /// Fast contiguous byte copy used by `String` growth and slicing paths.
    #[inline]
    pub(crate) fn extend_from_byte_slice(&mut self, bytes: &[u8]) {
        let count = bytes.len();
        if count == 0 {
            return;
        }
        self.reserve(count);
        unsafe {
            ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.pointer.as_ptr().add(self.length),
                count,
            );
        }
        self.length += count;
    }
}

#[inline(never)]
#[cold]
fn compute_grow_capacity(
    old_capacity: usize,
    length: usize,
    additional: usize,
    exact: bool,
) -> usize {
    let required = length.checked_add(additional).expect("capacity overflow");
    if exact {
        required
    } else {
        let doubled = old_capacity.checked_mul(2).unwrap_or(required);
        core::cmp::max(required, doubled.max(4))
    }
}

// SAFETY: `pointer` and `old_capacity` must describe a live `Vec` allocation for `(elem_size, elem_align)`
// with `elem_size != 0` and `new_capacity > old_capacity`.
#[inline(never)]
#[cold]
unsafe fn realloc_grow_raw(
    pointer: *mut u8,
    old_capacity: usize,
    new_capacity: usize,
    elem_size: usize,
    elem_align: usize,
) -> *mut u8 {
    let new_size = elem_size.checked_mul(new_capacity).expect("capacity overflow");
    let new_layout = Layout::from_size_align(new_size, elem_align).expect("capacity overflow");
    let new_pointer = if old_capacity == 0 {
        unsafe { alloc::alloc(new_layout) }
    } else {
        let old_size = elem_size.checked_mul(old_capacity).expect("capacity overflow");
        let old_layout = Layout::from_size_align(old_size, elem_align).expect("capacity overflow");
        unsafe { alloc::realloc(pointer, old_layout, new_layout.size()) }
    };
    if new_pointer.is_null() {
        alloc::handle_alloc_error(new_layout);
    }
    new_pointer
}

impl<T> Default for Vec<T> {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: The elements are only dropped, never read; `_owns` tells the drop checker about that drop.
unsafe impl<#[may_dangle] T> Drop for Vec<T> {
    fn drop(&mut self) {
        self.clear();
        if mem::size_of::<T>() != 0 && self.capacity != 0 {
            let layout = Layout::array::<T>(self.capacity).unwrap();
            unsafe { alloc::dealloc(self.pointer.as_ptr().cast(), layout) };
        }
    }
}

impl<T> core::ops::Deref for Vec<T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> core::ops::DerefMut for Vec<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T: Clone> Clone for Vec<T> {
    fn clone(&self) -> Self {
        let mut result = Self::with_capacity(self.length);
        result.extend_from_slice(self.as_slice());
        result
    }
}

impl<T: core::fmt::Debug> core::fmt::Debug for Vec<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.as_slice().fmt(f)
    }
}

impl<T: PartialEq<U>, U> PartialEq<Vec<U>> for Vec<T> {
    fn eq(&self, other: &Vec<U>) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: PartialEq<U>, U> PartialEq<[U]> for Vec<T> {
    fn eq(&self, other: &[U]) -> bool {
        self.as_slice() == other
    }
}
impl<T: PartialEq<U>, U> PartialEq<&[U]> for Vec<T> {
    fn eq(&self, other: &&[U]) -> bool {
        self.as_slice() == *other
    }
}
impl<T: PartialEq<U>, U> PartialEq<&mut [U]> for Vec<T> {
    fn eq(&self, other: &&mut [U]) -> bool {
        self.as_slice() == &**other
    }
}
impl<T: PartialEq<U>, U, const N: usize> PartialEq<[U; N]> for Vec<T> {
    fn eq(&self, other: &[U; N]) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: PartialEq<U>, U, const N: usize> PartialEq<&[U; N]> for Vec<T> {
    fn eq(&self, other: &&[U; N]) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T: Eq> Eq for Vec<T> {}

impl<T> AsRef<[T]> for Vec<T> {
    #[inline(always)]
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> AsMut<[T]> for Vec<T> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
impl<T> core::borrow::Borrow<[T]> for Vec<T> {
    #[inline(always)]
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> core::borrow::BorrowMut<[T]> for Vec<T> {
    #[inline(always)]
    fn borrow_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}
impl<T, I> core::ops::Index<I> for Vec<T>
where
    I: core::slice::SliceIndex<[T]>,
{
    type Output = I::Output;
    #[inline(always)]
    fn index(&self, index: I) -> &Self::Output {
        &self.as_slice()[index]
    }
}
impl<T, I> core::ops::IndexMut<I> for Vec<T>
where
    I: core::slice::SliceIndex<[T]>,
{
    #[inline(always)]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.as_mut_slice()[index]
    }
}
impl<T: Clone> From<&[T]> for Vec<T> {
    fn from(values: &[T]) -> Self {
        let mut v = Self::with_capacity(values.len());
        v.extend_from_slice(values);
        v
    }
}
impl<T> From<crate::boxed::Box<[T]>> for Vec<T> {
    fn from(values: crate::boxed::Box<[T]>) -> Self {
        crate::boxed::Box::into_vec(values)
    }
}
impl<T> core::iter::FromIterator<T> for Vec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut v = Self::new();
        v.extend(iter);
        v
    }
}
impl<T> core::iter::Extend<T> for Vec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let iter = iter.into_iter();
        self.reserve(iter.size_hint().0);
        for item in iter {
            self.push(item);
        }
    }
}
impl<T> IntoIterator for Vec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        let back = self.length;
        IntoIter { vec: self, front: 0, back }
    }
}
impl<'a, T> IntoIterator for &'a Vec<T> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}
impl<'a, T> IntoIterator for &'a mut Vec<T> {
    type Item = &'a mut T;
    type IntoIter = core::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

#[repr(C)]
pub struct IntoIter<T> {
    vec: Vec<T>,
    front: usize,
    back: usize,
}
impl<T> IntoIter<T> {
    /// The elements not yet yielded.
    pub fn as_slice(&self) -> &[T] {
        unsafe {
            slice::from_raw_parts(self.vec.pointer.as_ptr().add(self.front), self.back - self.front)
        }
    }
}
impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.front == self.back {
            return None;
        }
        let i = self.front;
        self.front += 1;
        Some(unsafe { self.vec.pointer.as_ptr().add(i).read() })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.back - self.front;
        (n, Some(n))
    }
}
impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        Some(unsafe { self.vec.pointer.as_ptr().add(self.back).read() })
    }
}
impl<T> ExactSizeIterator for IntoIter<T> {}
// SAFETY: As for `Vec`: the remaining elements are only dropped.
unsafe impl<#[may_dangle] T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        unsafe {
            let p = self.vec.pointer.as_ptr();
            for i in self.front..self.back {
                ptr::drop_in_place(p.add(i));
            }
            self.vec.length = 0;
        }
    }
}

impl<T: core::hash::Hash> core::hash::Hash for Vec<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state)
    }
}

// SAFETY: A vector owns its elements; the pointer is not shared with anything else.
unsafe impl<T: Send> Send for Vec<T> {}
// SAFETY: Shared access to a vector is shared access to its elements.
unsafe impl<T: Sync> Sync for Vec<T> {}
impl<T> AsMut<Vec<T>> for Vec<T> {
    fn as_mut(&mut self) -> &mut Vec<T> {
        self
    }
}
impl<T> AsRef<Vec<T>> for Vec<T> {
    fn as_ref(&self) -> &Vec<T> {
        self
    }
}
impl<'a, T: Copy + 'a> core::iter::Extend<&'a T> for Vec<T> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        let iter = iter.into_iter();
        self.reserve(iter.size_hint().0);
        for item in iter {
            self.push(*item);
        }
    }
}

impl<T> Vec<T> {
    pub fn drain<R: core::ops::RangeBounds<usize>>(&mut self, range: R) -> Drain<'_, T> {
        let len = self.length;
        let start = match range.start_bound() {
            core::ops::Bound::Included(&n) => n,
            core::ops::Bound::Excluded(&n) => n + 1,
            core::ops::Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            core::ops::Bound::Included(&n) => n + 1,
            core::ops::Bound::Excluded(&n) => n,
            core::ops::Bound::Unbounded => len,
        };
        assert!(start <= end && end <= len);
        self.length = start;
        Drain { vec: self, idx: start, end, tail_start: end, tail_len: len - end }
    }
}

#[repr(C)]
pub struct Drain<'a, T: 'a> {
    vec: &'a mut Vec<T>,
    idx: usize,
    end: usize,
    tail_start: usize,
    tail_len: usize,
}

impl<T> Iterator for Drain<'_, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.idx >= self.end {
            return None;
        }
        let i = self.idx;
        self.idx += 1;
        Some(unsafe { (*self.vec).pointer.as_ptr().add(i).read() })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.idx;
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for Drain<'_, T> {
    fn next_back(&mut self) -> Option<T> {
        if self.idx >= self.end {
            return None;
        }
        self.end -= 1;
        Some(unsafe { (*self.vec).pointer.as_ptr().add(self.end).read() })
    }
}

impl<T> ExactSizeIterator for Drain<'_, T> {}

impl<T> Drop for Drain<'_, T> {
    fn drop(&mut self) {
        unsafe {
            let p = (*self.vec).pointer.as_ptr();
            while self.idx < self.end {
                ptr::drop_in_place(p.add(self.idx));
                self.idx += 1;
            }
            if self.tail_len > 0 {
                let dst = (*self.vec).length;
                if self.tail_start != dst {
                    ptr::copy(p.add(self.tail_start), p.add(dst), self.tail_len);
                }
                (*self.vec).length = dst + self.tail_len;
            }
        }
    }
}

impl<T> Vec<T> {
    /// The vector's elements as a slice that lives for `'a`; the allocation is never freed.
    pub fn leak<'a>(self) -> &'a mut [T]
    where
        T: 'a,
    {
        let mut this = mem::ManuallyDrop::new(self);
        unsafe { slice::from_raw_parts_mut(this.as_mut_ptr(), this.length) }
    }
}
impl<'a, T: Clone> From<crate::borrow::Cow<'a, [T]>> for Vec<T> {
    fn from(cow: crate::borrow::Cow<'a, [T]>) -> Vec<T> {
        cow.into_owned()
    }
}
impl<T, const N: usize> From<[T; N]> for Vec<T> {
    fn from(array: [T; N]) -> Vec<T> {
        let mut vec = Vec::with_capacity(N);
        let array = mem::ManuallyDrop::new(array);
        unsafe {
            ptr::copy_nonoverlapping(&*array as *const [T; N] as *const T, vec.as_mut_ptr(), N);
            vec.set_len(N);
        }
        vec
    }
}
impl<T, const N: usize> TryFrom<Vec<T>> for [T; N] {
    type Error = Vec<T>;
    fn try_from(mut vec: Vec<T>) -> Result<[T; N], Vec<T>> {
        if vec.length != N {
            return Err(vec);
        }
        // SAFETY: the vector holds exactly `N` initialized elements, whose ownership moves to the array.
        unsafe { vec.set_len(0) };
        Ok(unsafe { ptr::read(vec.as_ptr() as *const [T; N]) })
    }
}

impl<T> Vec<T> {
    pub fn try_reserve(
        &mut self,
        additional: usize,
    ) -> Result<(), crate::collections::TryReserveError> {
        match self.length.checked_add(additional) {
            Some(required) if mem::size_of::<T>() == 0 || Layout::array::<T>(required).is_ok() => {
                self.reserve(additional);
                Ok(())
            }
            _ => Err(crate::collections::TryReserveError::capacity_overflow()),
        }
    }
}
impl<T: PartialEq<U>, U> PartialEq<Vec<U>> for &[T] {
    fn eq(&self, other: &Vec<U>) -> bool {
        **self == other[..]
    }
}

impl<T: PartialOrd> PartialOrd for Vec<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        PartialOrd::partial_cmp(&**self, &**other)
    }
}
impl<T: Ord> Ord for Vec<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        Ord::cmp(&**self, &**other)
    }
}

impl<T> Vec<T> {
    /// Replaces `range` with `replace_with`; the removed elements come out of the returned iterator.
    /// The replacement happens at once, where `std` defers it until the iterator is dropped.
    pub fn splice<R: core::ops::RangeBounds<usize>, I: IntoIterator<Item = T>>(
        &mut self,
        range: R,
        replace_with: I,
    ) -> IntoIter<T> {
        let len = self.length;
        let start = match range.start_bound() {
            core::ops::Bound::Included(&n) => n,
            core::ops::Bound::Excluded(&n) => n + 1,
            core::ops::Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            core::ops::Bound::Included(&n) => n + 1,
            core::ops::Bound::Excluded(&n) => n,
            core::ops::Bound::Unbounded => len,
        };
        assert!(start <= end && end <= len);
        let mut tail = self.split_off(end);
        let removed = self.split_off(start);
        self.extend(replace_with);
        self.append(&mut tail);
        removed.into_iter()
    }

    pub fn dedup_by_key<K: PartialEq, F: FnMut(&mut T) -> K>(&mut self, mut key: F) {
        self.dedup_by(|a, b| key(a) == key(b))
    }

    pub fn dedup_by<F: FnMut(&mut T, &mut T) -> bool>(&mut self, mut same: F) {
        if self.length < 2 {
            return;
        }
        let mut write = 1;
        for read in 1..self.length {
            unsafe {
                let p = self.pointer.as_ptr();
                if same(&mut *p.add(read), &mut *p.add(write - 1)) {
                    ptr::drop_in_place(p.add(read));
                } else {
                    if read != write {
                        p.add(write).write(p.add(read).read());
                    }
                    write += 1;
                }
            }
        }
        self.length = write;
    }
}
impl<T: PartialEq<U>, U> PartialEq<Vec<U>> for [T] {
    fn eq(&self, other: &Vec<U>) -> bool {
        *self == other[..]
    }
}

/// The start and end of `range` inside a vector of `len` elements; panics when the range is inverted or past the end.
fn range_within<R: core::ops::RangeBounds<usize>>(range: &R, len: usize) -> (usize, usize) {
    let start = match range.start_bound() {
        core::ops::Bound::Included(&n) => n,
        core::ops::Bound::Excluded(&n) => n.checked_add(1).expect("range start overflow"),
        core::ops::Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        core::ops::Bound::Included(&n) => n.checked_add(1).expect("range end overflow"),
        core::ops::Bound::Excluded(&n) => n,
        core::ops::Bound::Unbounded => len,
    };
    assert!(start <= end, "range start is after its end");
    assert!(end <= len, "range end out of bounds");
    (start, end)
}

impl<T> Vec<T> {
    /// Appends clones of the elements in `src` to the end; panics when `src` is out of range.
    pub fn extend_from_within<R: core::ops::RangeBounds<usize>>(&mut self, src: R)
    where
        T: Clone,
    {
        let (start, end) = range_within(&src, self.length);
        let count = end - start;
        if count == 0 {
            return;
        }
        // The source is read after `reserve`, which can move the buffer.
        self.reserve(count);
        if !mem::needs_drop::<T>() {
            unsafe {
                let p = self.pointer.as_ptr();
                let dst = p.add(self.length);
                let mut i = 0usize;
                while i < count {
                    ptr::write(dst.add(i), (*p.add(start + i)).clone());
                    i += 1;
                }
            }
            self.length += count;
            return;
        }
        let mut i = start;
        while i < end {
            unsafe {
                let p = self.pointer.as_ptr();
                let value = (*p.add(i)).clone();
                p.add(self.length).write(value);
            }
            self.length += 1;
            i += 1;
        }
    }

    /// Lowers the capacity to `max(len, min_capacity)` when that is below the current one.
    pub fn shrink_to(&mut self, min_capacity: usize) {
        let target = core::cmp::max(self.length, min_capacity);
        if target >= self.capacity || mem::size_of::<T>() == 0 {
            return;
        }
        let old_layout = Layout::array::<T>(self.capacity).unwrap();
        if target == 0 {
            unsafe { alloc::dealloc(self.pointer.as_ptr().cast(), old_layout) };
            self.pointer = NonNull::dangling();
            self.capacity = 0;
        } else {
            let new_layout = Layout::array::<T>(target).unwrap();
            let raw = unsafe {
                alloc::realloc(self.pointer.as_ptr().cast(), old_layout, new_layout.size())
            };
            if raw.is_null() {
                alloc::handle_alloc_error(new_layout);
            }
            self.pointer = unsafe { NonNull::new_unchecked(raw.cast::<T>()) };
            self.capacity = target;
        }
    }

    /// The unused slots between the length and the capacity.
    pub fn spare_capacity_mut(&mut self) -> &mut [mem::MaybeUninit<T>] {
        unsafe {
            slice::from_raw_parts_mut(
                self.pointer.as_ptr().add(self.length).cast::<mem::MaybeUninit<T>>(),
                self.capacity - self.length,
            )
        }
    }

    /// Removes and yields, in order, the elements in `range` for which `filter` returns true.
    /// Elements not yielded stay in order; dropping the iterator early keeps the unvisited ones.
    pub fn extract_if<F, R>(&mut self, range: R, filter: F) -> ExtractIf<'_, T, F>
    where
        F: FnMut(&mut T) -> bool,
        R: core::ops::RangeBounds<usize>,
    {
        let old_len = self.length;
        let (start, end) = range_within(&range, old_len);
        // A leaked iterator then never exposes moved-out slots.
        self.length = start;
        ExtractIf { vec: self, idx: start, end, del: 0, old_len, filter }
    }

    /// Removes and returns the last element when `predicate` returns true for it.
    pub fn pop_if(&mut self, predicate: impl FnOnce(&mut T) -> bool) -> Option<T> {
        if self.length == 0 {
            return None;
        }
        let last = unsafe { &mut *self.pointer.as_ptr().add(self.length - 1) };
        if predicate(last) {
            self.pop()
        } else {
            None
        }
    }
}

/// The elements `Vec::extract_if` removes, taken out one by one as the iterator advances.
pub struct ExtractIf<'a, T, F> {
    vec: &'a mut Vec<T>,
    /// The next element to visit.
    idx: usize,
    /// The end of the range being filtered.
    end: usize,
    /// How many elements were taken out so far.
    del: usize,
    /// The vector's length before the call.
    old_len: usize,
    filter: F,
}

impl<T, F: FnMut(&mut T) -> bool> Iterator for ExtractIf<'_, T, F> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        while self.idx < self.end {
            let i = self.idx;
            let p = self.vec.pointer.as_ptr();
            let take = (self.filter)(unsafe { &mut *p.add(i) });
            self.idx += 1;
            if take {
                self.del += 1;
                return Some(unsafe { p.add(i).read() });
            }
            if self.del > 0 {
                unsafe { ptr::copy_nonoverlapping(p.add(i), p.add(i - self.del), 1) };
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.end - self.idx))
    }
}

impl<T, F> Drop for ExtractIf<'_, T, F> {
    fn drop(&mut self) {
        unsafe {
            let p = self.vec.pointer.as_ptr();
            if self.del > 0 && self.idx < self.old_len {
                ptr::copy(p.add(self.idx), p.add(self.idx - self.del), self.old_len - self.idx);
            }
        }
        self.vec.length = self.old_len - self.del;
    }
}

impl<T, const N: usize> Vec<[T; N]> {
    /// The arrays' elements one after another, in the same allocation.
    pub fn into_flattened(self) -> Vec<T> {
        let this = mem::ManuallyDrop::new(self);
        let length = this.length.checked_mul(N).expect("vec len overflow");
        let capacity = if mem::size_of::<T>() == 0 { usize::MAX } else { this.capacity * N };
        unsafe { Vec::from_raw_parts(this.pointer.as_ptr().cast::<T>(), length, capacity) }
    }
}

impl<T> IntoIter<T> {
    /// The elements not yet yielded, writable.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe {
            slice::from_raw_parts_mut(
                self.vec.pointer.as_ptr().add(self.front),
                self.back - self.front,
            )
        }
    }
}
impl<T: Clone> Clone for IntoIter<T> {
    /// An iterator over clones of the elements not yet yielded.
    fn clone(&self) -> Self {
        let mut vec = Vec::with_capacity(self.back - self.front);
        vec.extend_from_slice(self.as_slice());
        vec.into_iter()
    }
}
impl<T: core::fmt::Debug> core::fmt::Debug for IntoIter<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("IntoIter").field(&self.as_slice()).finish()
    }
}
impl<T> core::iter::FusedIterator for IntoIter<T> {}
impl<T> Default for IntoIter<T> {
    fn default() -> Self {
        Vec::new().into_iter()
    }
}

impl<T: Clone> From<&mut [T]> for Vec<T> {
    fn from(values: &mut [T]) -> Self {
        let mut v = Self::with_capacity(values.len());
        v.extend_from_slice(values);
        v
    }
}
impl<T: Clone, const N: usize> From<&[T; N]> for Vec<T> {
    fn from(values: &[T; N]) -> Self {
        let mut v = Self::with_capacity(N);
        v.extend_from_slice(values);
        v
    }
}
impl<T: Clone, const N: usize> From<&mut [T; N]> for Vec<T> {
    fn from(values: &mut [T; N]) -> Self {
        let mut v = Self::with_capacity(N);
        v.extend_from_slice(values);
        v
    }
}
