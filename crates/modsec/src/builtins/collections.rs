//! Transaction-scoped, byte-preserving collections.
//!

use std::collections::BTreeMap;

/// A collection of byte-string values indexed by exact byte-string keys.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Collection {
    values: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl Collection {
    /// Creates an empty collection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a value for an exact key.
    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.values.get(key).map(Vec::as_slice)
    }

    /// Inserts a value and returns the previous value, if any.
    pub fn set(&mut self, key: impl Into<Vec<u8>>, value: impl Into<Vec<u8>>) -> Option<Vec<u8>> {
        self.values.insert(key.into(), value.into())
    }

    /// Removes a value and returns it, if present.
    pub fn unset(&mut self, key: &[u8]) -> Option<Vec<u8>> {
        self.values.remove(key)
    }

    /// Iterates in deterministic byte-key order.
    pub fn iter(&self) -> impl Iterator<Item = (&[u8], &[u8])> {
        self.values
            .iter()
            .map(|(key, value)| (key.as_slice(), value.as_slice()))
    }

    /// Returns true if no entries are present.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns the entry count.
    pub fn len(&self) -> usize {
        self.values.len()
    }
}

/// Named collections belonging to one transaction context.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Collections {
    groups: BTreeMap<Vec<u8>, Collection>,
}

impl Collections {
    /// Creates empty collection storage.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets a named collection by exact name.
    pub fn get(&self, name: &[u8]) -> Option<&Collection> {
        self.groups.get(name)
    }

    /// Gets a named collection mutably by exact name.
    pub fn get_mut(&mut self, name: &[u8]) -> Option<&mut Collection> {
        self.groups.get_mut(name)
    }

    /// Creates and returns a collection only when absent.
    pub fn get_or_insert(&mut self, name: impl Into<Vec<u8>>) -> &mut Collection {
        self.groups.entry(name.into()).or_default()
    }

    /// Sets an entry in a named collection, returning the old value.
    pub fn set(
        &mut self,
        collection: impl Into<Vec<u8>>,
        key: impl Into<Vec<u8>>,
        value: impl Into<Vec<u8>>,
    ) -> Option<Vec<u8>> {
        self.get_or_insert(collection).set(key, value)
    }

    /// Removes an entry if both its collection and key exist.
    pub fn unset(&mut self, collection: &[u8], key: &[u8]) -> Option<Vec<u8>> {
        self.groups
            .get_mut(collection)
            .and_then(|group| group.unset(key))
    }
}

#[cfg(test)]
mod tests {
    use super::Collections;

    #[test]
    fn byte_values_and_exact_keys_are_preserved() {
        let mut state = Collections::new();
        assert_eq!(
            state.set(b"TX".to_vec(), b"a".to_vec(), vec![0, 0xff]),
            None
        );
        assert_eq!(
            state.set(b"TX".to_vec(), b"a".to_vec(), b"next".to_vec()),
            Some(vec![0, 0xff])
        );
        assert_eq!(
            state.get(b"TX").and_then(|g| g.get(b"a")),
            Some(&b"next"[..])
        );
        assert_eq!(state.unset(b"tx", b"a"), None);
        assert_eq!(state.unset(b"TX", b"a"), Some(b"next".to_vec()));
    }

    #[test]
    fn absent_unset_is_idempotent_and_does_not_create_group() {
        let mut state = Collections::new();
        assert_eq!(state.unset(b"TX", b"missing"), None);
        assert!(state.get(b"TX").is_none());
        assert_eq!(
            state.set(b"TX".to_vec(), b"k".to_vec(), b"v".to_vec()),
            None
        );
        assert_eq!(state.unset(b"TX", b"k"), Some(b"v".to_vec()));
    }
}
