//! Engine-scoped in-memory persistent collections.
//!
//! Persistent groups are selected by collection kind and caller-provided identity (for
//! example an IP address or session identifier). `TX` remains transaction-local and is
//! deliberately not represented here.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

/// Persistent collection families supported by ModSecurity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PersistentKind {
    /// Address-keyed IP collection.
    Ip,
    /// Engine-wide GLOBAL collection.
    Global,
    /// User-keyed USER collection.
    User,
    /// Session-keyed SESSION collection.
    Session,
    /// Resource-keyed RESOURCE collection.
    Resource,
}

#[derive(Clone, Debug, Default)]
struct Entry {
    value: Option<Vec<u8>>,
    expires_at: Option<i64>,
}

#[derive(Default)]
struct Shard {
    groups: BTreeMap<(PersistentKind, Vec<u8>), BTreeMap<Vec<u8>, Entry>>,
}

/// Thread-safe persistent collection storage, owned by one engine instance.
///
/// Locks are sharded by collection identity, so unrelated identities can be updated
/// concurrently. Expiry uses caller-supplied Unix seconds, enabling deterministic tests.
pub struct PersistentStore {
    shards: [Mutex<Shard>; 32],
}

impl Default for PersistentStore {
    fn default() -> Self {
        Self {
            shards: std::array::from_fn(|_| Mutex::new(Shard::default())),
        }
    }
}

impl PersistentStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn shard(&self, kind: PersistentKind, identity: &[u8]) -> MutexGuard<'_, Shard> {
        let mut hash = kind as usize;
        for byte in identity {
            hash = hash.wrapping_mul(31).wrapping_add(usize::from(*byte));
        }
        self.shards[hash % self.shards.len()]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Reads a value if present and not expired at `now` (Unix seconds).
    pub fn get(
        &self,
        kind: PersistentKind,
        identity: &[u8],
        key: &[u8],
        now: i64,
    ) -> Option<Vec<u8>> {
        let mut shard = self.shard(kind, identity);
        let group = shard.groups.get_mut(&(kind, identity.to_vec()))?;
        let entry = group.get(key)?;
        if entry.expires_at.is_some_and(|deadline| deadline <= now) {
            group.remove(key);
            return None;
        }
        entry.value.clone()
    }

    /// Inserts or replaces a value; returns the prior live value.
    pub fn set(
        &self,
        kind: PersistentKind,
        identity: impl AsRef<[u8]>,
        key: impl AsRef<[u8]>,
        value: impl Into<Vec<u8>>,
        now: i64,
    ) -> Option<Vec<u8>> {
        let identity = identity.as_ref();
        let mut shard = self.shard(kind, identity);
        let group = shard.groups.entry((kind, identity.to_vec())).or_default();
        let old = group
            .get(key.as_ref())
            .filter(|e| !e.expires_at.is_some_and(|d| d <= now))
            .and_then(|e| e.value.clone());
        let expiry = group.get(key.as_ref()).and_then(|e| e.expires_at);
        group.insert(
            key.as_ref().to_vec(),
            Entry {
                value: Some(value.into()),
                expires_at: expiry,
            },
        );
        old
    }

    /// Assigns an expiry deadline, including to a key not yet assigned a value.
    pub fn set_expiry(
        &self,
        kind: PersistentKind,
        identity: impl AsRef<[u8]>,
        key: impl AsRef<[u8]>,
        expires_at: i64,
    ) {
        let identity = identity.as_ref();
        let mut shard = self.shard(kind, identity);
        shard
            .groups
            .entry((kind, identity.to_vec()))
            .or_default()
            .entry(key.as_ref().to_vec())
            .or_default()
            .expires_at = Some(expires_at);
    }

    /// Removes one value, returning it only when it is live at `now`.
    pub fn unset(
        &self,
        kind: PersistentKind,
        identity: &[u8],
        key: &[u8],
        now: i64,
    ) -> Option<Vec<u8>> {
        let mut shard = self.shard(kind, identity);
        let group = shard.groups.get_mut(&(kind, identity.to_vec()))?;
        let entry = group.remove(key)?;
        if entry.expires_at.is_some_and(|d| d <= now) {
            None
        } else {
            entry.value
        }
    }

    /// Returns live values in deterministic byte-key order, lazily deleting expired entries.
    pub fn entries(
        &self,
        kind: PersistentKind,
        identity: &[u8],
        now: i64,
    ) -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut shard = self.shard(kind, identity);
        let Some(group) = shard.groups.get_mut(&(kind, identity.to_vec())) else {
            return Vec::new();
        };
        group.retain(|_, entry| !entry.expires_at.is_some_and(|d| d <= now));
        group
            .iter()
            .filter_map(|(key, entry)| entry.value.as_ref().map(|v| (key.clone(), v.clone())))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn keys_are_ordered_and_scoped() {
        let store = PersistentStore::new();
        store.set(PersistentKind::Ip, b"1.2.3.4", b"z", b"Z".to_vec(), 0);
        store.set(PersistentKind::Ip, b"1.2.3.4", b"a", b"A".to_vec(), 0);
        assert_eq!(
            store.entries(PersistentKind::Ip, b"1.2.3.4", 0),
            vec![
                (b"a".to_vec(), b"A".to_vec()),
                (b"z".to_vec(), b"Z".to_vec())
            ]
        );
        assert!(store.entries(PersistentKind::Ip, b"other", 0).is_empty());
    }

    #[test]
    fn expiry_exact_boundary_and_unset_are_independent() {
        let store = PersistentStore::new();
        store.set(PersistentKind::Session, b"s", b"k", b"v".to_vec(), 1);
        store.set_expiry(PersistentKind::Session, b"s", b"k", 4);
        assert_eq!(
            store.get(PersistentKind::Session, b"s", b"k", 3),
            Some(b"v".to_vec())
        );
        assert_eq!(store.get(PersistentKind::Session, b"s", b"k", 4), None);
        store.set(PersistentKind::User, b"u", b"x", b"y".to_vec(), 0);
        assert_eq!(
            store.unset(PersistentKind::User, b"u", b"x", 0),
            Some(b"y".to_vec())
        );
        assert_eq!(store.unset(PersistentKind::User, b"u", b"x", 0), None);
    }

    #[test]
    fn updates_are_shared_across_threads() {
        let store = Arc::new(PersistentStore::new());
        let workers: Vec<_> = (0..8)
            .map(|n| {
                let store = Arc::clone(&store);
                std::thread::spawn(move || {
                    store.set(
                        PersistentKind::Global,
                        b"",
                        n.to_string().as_bytes(),
                        vec![n],
                        0,
                    )
                })
            })
            .collect();
        for worker in workers {
            assert!(worker.join().is_ok_and(|value| value.is_none()));
        }
        assert_eq!(store.entries(PersistentKind::Global, b"", 0).len(), 8);
    }
}
