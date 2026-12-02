//! Standard collections: `alloc::collections` plus a zero-dependency open-addressing
//! `HashMap` and `HashSet`.

pub use alloc_crate::collections::{
    binary_heap, btree_map, btree_set, vec_deque, BTreeMap, BTreeSet, BinaryHeap, TryReserveError,
    VecDeque,
};

pub mod hash_map {
    use alloc_crate::vec::Vec;
    use core::borrow::Borrow;
    use core::fmt;
    use core::hash::{BuildHasher, Hash, Hasher};
    use core::mem;
    use core::ops::Index;

    pub use crate::hash::{DefaultHasher, RandomState};

    #[derive(Clone)]
    enum Slot<K, V> {
        Empty,
        Tombstone,
        Occupied(u64, K, V),
    }

    pub struct HashMap<K, V, S = RandomState> {
        slots: Vec<Slot<K, V>>,
        len: usize,
        used: usize,
        hasher: S,
    }

    impl<K, V> HashMap<K, V, RandomState> {
        pub fn new() -> Self {
            Self::with_hasher(RandomState::new())
        }

        pub fn with_capacity(capacity: usize) -> Self {
            Self::with_capacity_and_hasher(capacity, RandomState::new())
        }
    }

    impl<K, V, S: Default> Default for HashMap<K, V, S> {
        fn default() -> Self {
            Self::with_hasher(S::default())
        }
    }

    impl<K: Clone, V: Clone, S: Clone> Clone for HashMap<K, V, S> {
        fn clone(&self) -> Self {
            Self {
                slots: self.slots.clone(),
                len: self.len,
                used: self.used,
                hasher: self.hasher.clone(),
            }
        }
    }

    impl<K, V, S> HashMap<K, V, S> {
        pub const fn with_hasher(hash_builder: S) -> Self {
            Self {
                slots: Vec::new(),
                len: 0,
                used: 0,
                hasher: hash_builder,
            }
        }

        pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
            let mut map = Self::with_hasher(hash_builder);
            if capacity > 0 {
                let table_len = table_size_for(capacity);
                map.slots = alloc_empty_slots(table_len);
            }
            map
        }

        pub fn len(&self) -> usize {
            self.len
        }

        pub fn is_empty(&self) -> bool {
            self.len == 0
        }

        pub fn capacity(&self) -> usize {
            (self.slots.len() * 7) / 10
        }

        pub fn clear(&mut self) {
            for slot in self.slots.iter_mut() {
                *slot = Slot::Empty;
            }
            self.len = 0;
            self.used = 0;
        }

        pub fn hasher(&self) -> &S {
            &self.hasher
        }

        pub fn iter(&self) -> Iter<'_, K, V> {
            Iter { inner: self.slots.iter(), remaining: self.len }
        }

        pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
            IterMut { inner: self.slots.iter_mut(), remaining: self.len }
        }

        pub fn keys(&self) -> Keys<'_, K, V> {
            Keys { inner: self.iter() }
        }

        pub fn values(&self) -> Values<'_, K, V> {
            Values { inner: self.iter() }
        }

        pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
            ValuesMut { inner: self.iter_mut() }
        }

        pub fn drain(&mut self) -> Drain<'_, K, V> {
            self.len = 0;
            self.used = 0;
            Drain { inner: self.slots.iter_mut() }
        }

        pub fn retain<F>(&mut self, mut f: F)
        where
            F: FnMut(&K, &mut V) -> bool,
        {
            for slot in self.slots.iter_mut() {
                let keep = match slot {
                    Slot::Occupied(_, k, v) => f(k, v),
                    _ => true,
                };
                if !keep {
                    *slot = Slot::Tombstone;
                    self.len -= 1;
                }
            }
        }
    }

    fn alloc_empty_slots<K, V>(n: usize) -> Vec<Slot<K, V>> {
        let mut slots = Vec::with_capacity(n);
        for _ in 0..n {
            slots.push(Slot::Empty);
        }
        slots
    }

    fn table_size_for(capacity: usize) -> usize {
        let needed = capacity.saturating_mul(10) / 7 + 1;
        let mut cap = 8usize;
        while cap < needed {
            cap = cap.saturating_mul(2);
            if cap == usize::MAX {
                break;
            }
        }
        cap
    }

    impl<K, V, S> HashMap<K, V, S>
    where
        K: Eq + Hash,
        S: BuildHasher,
    {
        fn hash_key<Q: Hash + ?Sized>(&self, key: &Q) -> u64 {
            let mut h = self.hasher.build_hasher();
            key.hash(&mut h);
            h.finish()
        }

        fn ensure_capacity_for_insert(&mut self) {
            if self.slots.is_empty() {
                self.slots = alloc_empty_slots(8);
                return;
            }
            if (self.used + 1) * 10 > self.slots.len() * 7 {
                let next_cap = if self.len * 2 < self.slots.len() {
                    self.slots.len()
                } else {
                    self.slots.len() * 2
                };
                self.rehash(next_cap);
            }
        }

        pub fn reserve(&mut self, additional: usize) {
            let target = self.len.saturating_add(additional);
            let want = table_size_for(target);
            if want > self.slots.len() {
                self.rehash(want);
            }
        }

        fn rehash(&mut self, new_table_len: usize) {
            let old = mem::replace(&mut self.slots, alloc_empty_slots(new_table_len));
            let mask = self.slots.len() - 1;
            self.used = 0;
            for slot in old {
                if let Slot::Occupied(hash, k, v) = slot {
                    let mut idx = (hash as usize) & mask;
                    loop {
                        if matches!(self.slots[idx], Slot::Empty) {
                            self.slots[idx] = Slot::Occupied(hash, k, v);
                            self.used += 1;
                            break;
                        }
                        idx = (idx + 1) & mask;
                    }
                }
            }
        }

        fn find_index<Q>(&self, key: &Q) -> Option<usize>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            if self.slots.is_empty() {
                return None;
            }
            let hash = self.hash_key(key);
            let mask = self.slots.len() - 1;
            let mut idx = (hash as usize) & mask;
            loop {
                match &self.slots[idx] {
                    Slot::Empty => return None,
                    Slot::Tombstone => {}
                    Slot::Occupied(h, k, _) if *h == hash && k.borrow() == key => return Some(idx),
                    Slot::Occupied(..) => {}
                }
                idx = (idx + 1) & mask;
            }
        }

        pub fn insert(&mut self, key: K, value: V) -> Option<V> {
            self.ensure_capacity_for_insert();
            let hash = self.hash_key(&key);
            let mask = self.slots.len() - 1;
            let mut idx = (hash as usize) & mask;
            let mut first_tombstone: Option<usize> = None;
            loop {
                match &mut self.slots[idx] {
                    Slot::Empty => {
                        let dst = match first_tombstone {
                            Some(t) => t,
                            None => {
                                self.used += 1;
                                idx
                            }
                        };
                        self.slots[dst] = Slot::Occupied(hash, key, value);
                        self.len += 1;
                        return None;
                    }
                    Slot::Tombstone => {
                        if first_tombstone.is_none() {
                            first_tombstone = Some(idx);
                        }
                    }
                    Slot::Occupied(h, k, v) if *h == hash && *k == key => {
                        return Some(mem::replace(v, value));
                    }
                    Slot::Occupied(..) => {}
                }
                idx = (idx + 1) & mask;
            }
        }

        pub fn get<Q>(&self, key: &Q) -> Option<&V>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            let idx = self.find_index(key)?;
            match &self.slots[idx] {
                Slot::Occupied(_, _, v) => Some(v),
                _ => None,
            }
        }

        pub fn get_key_value<Q>(&self, key: &Q) -> Option<(&K, &V)>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            let idx = self.find_index(key)?;
            match &self.slots[idx] {
                Slot::Occupied(_, k, v) => Some((k, v)),
                _ => None,
            }
        }

        pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            let idx = self.find_index(key)?;
            match &mut self.slots[idx] {
                Slot::Occupied(_, _, v) => Some(v),
                _ => None,
            }
        }

        pub fn contains_key<Q>(&self, key: &Q) -> bool
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.find_index(key).is_some()
        }

        pub fn remove_entry<Q>(&mut self, key: &Q) -> Option<(K, V)>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            let idx = self.find_index(key)?;
            match mem::replace(&mut self.slots[idx], Slot::Tombstone) {
                Slot::Occupied(_, k, v) => {
                    self.len -= 1;
                    Some((k, v))
                }
                _ => None,
            }
        }

        pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
        where
            K: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.remove_entry(key).map(|(_, v)| v)
        }

        pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
            self.ensure_capacity_for_insert();
            let hash = self.hash_key(&key);
            let mask = self.slots.len() - 1;
            let mut idx = (hash as usize) & mask;
            let mut first_tombstone: Option<usize> = None;
            loop {
                match &self.slots[idx] {
                    Slot::Empty => {
                        let (slot_idx, is_tombstone) = match first_tombstone {
                            Some(t) => (t, true),
                            None => (idx, false),
                        };
                        return Entry::Vacant(VacantEntry {
                            map: self,
                            key,
                            hash,
                            slot_idx,
                            is_tombstone,
                        });
                    }
                    Slot::Tombstone => {
                        if first_tombstone.is_none() {
                            first_tombstone = Some(idx);
                        }
                    }
                    Slot::Occupied(h, k, _) if *h == hash && *k == key => {
                        return Entry::Occupied(OccupiedEntry { map: self, slot_idx: idx });
                    }
                    Slot::Occupied(..) => {}
                }
                idx = (idx + 1) & mask;
            }
        }
    }

    pub enum Entry<'a, K: 'a, V: 'a, S = RandomState> {
        Occupied(OccupiedEntry<'a, K, V, S>),
        Vacant(VacantEntry<'a, K, V, S>),
    }

    pub struct OccupiedEntry<'a, K: 'a, V: 'a, S = RandomState> {
        map: &'a mut HashMap<K, V, S>,
        slot_idx: usize,
    }

    pub struct VacantEntry<'a, K: 'a, V: 'a, S = RandomState> {
        map: &'a mut HashMap<K, V, S>,
        key: K,
        hash: u64,
        slot_idx: usize,
        is_tombstone: bool,
    }

    impl<'a, K, V, S> OccupiedEntry<'a, K, V, S> {
        pub fn key(&self) -> &K {
            match &self.map.slots[self.slot_idx] {
                Slot::Occupied(_, k, _) => k,
                _ => unreachable!(),
            }
        }

        pub fn get(&self) -> &V {
            match &self.map.slots[self.slot_idx] {
                Slot::Occupied(_, _, v) => v,
                _ => unreachable!(),
            }
        }

        pub fn get_mut(&mut self) -> &mut V {
            match &mut self.map.slots[self.slot_idx] {
                Slot::Occupied(_, _, v) => v,
                _ => unreachable!(),
            }
        }

        pub fn into_mut(self) -> &'a mut V {
            match &mut self.map.slots[self.slot_idx] {
                Slot::Occupied(_, _, v) => v,
                _ => unreachable!(),
            }
        }

        pub fn insert(&mut self, value: V) -> V {
            mem::replace(self.get_mut(), value)
        }

        pub fn remove_entry(self) -> (K, V) {
            match mem::replace(&mut self.map.slots[self.slot_idx], Slot::Tombstone) {
                Slot::Occupied(_, k, v) => {
                    self.map.len -= 1;
                    (k, v)
                }
                _ => unreachable!(),
            }
        }

        pub fn remove(self) -> V {
            self.remove_entry().1
        }
    }

    impl<'a, K, V, S> VacantEntry<'a, K, V, S> {
        pub fn key(&self) -> &K {
            &self.key
        }

        pub fn into_key(self) -> K {
            self.key
        }

        pub fn insert(self, value: V) -> &'a mut V {
            if !self.is_tombstone {
                self.map.used += 1;
            }
            self.map.len += 1;
            self.map.slots[self.slot_idx] = Slot::Occupied(self.hash, self.key, value);
            match &mut self.map.slots[self.slot_idx] {
                Slot::Occupied(_, _, v) => v,
                _ => unreachable!(),
            }
        }
    }

    impl<'a, K, V, S> Entry<'a, K, V, S> {
        pub fn key(&self) -> &K {
            match self {
                Entry::Occupied(e) => e.key(),
                Entry::Vacant(e) => e.key(),
            }
        }

        pub fn or_insert(self, default: V) -> &'a mut V {
            match self {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => e.insert(default),
            }
        }

        pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
            match self {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => e.insert(default()),
            }
        }

        pub fn or_insert_with_key<F: FnOnce(&K) -> V>(self, default: F) -> &'a mut V {
            match self {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    let v = default(e.key());
                    e.insert(v)
                }
            }
        }

        pub fn or_default(self) -> &'a mut V
        where
            V: Default,
        {
            self.or_insert_with(V::default)
        }

        pub fn and_modify<F: FnOnce(&mut V)>(self, f: F) -> Self {
            match self {
                Entry::Occupied(mut e) => {
                    f(e.get_mut());
                    Entry::Occupied(e)
                }
                Entry::Vacant(e) => Entry::Vacant(e),
            }
        }
    }

    pub struct Iter<'a, K, V> {
        inner: core::slice::Iter<'a, Slot<K, V>>,
        remaining: usize,
    }

    impl<'a, K, V> Iterator for Iter<'a, K, V> {
        type Item = (&'a K, &'a V);
        fn next(&mut self) -> Option<Self::Item> {
            for slot in self.inner.by_ref() {
                if let Slot::Occupied(_, k, v) = slot {
                    self.remaining -= 1;
                    return Some((k, v));
                }
            }
            None
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            (self.remaining, Some(self.remaining))
        }
    }
    impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

    pub struct IterMut<'a, K, V> {
        inner: core::slice::IterMut<'a, Slot<K, V>>,
        remaining: usize,
    }

    impl<'a, K, V> Iterator for IterMut<'a, K, V> {
        type Item = (&'a K, &'a mut V);
        fn next(&mut self) -> Option<Self::Item> {
            for slot in self.inner.by_ref() {
                if let Slot::Occupied(_, k, v) = slot {
                    self.remaining -= 1;
                    return Some((k, v));
                }
            }
            None
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            (self.remaining, Some(self.remaining))
        }
    }
    impl<K, V> ExactSizeIterator for IterMut<'_, K, V> {}

    pub struct IntoIter<K, V> {
        inner: alloc_crate::vec::IntoIter<Slot<K, V>>,
        remaining: usize,
    }

    impl<K, V> Iterator for IntoIter<K, V> {
        type Item = (K, V);
        fn next(&mut self) -> Option<Self::Item> {
            for slot in self.inner.by_ref() {
                if let Slot::Occupied(_, k, v) = slot {
                    self.remaining -= 1;
                    return Some((k, v));
                }
            }
            None
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            (self.remaining, Some(self.remaining))
        }
    }
    impl<K, V> ExactSizeIterator for IntoIter<K, V> {}

    pub struct Keys<'a, K, V> {
        inner: Iter<'a, K, V>,
    }
    impl<'a, K, V> Iterator for Keys<'a, K, V> {
        type Item = &'a K;
        fn next(&mut self) -> Option<&'a K> {
            self.inner.next().map(|(k, _)| k)
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.inner.size_hint()
        }
    }
    impl<K, V> ExactSizeIterator for Keys<'_, K, V> {}

    pub struct Values<'a, K, V> {
        inner: Iter<'a, K, V>,
    }
    impl<'a, K, V> Iterator for Values<'a, K, V> {
        type Item = &'a V;
        fn next(&mut self) -> Option<&'a V> {
            self.inner.next().map(|(_, v)| v)
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.inner.size_hint()
        }
    }
    impl<K, V> ExactSizeIterator for Values<'_, K, V> {}

    pub struct ValuesMut<'a, K, V> {
        inner: IterMut<'a, K, V>,
    }
    impl<'a, K, V> Iterator for ValuesMut<'a, K, V> {
        type Item = &'a mut V;
        fn next(&mut self) -> Option<&'a mut V> {
            self.inner.next().map(|(_, v)| v)
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.inner.size_hint()
        }
    }
    impl<K, V> ExactSizeIterator for ValuesMut<'_, K, V> {}

    pub struct Drain<'a, K, V> {
        inner: core::slice::IterMut<'a, Slot<K, V>>,
    }
    impl<'a, K, V> Iterator for Drain<'a, K, V> {
        type Item = (K, V);
        fn next(&mut self) -> Option<Self::Item> {
            for slot in self.inner.by_ref() {
                if matches!(slot, Slot::Occupied(..)) {
                    if let Slot::Occupied(_, k, v) = mem::replace(slot, Slot::Empty) {
                        return Some((k, v));
                    }
                } else {
                    *slot = Slot::Empty;
                }
            }
            None
        }
    }
    impl<K, V> Drop for Drain<'_, K, V> {
        fn drop(&mut self) {
            for _ in self.by_ref() {}
        }
    }

    impl<K, V, S> IntoIterator for HashMap<K, V, S> {
        type Item = (K, V);
        type IntoIter = IntoIter<K, V>;
        fn into_iter(self) -> IntoIter<K, V> {
            IntoIter { inner: self.slots.into_iter(), remaining: self.len }
        }
    }

    impl<'a, K, V, S> IntoIterator for &'a HashMap<K, V, S> {
        type Item = (&'a K, &'a V);
        type IntoIter = Iter<'a, K, V>;
        fn into_iter(self) -> Iter<'a, K, V> {
            self.iter()
        }
    }

    impl<'a, K, V, S> IntoIterator for &'a mut HashMap<K, V, S> {
        type Item = (&'a K, &'a mut V);
        type IntoIter = IterMut<'a, K, V>;
        fn into_iter(self) -> IterMut<'a, K, V> {
            self.iter_mut()
        }
    }

    impl<K, Q, V, S> Index<&Q> for HashMap<K, V, S>
    where
        K: Eq + Hash + Borrow<Q>,
        Q: Eq + Hash + ?Sized,
        S: BuildHasher,
    {
        type Output = V;
        fn index(&self, key: &Q) -> &V {
            self.get(key).expect("no entry found for key")
        }
    }

    impl<K, V, S> FromIterator<(K, V)> for HashMap<K, V, S>
    where
        K: Eq + Hash,
        S: BuildHasher + Default,
    {
        fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
            let mut map = HashMap::default();
            for (k, v) in iter {
                map.insert(k, v);
            }
            map
        }
    }

    impl<K, V, S> Extend<(K, V)> for HashMap<K, V, S>
    where
        K: Eq + Hash,
        S: BuildHasher,
    {
        fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
            for (k, v) in iter {
                self.insert(k, v);
            }
        }
    }

    impl<K, V, const N: usize> From<[(K, V); N]> for HashMap<K, V, RandomState>
    where
        K: Eq + Hash,
    {
        fn from(arr: [(K, V); N]) -> Self {
            arr.into_iter().collect()
        }
    }

    impl<K: Eq + Hash, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
        fn eq(&self, other: &Self) -> bool {
            if self.len != other.len {
                return false;
            }
            self.iter().all(|(k, v)| other.get(k) == Some(v))
        }
    }

    impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

    impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for HashMap<K, V, S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_map().entries(self.iter()).finish()
        }
    }
}

pub mod hash_set {
    use core::borrow::Borrow;
    use core::fmt;
    use core::hash::{BuildHasher, Hash};

    use super::hash_map::{self, HashMap};
    use crate::hash::RandomState;

    pub struct HashSet<T, S = RandomState> {
        map: HashMap<T, (), S>,
    }

    impl<T> HashSet<T, RandomState> {
        pub fn new() -> Self {
            Self { map: HashMap::new() }
        }

        pub fn with_capacity(capacity: usize) -> Self {
            Self { map: HashMap::with_capacity(capacity) }
        }
    }

    impl<T, S: Default> Default for HashSet<T, S> {
        fn default() -> Self {
            Self { map: HashMap::default() }
        }
    }

    impl<T: Clone, S: Clone> Clone for HashSet<T, S> {
        fn clone(&self) -> Self {
            Self { map: self.map.clone() }
        }
    }

    impl<T, S> HashSet<T, S> {
        pub const fn with_hasher(hasher: S) -> Self {
            Self { map: HashMap::with_hasher(hasher) }
        }

        pub fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self {
            Self { map: HashMap::with_capacity_and_hasher(capacity, hasher) }
        }

        pub fn len(&self) -> usize {
            self.map.len()
        }

        pub fn is_empty(&self) -> bool {
            self.map.is_empty()
        }

        pub fn capacity(&self) -> usize {
            self.map.capacity()
        }

        pub fn clear(&mut self) {
            self.map.clear();
        }

        pub fn iter(&self) -> Iter<'_, T> {
            Iter { inner: self.map.keys() }
        }

        pub fn drain(&mut self) -> Drain<'_, T> {
            Drain { inner: self.map.drain() }
        }

        pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut f: F) {
            self.map.retain(|k, _| f(k));
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> HashSet<T, S> {
        pub fn reserve(&mut self, additional: usize) {
            self.map.reserve(additional);
        }

        pub fn insert(&mut self, value: T) -> bool {
            self.map.insert(value, ()).is_none()
        }

        pub fn replace(&mut self, value: T) -> Option<T> {
            let old = self.take(&value);
            self.map.insert(value, ());
            old
        }

        pub fn contains<Q>(&self, value: &Q) -> bool
        where
            T: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.map.contains_key(value)
        }

        pub fn get<Q>(&self, value: &Q) -> Option<&T>
        where
            T: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.map.get_key_value(value).map(|(k, _)| k)
        }

        pub fn remove<Q>(&mut self, value: &Q) -> bool
        where
            T: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.map.remove(value).is_some()
        }

        pub fn take<Q>(&mut self, value: &Q) -> Option<T>
        where
            T: Borrow<Q>,
            Q: Hash + Eq + ?Sized,
        {
            self.map.remove_entry(value).map(|(k, _)| k)
        }

        pub fn is_disjoint(&self, other: &Self) -> bool {
            self.iter().all(|v| !other.contains(v))
        }

        pub fn is_subset(&self, other: &Self) -> bool {
            self.len() <= other.len() && self.iter().all(|v| other.contains(v))
        }

        pub fn is_superset(&self, other: &Self) -> bool {
            other.is_subset(self)
        }
    }

    pub struct Iter<'a, T> {
        inner: hash_map::Keys<'a, T, ()>,
    }
    impl<'a, T> Iterator for Iter<'a, T> {
        type Item = &'a T;
        fn next(&mut self) -> Option<&'a T> {
            self.inner.next()
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.inner.size_hint()
        }
    }
    impl<T> ExactSizeIterator for Iter<'_, T> {}

    pub struct IntoIter<T> {
        inner: hash_map::IntoIter<T, ()>,
    }
    impl<T> Iterator for IntoIter<T> {
        type Item = T;
        fn next(&mut self) -> Option<T> {
            self.inner.next().map(|(k, _)| k)
        }
        fn size_hint(&self) -> (usize, Option<usize>) {
            self.inner.size_hint()
        }
    }
    impl<T> ExactSizeIterator for IntoIter<T> {}

    pub struct Drain<'a, T> {
        inner: hash_map::Drain<'a, T, ()>,
    }
    impl<'a, T> Iterator for Drain<'a, T> {
        type Item = T;
        fn next(&mut self) -> Option<T> {
            self.inner.next().map(|(k, _)| k)
        }
    }

    impl<T, S> IntoIterator for HashSet<T, S> {
        type Item = T;
        type IntoIter = IntoIter<T>;
        fn into_iter(self) -> IntoIter<T> {
            IntoIter { inner: self.map.into_iter() }
        }
    }

    impl<'a, T, S> IntoIterator for &'a HashSet<T, S> {
        type Item = &'a T;
        type IntoIter = Iter<'a, T>;
        fn into_iter(self) -> Iter<'a, T> {
            self.iter()
        }
    }

    impl<T: Eq + Hash, S: BuildHasher + Default> FromIterator<T> for HashSet<T, S> {
        fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
            let mut set = HashSet::default();
            for item in iter {
                set.insert(item);
            }
            set
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> Extend<T> for HashSet<T, S> {
        fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
            for item in iter {
                self.insert(item);
            }
        }
    }

    impl<T: Eq + Hash, const N: usize> From<[T; N]> for HashSet<T, RandomState> {
        fn from(arr: [T; N]) -> Self {
            arr.into_iter().collect()
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> PartialEq for HashSet<T, S> {
        fn eq(&self, other: &Self) -> bool {
            self.len() == other.len() && self.iter().all(|v| other.contains(v))
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> Eq for HashSet<T, S> {}

    impl<T: fmt::Debug, S> fmt::Debug for HashSet<T, S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_set().entries(self.iter()).finish()
        }
    }
}

pub use hash_map::HashMap;
pub use hash_set::HashSet;
