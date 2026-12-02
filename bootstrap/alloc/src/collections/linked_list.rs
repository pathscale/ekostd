//! A doubly linked list with individually allocated nodes.

use crate::alloc::{alloc, dealloc, Layout};
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::iter::{FromIterator, FusedIterator};
use core::marker::PhantomData;
use core::mem;
use core::ptr::NonNull;

type Link<T> = Option<NonNull<Node<T>>>;

struct Node<T> {
    next: Link<T>,
    prev: Link<T>,
    element: T,
}

impl<T> Node<T> {
    fn allocate(self) -> NonNull<Self> {
        // SAFETY: alloc returns storage for this layout or handles failure.
        unsafe {
            let raw = alloc(Layout::new::<Self>()).cast::<Self>();
            raw.write(self);
            NonNull::new_unchecked(raw)
        }
    }

    // SAFETY: The caller must own the detached node and its allocation.
    unsafe fn take_element(node: NonNull<Self>) -> T {
        unsafe {
            let Node { element, .. } = node.as_ptr().read();
            dealloc(node.as_ptr().cast::<u8>(), Layout::new::<Self>());
            element
        }
    }
}

/// An owning doubly linked list with constant-time operations at both ends.
///
/// Every node is owned by exactly one list, and the links in either direction
/// are reciprocal. An empty list has no head or tail. The first node has no
/// predecessor and the last has no successor.
pub struct LinkedList<T> {
    head: Link<T>,
    tail: Link<T>,
    len: usize,
    marker: PhantomData<Node<T>>,
}

/// A shared iterator over a linked list.
pub struct Iter<'a, T> {
    head: Link<T>,
    tail: Link<T>,
    remaining: usize,
    marker: PhantomData<&'a T>,
}

/// An exclusive iterator over a linked list.
pub struct IterMut<'a, T> {
    head: Link<T>,
    tail: Link<T>,
    remaining: usize,
    marker: PhantomData<&'a mut T>,
}

/// An iterator that owns and consumes a linked list.
pub struct IntoIter<T> {
    list: LinkedList<T>,
}

// SAFETY: The list owns its nodes exclusively. Shared access only exposes
// shared references to elements, while mutation requires exclusive access.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// SAFETY: The iterators borrow the elements as indicated by their markers.
// Exclusive iteration yields each element at most once.
unsafe impl<T: Sync> Send for Iter<'_, T> {}
unsafe impl<T: Sync> Sync for Iter<'_, T> {}
unsafe impl<T: Send> Send for IterMut<'_, T> {}
unsafe impl<T: Sync> Sync for IterMut<'_, T> {}

impl<T> LinkedList<T> {
    pub const fn new() -> Self {
        Self { head: None, tail: None, len: 0, marker: PhantomData }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        // Leave the original list empty even if an element destructor panics.
        drop(mem::take(self));
    }

    pub fn push_front(&mut self, element: T) {
        let node = Node { next: self.head, prev: None, element }.allocate();
        // SAFETY: All existing nodes belong to this exclusively borrowed list.
        unsafe {
            if let Some(head) = self.head {
                (*head.as_ptr()).prev = Some(node);
            } else {
                self.tail = Some(node);
            }
        }
        self.head = Some(node);
        self.len += 1;
    }

    pub fn push_back(&mut self, element: T) {
        let node = Node { next: None, prev: self.tail, element }.allocate();
        // SAFETY: All existing nodes belong to this exclusively borrowed list.
        unsafe {
            if let Some(tail) = self.tail {
                (*tail.as_ptr()).next = Some(node);
            } else {
                self.head = Some(node);
            }
        }
        self.tail = Some(node);
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let head = self.head?;
        // SAFETY: Detach the owned node before releasing its allocation.
        unsafe {
            self.head = (*head.as_ptr()).next;
            if let Some(next) = self.head {
                (*next.as_ptr()).prev = None;
            } else {
                self.tail = None;
            }
            self.len -= 1;
            Some(Node::take_element(head))
        }
    }

    pub fn pop_back(&mut self) -> Option<T> {
        let tail = self.tail?;
        // SAFETY: Detach the owned node before releasing its allocation.
        unsafe {
            self.tail = (*tail.as_ptr()).prev;
            if let Some(prev) = self.tail {
                (*prev.as_ptr()).next = None;
            } else {
                self.head = None;
            }
            self.len -= 1;
            Some(Node::take_element(tail))
        }
    }

    pub fn front(&self) -> Option<&T> {
        // SAFETY: The shared borrow keeps the head alive and immutable.
        self.head.map(|node| unsafe { &(*node.as_ptr()).element })
    }

    pub fn front_mut(&mut self) -> Option<&mut T> {
        // SAFETY: The exclusive borrow guarantees unique access to the head.
        self.head.map(|node| unsafe { &mut (*node.as_ptr()).element })
    }

    pub fn back(&self) -> Option<&T> {
        // SAFETY: The shared borrow keeps the tail alive and immutable.
        self.tail.map(|node| unsafe { &(*node.as_ptr()).element })
    }

    pub fn back_mut(&mut self) -> Option<&mut T> {
        // SAFETY: The exclusive borrow guarantees unique access to the tail.
        self.tail.map(|node| unsafe { &mut (*node.as_ptr()).element })
    }

    /// Moves all elements from `other` to the back of this list in O(1).
    pub fn append(&mut self, other: &mut Self) {
        if other.is_empty() {
            return;
        }
        if self.is_empty() {
            *self = mem::take(other);
            return;
        }

        // SAFETY: Both lists are nonempty, disjoint and exclusively borrowed.
        unsafe {
            (*self.tail.unwrap().as_ptr()).next = other.head;
            (*other.head.unwrap().as_ptr()).prev = self.tail;
        }
        self.tail = other.tail.take();
        self.len += other.len;
        other.head = None;
        other.len = 0;
    }

    /// Splits the list at `at`, returning the suffix.
    ///
    /// Panics if `at` exceeds the length. Traverses from the nearer end.
    pub fn split_off(&mut self, at: usize) -> Self {
        assert!(at <= self.len, "split index out of bounds");
        if at == 0 {
            return mem::take(self);
        }
        if at == self.len {
            return Self::new();
        }

        // SAFETY: The split is strictly inside the list. Both resulting lists
        // are nonempty. Walk only existing links, then sever the boundary.
        unsafe {
            let right = if at <= self.len - at {
                let mut node = self.head.unwrap();
                for _ in 0..at {
                    node = (*node.as_ptr()).next.unwrap();
                }
                node
            } else {
                let mut node = self.tail.unwrap();
                for _ in 0..(self.len - at - 1) {
                    node = (*node.as_ptr()).prev.unwrap();
                }
                node
            };
            let left = (*right.as_ptr()).prev.unwrap();
            (*left.as_ptr()).next = None;
            (*right.as_ptr()).prev = None;

            let suffix = Self {
                head: Some(right),
                tail: self.tail,
                len: self.len - at,
                marker: PhantomData,
            };
            self.tail = Some(left);
            self.len = at;
            suffix
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            head: self.head,
            tail: self.tail,
            remaining: self.len,
            marker: PhantomData,
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            head: self.head,
            tail: self.tail,
            remaining: self.len,
            marker: PhantomData,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Drain iteratively, including the remainder if a destructor unwinds.
        struct DropGuard<'a, T>(&'a mut LinkedList<T>);

        impl<T> Drop for DropGuard<'_, T> {
            fn drop(&mut self) {
                while let Some(element) = self.0.pop_front() {
                    drop(element);
                }
            }
        }

        let guard = DropGuard(self);
        while let Some(element) = guard.0.pop_front() {
            drop(element);
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Clone for LinkedList<T> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

impl<T: fmt::Debug> fmt::Debug for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        for element in self {
            list.entry(element);
        }
        list.finish()
    }
}

impl<T: PartialEq> PartialEq for LinkedList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for LinkedList<T> {}

impl<T: PartialOrd> PartialOrd for LinkedList<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}

impl<T: Ord> Ord for LinkedList<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other.iter())
    }
}

impl<T: Hash> Hash for LinkedList<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len.hash(state);
        for element in self {
            element.hash(state);
        }
    }
}

impl<T> FromIterator<T> for LinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = Self::new();
        list.extend(iter);
        list
    }
}

impl<T> Extend<T> for LinkedList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for element in iter {
            self.push_back(element);
        }
    }
}

impl<'a, T: 'a + Copy> Extend<&'a T> for LinkedList<T> {
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, iter: I) {
        self.extend(iter.into_iter().copied());
    }
}

impl<T, const N: usize> From<[T; N]> for LinkedList<T> {
    fn from(array: [T; N]) -> Self {
        IntoIterator::into_iter(array).collect()
    }
}

impl<T> IntoIterator for LinkedList<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { list: self }
    }
}

impl<'a, T> IntoIterator for &'a LinkedList<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut LinkedList<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T> Clone for Iter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            head: self.head,
            tail: self.tail,
            remaining: self.remaining,
            marker: PhantomData,
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.head.unwrap();
        // SAFETY: The borrowed list remains alive; remaining prevents crossing.
        unsafe {
            self.head = (*node.as_ptr()).next;
            self.remaining -= 1;
            Some(&(*node.as_ptr()).element)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.tail.unwrap();
        // SAFETY: The borrowed list remains alive; remaining prevents crossing.
        unsafe {
            self.tail = (*node.as_ptr()).prev;
            self.remaining -= 1;
            Some(&(*node.as_ptr()).element)
        }
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {
    fn len(&self) -> usize {
        self.remaining
    }
}
impl<T> FusedIterator for Iter<'_, T> {}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.head.unwrap();
        // SAFETY: Only an unyielded node is accessed. Access fields directly
        // without creating a reference to any previously yielded element.
        unsafe {
            self.head = (*node.as_ptr()).next;
            self.remaining -= 1;
            Some(&mut (*node.as_ptr()).element)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> DoubleEndedIterator for IterMut<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.tail.unwrap();
        // SAFETY: As in next, remaining prevents yielding a node twice even
        // when calls to next and next_back are interleaved.
        unsafe {
            self.tail = (*node.as_ptr()).prev;
            self.remaining -= 1;
            Some(&mut (*node.as_ptr()).element)
        }
    }
}

impl<T> ExactSizeIterator for IterMut<'_, T> {
    fn len(&self) -> usize {
        self.remaining
    }
}
impl<T> FusedIterator for IterMut<'_, T> {}

impl<T: Clone> Clone for IntoIter<T> {
    fn clone(&self) -> Self {
        Self { list: self.list.clone() }
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.list.pop_front()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.list.len, Some(self.list.len))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        self.list.pop_back()
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {
    fn len(&self) -> usize {
        self.list.len
    }
}
impl<T> FusedIterator for IntoIter<T> {}
