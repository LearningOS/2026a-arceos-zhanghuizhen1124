
//! Collections for the ArceOS standard library.
pub use alloc::collections::*;

use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

struct FnvHasher(u64);
impl Hasher for FnvHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ byte as u64).wrapping_mul(0x100000001b3);
        }
    }
}

/// A hash table using separate chaining and a deterministic FNV hash.
pub struct HashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K: Eq + Hash, V> HashMap<K, V> {
    pub const fn new() -> Self { Self { buckets: Vec::new(), len: 0 } }
    fn index<Q: Hash + ?Sized>(key: &Q, count: usize) -> usize {
        let mut hash = FnvHasher(0xcbf29ce484222325);
        key.hash(&mut hash);
        hash.finish() as usize % count
    }
    fn grow(&mut self) {
        let size = (self.buckets.len() * 2).max(8);
        let mut buckets: Vec<Vec<(K, V)>> = (0..size).map(|_| Vec::new()).collect();
        for bucket in core::mem::take(&mut self.buckets) {
            for (key, value) in bucket {
                let index = Self::index(&key, size);
                buckets[index].push((key, value));
            }
        }
        self.buckets = buckets;
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.buckets.is_empty() || self.len >= self.buckets.len() * 3 / 4 { self.grow(); }
        let index = Self::index(&key, self.buckets.len());
        for (k, v) in &mut self.buckets[index] {
            if *k == key { return Some(core::mem::replace(v, value)); }
        }
        self.buckets[index].push((key, value));
        self.len += 1;
        None
    }
    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where K: core::borrow::Borrow<Q> {
        if self.buckets.is_empty() { return None; }
        self.buckets[Self::index(key, self.buckets.len())].iter()
            .find(|(k, _)| k.borrow() == key).map(|(_, v)| v)
    }
    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where K: core::borrow::Borrow<Q> {
        if self.buckets.is_empty() { return None; }
        let index = Self::index(key, self.buckets.len());
        let bucket = &mut self.buckets[index];
        let pos = bucket.iter().position(|(k, _)| k.borrow() == key)?;
        self.len -= 1;
        Some(bucket.swap_remove(pos).1)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets.iter().flat_map(|b| b.iter().map(|(k, v)| (k, v)))
    }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
}
impl<K: Eq + Hash, V> Default for HashMap<K, V> {
    fn default() -> Self { Self::new() }
}
