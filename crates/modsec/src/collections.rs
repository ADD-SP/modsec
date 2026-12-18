//! Instance-owned in-memory storage for persistent ModSecurity collections.
//!
//! A [`CollectionStore`] is explicitly created by and owned by an application
//! or engine instance, then cloned into transactions. It is not process-global.
//! Clones share state; separately constructed stores are isolated. Operations
//! are synchronized and each operation is atomic, though a sequence of
//! operations is not a transaction.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    time::{Duration, SystemTime},
};

#[derive(Debug, Clone)]
struct Entry {
    value: Option<Vec<u8>>,
    expires_at: Option<SystemTime>,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum StorageKey {
    Legacy(Collection, String),
    ScopedGlobal(String, String),
    ScopedResource(String, String),
    UnboundResource(String),
    UnboundSession(String),
    /// SESSION value selected by a synthetic setsid label.
    ScopedSession(String, String),
}
type CollectionValues = HashMap<StorageKey, Entry>;

fn legacy_storage_key(collection: Collection, key: &str) -> StorageKey {
    let key = if collection == Collection::Ip {
        key.to_ascii_lowercase()
    } else {
        key.to_owned()
    };
    StorageKey::Legacy(collection, key)
}

/// Construct the legacy IP storage identity. Native IP collection names fold
/// the complete namespace/member spelling as ASCII, not only the member.
pub(crate) fn ip_storage_key(namespace: &str, member: &str) -> String {
    format!("{namespace}:{member}").to_ascii_lowercase()
}

/// Encode an application identity as an unambiguous IP namespace.
pub(crate) fn scoped_ip_namespace(web_app_id: &str) -> String {
    let normalized = web_app_id.to_ascii_lowercase();
    format!("{}:{normalized}", normalized.len())
}

/// Collection names supported by the persistent collection component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Collection {
    /// IP-address keyed persistent state (`initcol:ip=...`).
    Ip,
    /// Global persistent state (`initcol:global=...`).
    Global,
    /// Resource-keyed persistent state (`initcol:resource=...`).
    Resource,
}

/// Errors from collection storage, including synchronization poisoning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionError {
    /// A lock was poisoned by a panicking thread.
    LockPoisoned,
    /// Expiry deadline overflowed the system clock range.
    ExpiryOutOfRange,
    /// A numeric update targeted an absent member.
    MissingValue,
    /// A numeric update found a value without a decimal prefix.
    InvalidNumericValue,
    /// A numeric update exceeded the representable integer range.
    NumericOverflow,
}

impl std::fmt::Display for CollectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LockPoisoned => f.write_str("collection store lock poisoned"),
            Self::ExpiryOutOfRange => f.write_str("collection expiry is out of range"),
            Self::MissingValue => f.write_str("collection value is absent"),
            Self::InvalidNumericValue => f.write_str("collection value is not numeric"),
            Self::NumericOverflow => f.write_str("collection numeric update overflowed"),
        }
    }
}

fn decimal_prefix(bytes: &[u8]) -> Option<i64> {
    let sign = match bytes.first() {
        Some(b'-') => -1i128,
        Some(b'+') => 1,
        _ => 1,
    };
    let digits = if bytes.first().is_some_and(|b| *b == b'+' || *b == b'-') {
        &bytes[1..]
    } else {
        bytes
    };
    let n = digits.iter().take_while(|b| b.is_ascii_digit()).count();
    if n == 0 {
        return None;
    }
    i64::try_from(
        sign * std::str::from_utf8(&digits[..n])
            .ok()?
            .parse::<i128>()
            .ok()?,
    )
    .ok()
}
impl std::error::Error for CollectionError {}

/// Shareable, instance-owned persistent collection state.
///
/// `Clone` shares the same state and lock. Create a separate value to isolate
/// application/engine instances. Values are arbitrary bytes; collection and
/// key names are exact and case-sensitive, matching backend keys.
#[derive(Debug, Clone, Default)]
pub struct CollectionStore {
    values: Arc<RwLock<CollectionValues>>,
}

/// Typed access to the GLOBAL namespace, backed by an explicitly owned store.
///
/// Cloning this handle shares values; constructing a new one creates an
/// isolated namespace. Keep one handle with the reusable ruleset/application,
/// and create a GlobalBinding per transaction after its GLOBAL binding
/// succeeds. The binding itself is transaction-local and contains no lock.
/// GLOBAL values are in-memory only; this component does not implement
/// file persistence. Expiry is host-controlled through the typed binding API.
///
/// Scoped host operations use `*_for(scope, member, ...)`; an empty scope maps
/// to the legacy unscoped member. Scoped and legacy names use distinct internal
/// key variants, so all Rust strings (including NUL) remain unambiguous.
///
/// ```
/// use modsec::collections::GlobalCollection;
/// let globals = GlobalCollection::new();
/// let tx = globals.bind();
/// tx.create_for("fruit", "color", b"red".as_slice())?;
/// assert_eq!(tx.get_for("fruit", "color")?, Some(b"red".to_vec()));
/// assert!(!tx.update_for("fruit", "missing", b"x".as_slice())?);
/// assert_eq!(tx.delete_for("fruit", "color")?, Some(b"red".to_vec()));
/// # Ok::<(), modsec::collections::CollectionError>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct GlobalCollection {
    store: CollectionStore,
}

impl GlobalCollection {
    /// Create a fresh, isolated GLOBAL namespace.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind this namespace for a transaction; variable names are the keys.
    pub fn bind(&self) -> GlobalBinding {
        GlobalBinding {
            store: self.store.clone(),
        }
    }
}

/// Shared, application-owned backing state for explicitly keyed RESOURCE data.
///
/// This safe-Rust component provides explicit host access; rule evaluation and
/// SecLang integration are separate. Clone to share state; construct separately to isolate apps.
#[derive(Debug, Clone, Default)]
pub struct ResourceCollection {
    store: CollectionStore,
}

impl ResourceCollection {
    /// Create an isolated RESOURCE namespace.
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn from_store(store: CollectionStore) -> Self {
        Self { store }
    }

    pub(crate) fn get_resource(
        &self,
        key: &str,
        member: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        // SecLang's RESOURCE key is case-insensitive for storage, while the
        // transaction retains the original spelling for observable names.
        self.store.get_resource(&key.to_ascii_lowercase(), member)
    }

    /// Bind a transaction to an exact, non-empty literal resource key.
    pub fn bind(&self, key: impl Into<String>) -> Result<ResourceBinding, ResourceBindingError> {
        let key = key.into();
        if key.is_empty() {
            return Err(ResourceBindingError::EmptyKey);
        }
        Ok(ResourceBinding {
            store: self.store.clone(),
            key,
        })
    }

    /// Bind a rule-selected RESOURCE key. SecLang permits an empty expansion;
    /// the public host API intentionally continues to reject empty literals.
    pub(crate) fn bind_rule_key(&self, key: impl Into<String>) -> ResourceBinding {
        ResourceBinding {
            store: self.store.clone(),
            key: key.into().to_ascii_lowercase(),
        }
    }
}

/// Invalid RESOURCE binding request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceBindingError {
    EmptyKey,
}
impl std::fmt::Display for ResourceBindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RESOURCE key must not be empty")
    }
}
impl std::error::Error for ResourceBindingError {}

/// Transaction-local view into one literal RESOURCE key.
#[derive(Debug, Clone)]
pub struct ResourceBinding {
    store: CollectionStore,
    key: String,
}
impl ResourceBinding {
    /// Set the member deadline; creates an unreadable empty entry if absent.
    pub fn set_expiry_at(&self, member: &str, deadline: SystemTime) -> Result<(), CollectionError> {
        self.store.set_scoped_expiry_at(
            StorageKey::ScopedResource(self.key.clone(), member.to_owned()),
            deadline,
        )
    }
    /// Set a deadline relative to an explicit instant, rejecting clock overflow.
    pub fn set_expiry_after(
        &self,
        member: &str,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        self.store.set_scoped_expiry_after(
            StorageKey::ScopedResource(self.key.clone(), member.to_owned()),
            now,
            ttl,
        )
    }
    /// Read at an explicit instant. Equality expires and removes the entry.
    pub fn get_at(
        &self,
        member: &str,
        now: SystemTime,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store.get_scoped_at(
            StorageKey::ScopedResource(self.key.clone(), member.to_owned()),
            now,
        )
    }
    pub(crate) fn set_rule_expiry_after(
        &self,
        member: &str,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        self.store.set_scoped_expiry_after(
            StorageKey::ScopedResource(self.key.clone(), member.to_owned()),
            now,
            ttl,
        )
    }
    /// Return the literal key selected for this binding.
    pub fn key(&self) -> &str {
        &self.key
    }
    /// Read a named member.
    pub fn get(&self, member: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store.get_global_key(StorageKey::ScopedResource(
            self.key.clone(),
            member.to_owned(),
        ))
    }
    /// Insert or overwrite a named member.
    pub fn set(
        &self,
        member: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.store.store_or_update_global_key(
            StorageKey::ScopedResource(self.key.clone(), member.into()),
            value,
        )
    }
    /// Apply a checked integer delta without releasing the shared-store write lock.
    pub(crate) fn add_numeric(&self, member: &str, delta: i64) -> Result<(), CollectionError> {
        self.store.add_resource_numeric(&self.key, member, delta)
    }
    pub(crate) fn add_numeric_operand(
        &self,
        member: &str,
        operand: &[u8],
    ) -> Result<(), CollectionError> {
        let delta = decimal_prefix(operand).ok_or(CollectionError::InvalidNumericValue)?;
        self.add_numeric(member, delta)
    }
    /// Remove a member, returning its prior value when present.
    pub fn unset(&self, member: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store.delete_global_key(StorageKey::ScopedResource(
            self.key.clone(),
            member.to_owned(),
        ))
    }
}

#[cfg(test)]
mod resource_binding_tests {
    use super::ResourceCollection;

    #[test]
    fn literal_binding_shares_members_but_isolates_keys_and_applications() {
        let app = ResourceCollection::new();
        assert!(app.bind("").is_err());
        let fruit = app.bind("fruit").unwrap();
        let reader = app.clone().bind("fruit").unwrap();
        let other = app.bind("vegetable").unwrap();
        fruit.set("label", b"apple".as_slice()).unwrap();
        assert_eq!(reader.get("label").unwrap(), Some(b"apple".to_vec()));
        assert_eq!(other.get("label").unwrap(), None);
        fruit.set("label", b"pear".to_vec()).unwrap();
        assert_eq!(reader.get("label").unwrap(), Some(b"pear".to_vec()));
        assert_eq!(fruit.unset("label").unwrap(), Some(b"pear".to_vec()));
        assert_eq!(reader.get("label").unwrap(), None);
        assert_eq!(app.bind("fruit").unwrap().key(), "fruit");
        assert_eq!(
            ResourceCollection::new()
                .bind("fruit")
                .unwrap()
                .get("label")
                .unwrap(),
            None
        );
    }

    #[test]
    fn resource_deadlines_are_typed_scoped_and_explicit_time() {
        use std::time::{Duration, UNIX_EPOCH};
        let state = ResourceCollection::new();
        let binding = state.bind("fruit").unwrap();
        let sibling = state.bind("fruit").unwrap();
        let other = state.bind("other").unwrap();
        let start = UNIX_EPOCH + Duration::from_secs(100);
        binding.set("color", b"red".as_slice()).unwrap();
        binding
            .set_expiry_after("color", start, Duration::from_secs(5))
            .unwrap();
        assert_eq!(
            sibling
                .get_at("color", start + Duration::from_secs(4))
                .unwrap(),
            Some(b"red".to_vec())
        );
        assert_eq!(
            sibling
                .get_at("color", start + Duration::from_secs(5))
                .unwrap(),
            None
        );
        assert_eq!(other.get("color").unwrap(), None);
        binding.set_expiry_at("absent", start).unwrap();
        assert_eq!(
            binding
                .get_at("absent", start - Duration::from_secs(1))
                .unwrap(),
            None
        );
        assert_eq!(
            binding.set_expiry_after("x", start, Duration::MAX),
            Err(super::CollectionError::ExpiryOutOfRange)
        );
    }
}

/// Transaction-local view of a shared GLOBAL namespace.
#[derive(Debug, Clone)]
pub struct GlobalBinding {
    store: CollectionStore,
}

fn global_storage_key(scope: &str, name: &str) -> StorageKey {
    if scope.is_empty() {
        StorageKey::Legacy(Collection::Global, name.to_owned())
    } else {
        StorageKey::ScopedGlobal(scope.to_owned(), name.to_owned())
    }
}

impl GlobalBinding {
    /// Read a SESSION member in a selected synthetic label scope.
    pub(crate) fn get_session_for(
        &self,
        scope: &str,
        name: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store
            .get_global_key(StorageKey::ScopedSession(scope.to_owned(), name.to_owned()))
    }

    /// Write a SESSION member in a selected synthetic label scope.
    pub(crate) fn set_session_for(
        &self,
        scope: &str,
        name: &str,
        value: Vec<u8>,
    ) -> Result<(), CollectionError> {
        self.store.store_or_update_global_key(
            StorageKey::ScopedSession(scope.to_owned(), name.to_owned()),
            value,
        )
    }

    pub(crate) fn get_session(&self, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store
            .get_global_key(StorageKey::UnboundSession(name.to_owned()))
    }

    pub(crate) fn set_session(&self, name: &str, value: Vec<u8>) -> Result<(), CollectionError> {
        self.store
            .store_or_update_global_key(StorageKey::UnboundSession(name.to_owned()), value)
    }

    pub(crate) fn delete_session(&self, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store
            .delete_global_key(StorageKey::UnboundSession(name.to_owned()))
    }

    /// Set the member deadline in a literal scope; absent members become empty expiring entries.
    pub fn set_expiry_at(
        &self,
        scope: &str,
        name: &str,
        deadline: SystemTime,
    ) -> Result<(), CollectionError> {
        self.store
            .set_scoped_expiry_at(global_storage_key(scope, name), deadline)
    }
    /// Set expiry relative to an explicit instant, rejecting clock overflow.
    pub fn set_expiry_after(
        &self,
        scope: &str,
        name: &str,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        self.store
            .set_scoped_expiry_after(global_storage_key(scope, name), now, ttl)
    }
    /// Read at an explicit instant. Equality expires and removes the entry.
    pub fn get_at(
        &self,
        scope: &str,
        name: &str,
        now: SystemTime,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store
            .get_scoped_at(global_storage_key(scope, name), now)
    }
    pub(crate) fn set_rule_expiry_after(
        &self,
        scope: &str,
        name: &str,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        self.store
            .set_scoped_expiry_after(global_storage_key(scope, name), now, ttl)
    }
    /// Read a GLOBAL variable as bytes.
    pub fn get(&self, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.get_for("", name)
    }

    /// Read a variable in the literal initcol key namespace.
    pub fn get_for(&self, scope: &str, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store.get_global_key(global_storage_key(scope, name))
    }

    /// Create a variable only if it is absent.
    pub fn create(
        &self,
        name: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.create_for("", &name.into(), value)
    }

    /// Create a scoped variable only when absent. Empty scope is the legacy
    /// unscoped namespace. Scope and member may contain any Rust string,
    /// including NUL; an empty member is permitted.
    pub fn create_for(
        &self,
        scope: &str,
        name: &str,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.store
            .store_global_key(global_storage_key(scope, name), value)
    }

    /// Replace a present variable; return false if it does not exist.
    pub fn update(&self, name: &str, value: impl Into<Vec<u8>>) -> Result<bool, CollectionError> {
        self.update_for("", name, value)
    }

    /// Replace a present scoped variable; return false if absent.
    pub fn update_for(
        &self,
        scope: &str,
        name: &str,
        value: impl Into<Vec<u8>>,
    ) -> Result<bool, CollectionError> {
        self.store
            .update_global_key(global_storage_key(scope, name), value)
    }

    /// Insert or replace a variable.
    pub fn set(
        &self,
        name: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.set_for("", name, value)
    }

    /// Set a variable in the literal initcol key namespace.
    pub fn set_for(
        &self,
        scope: &str,
        name: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.store
            .store_or_update_global_key(global_storage_key(scope, &name.into()), value)
    }

    /// Delete a variable and return its previous value, if any.
    pub fn delete(&self, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.delete_for("", name)
    }

    /// Delete a scoped variable and return its previous bytes exactly once.
    pub fn delete_for(&self, scope: &str, name: &str) -> Result<Option<Vec<u8>>, CollectionError> {
        self.store
            .delete_global_key(global_storage_key(scope, name))
    }
}

#[cfg(test)]
mod global_binding_tests {
    use super::GlobalCollection;

    #[test]
    fn literal_scopes_isolate_the_same_variable_in_one_runtime_store() {
        let store = GlobalCollection::new();
        let binding = store.bind();
        binding.set_for("fruit", "color", b"red".to_vec()).unwrap();
        binding
            .set_for("vehicle", "color", b"blue".to_vec())
            .unwrap();

        assert_eq!(
            binding.get_for("fruit", "color").unwrap(),
            Some(b"red".to_vec())
        );
        assert_eq!(
            binding.get_for("vehicle", "color").unwrap(),
            Some(b"blue".to_vec())
        );
        assert_eq!(binding.get_for("other", "color").unwrap(), None);
        assert_eq!(
            GlobalCollection::new()
                .bind()
                .get_for("fruit", "color")
                .unwrap(),
            None
        );
    }

    #[test]
    fn global_deadlines_keep_scope_and_member_bytes_independent() {
        use std::time::{Duration, UNIX_EPOCH};
        let store = GlobalCollection::new();
        let tx = store.bind();
        let now = UNIX_EPOCH + Duration::from_secs(500);
        tx.set_for("fruit\0a", "color\0x", b"red".as_slice())
            .unwrap();
        tx.set_for("fruit", "color\0x", b"blue".as_slice()).unwrap();
        tx.set_expiry_after("fruit\0a", "color\0x", now, Duration::from_secs(2))
            .unwrap();
        assert_eq!(
            tx.get_at("fruit\0a", "color\0x", now + Duration::from_secs(1))
                .unwrap(),
            Some(b"red".to_vec())
        );
        assert_eq!(
            tx.get_for("fruit", "color\0x").unwrap(),
            Some(b"blue".to_vec())
        );
        assert_eq!(
            tx.get_at("fruit\0a", "color\0x", now + Duration::from_secs(2))
                .unwrap(),
            None
        );
        assert_eq!(
            tx.set_expiry_after("s", "m", now, Duration::MAX),
            Err(super::CollectionError::ExpiryOutOfRange)
        );
    }

    #[test]
    fn scoped_crud_preserves_empty_values_and_legacy_namespace() {
        let global = GlobalCollection::new();
        let a = global.bind();
        let b = global.bind();
        assert_eq!(a.update_for("fruit", "color", b"x".as_slice()), Ok(false));
        a.create_for("fruit", "color", b"".as_slice()).unwrap();
        a.create_for("fruit", "color", b"ignored".as_slice())
            .unwrap();
        assert_eq!(b.get_for("fruit", "color").unwrap(), Some(vec![]));
        assert_eq!(a.get("color").unwrap(), None);
        assert!(b.update_for("fruit", "color", b"red".as_slice()).unwrap());
        assert_eq!(a.get_for("fruit", "color").unwrap(), Some(b"red".to_vec()));
        assert_eq!(
            a.delete_for("fruit", "color").unwrap(),
            Some(b"red".to_vec())
        );
        assert_eq!(b.delete_for("fruit", "color").unwrap(), None);
        a.create_for("fruit", "color", b"new".as_slice()).unwrap();
        assert_eq!(b.get_for("fruit", "color").unwrap(), Some(b"new".to_vec()));
    }

    #[test]
    fn scoped_and_legacy_names_with_nul_never_alias() {
        let global = GlobalCollection::new();
        let tx = global.bind();
        tx.set("fruit\0color", b"legacy".as_slice()).unwrap();
        tx.set_for("fruit", "color", b"scoped".as_slice()).unwrap();
        assert_eq!(tx.get("fruit\0color").unwrap(), Some(b"legacy".to_vec()));
        assert_eq!(
            tx.get_for("fruit", "color").unwrap(),
            Some(b"scoped".to_vec())
        );
        assert!(
            tx.update_for("fruit", "color", b"new scoped".as_slice())
                .unwrap()
        );
        assert_eq!(tx.get("fruit\0color").unwrap(), Some(b"legacy".to_vec()));
        assert_eq!(
            tx.delete_for("fruit", "color").unwrap(),
            Some(b"new scoped".to_vec())
        );
        assert_eq!(tx.get("fruit\0color").unwrap(), Some(b"legacy".to_vec()));
        assert_eq!(tx.delete("fruit\0color").unwrap(), Some(b"legacy".to_vec()));
        assert_eq!(tx.get_for("fruit", "color").unwrap(), None);
        tx.create_for("scope\0tail", "member\0name", b"nul scoped".as_slice())
            .unwrap();
        assert_eq!(
            tx.get_for("scope\0tail", "member\0name").unwrap(),
            Some(b"nul scoped".to_vec())
        );
    }
}

impl CollectionStore {
    /// Enumerate live legacy IP keys in a bound namespace. Presence includes
    /// entries whose stored value is empty, matching exact `get` semantics.
    pub(crate) fn ip_members(&self, namespace: &str) -> Result<Vec<String>, CollectionError> {
        let prefix = ip_storage_key(namespace, "");
        let now = SystemTime::now();
        let values = self
            .values
            .read()
            .map_err(|_| CollectionError::LockPoisoned)?;
        Ok(values
            .keys()
            .filter_map(|key| match key {
                StorageKey::Legacy(Collection::Ip, name) if name.starts_with(&prefix) => {
                    let live = values
                        .get(key)
                        .is_some_and(|entry| !entry.expires_at.is_some_and(|d| now >= d));
                    live.then(|| name[prefix.len()..].to_owned())
                }
                _ => None,
            })
            .collect())
    }
    pub(crate) fn set_unbound_resource(
        &self,
        member: &str,
        value: Vec<u8>,
    ) -> Result<(), CollectionError> {
        self.store_or_update_global_key(StorageKey::UnboundResource(member.to_owned()), value)
    }

    pub(crate) fn add_unbound_resource_numeric(
        &self,
        member: &str,
        operand: &[u8],
    ) -> Result<(), CollectionError> {
        let delta = decimal_prefix(operand).ok_or(CollectionError::InvalidNumericValue)?;
        let storage_key = StorageKey::UnboundResource(member.to_owned());
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        let entry = values.entry(storage_key).or_insert(Entry {
            value: None,
            expires_at: None,
        });
        let current = entry.value.as_deref().and_then(decimal_prefix).unwrap_or(0);
        entry.value = Some(
            current
                .checked_add(delta)
                .ok_or(CollectionError::NumericOverflow)?
                .to_string()
                .into_bytes(),
        );
        Ok(())
    }

    pub(crate) fn get_unbound_resource(
        &self,
        member: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.get_global_key(StorageKey::UnboundResource(member.to_owned()))
    }

    pub(crate) fn unset_unbound_resource(&self, member: &str) -> Result<(), CollectionError> {
        self.values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?
            .remove(&StorageKey::UnboundResource(member.to_owned()));
        Ok(())
    }

    fn add_resource_numeric(
        &self,
        key: &str,
        member: &str,
        delta: i64,
    ) -> Result<(), CollectionError> {
        let storage_key = StorageKey::ScopedResource(key.to_owned(), member.to_owned());
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        let entry = values.entry(storage_key).or_insert(Entry {
            value: None,
            expires_at: None,
        });
        // Native ModSecurity treats absent, empty, or nonnumeric values as zero.
        let current = entry.value.as_deref().and_then(decimal_prefix).unwrap_or(0);
        let result = current
            .checked_add(delta)
            .ok_or(CollectionError::NumericOverflow)?;
        entry.value = Some(result.to_string().into_bytes());
        Ok(())
    }

    fn set_scoped_expiry_at(
        &self,
        key: StorageKey,
        deadline: SystemTime,
    ) -> Result<(), CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        values
            .entry(key)
            .or_insert(Entry {
                value: None,
                expires_at: None,
            })
            .expires_at = Some(deadline);
        Ok(())
    }
    fn get_scoped_at(
        &self,
        key: StorageKey,
        now: SystemTime,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        if values
            .get(&key)
            .is_some_and(|e| e.expires_at.is_some_and(|d| now >= d))
        {
            values.remove(&key);
            return Ok(None);
        }
        Ok(values.get(&key).and_then(|e| e.value.clone()))
    }
    pub(crate) fn set_scoped_expiry_after(
        &self,
        key: StorageKey,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        let deadline = now
            .checked_add(ttl)
            .ok_or(CollectionError::ExpiryOutOfRange)?;
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        values
            .entry(key)
            .or_insert(Entry {
                value: None,
                expires_at: None,
            })
            .expires_at = Some(deadline);
        Ok(())
    }
    pub(crate) fn get_resource(
        &self,
        key: &str,
        member: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.get_global_key(StorageKey::ScopedResource(
            key.to_owned(),
            member.to_owned(),
        ))
    }
    fn get_global_key(&self, key: StorageKey) -> Result<Option<Vec<u8>>, CollectionError> {
        self.values
            .read()
            .map_err(|_| CollectionError::LockPoisoned)
            .map(|values| {
                values
                    .get(&key)
                    .filter(|entry| !entry.expires_at.is_some_and(|d| SystemTime::now() >= d))
                    .and_then(|entry| entry.value.clone())
            })
    }

    fn store_global_key(
        &self,
        key: StorageKey,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?
            .entry(key)
            .or_insert_with(|| Entry {
                value: Some(value.into()),
                expires_at: None,
            });
        Ok(())
    }

    fn update_global_key(
        &self,
        key: StorageKey,
        value: impl Into<Vec<u8>>,
    ) -> Result<bool, CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        if let Some(entry) = values.get_mut(&key) {
            entry.value = Some(value.into());
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn store_or_update_global_key(
        &self,
        key: StorageKey,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        if let Some(entry) = values.get_mut(&key) {
            entry.value = Some(value.into());
        } else {
            values.insert(
                key,
                Entry {
                    value: Some(value.into()),
                    expires_at: None,
                },
            );
        }
        Ok(())
    }

    fn delete_global_key(&self, key: StorageKey) -> Result<Option<Vec<u8>>, CollectionError> {
        self.values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)
            .map(|mut values| values.remove(&key).and_then(|entry| entry.value))
    }

    /// Return the value for an exact collection/key pair, if present.
    pub fn get(
        &self,
        collection: Collection,
        key: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.values
            .read()
            .map_err(|_| CollectionError::LockPoisoned)
            .map(|values| {
                values
                    .get(&legacy_storage_key(collection, key))
                    .filter(|entry| !entry.expires_at.is_some_and(|d| SystemTime::now() >= d))
                    .and_then(|entry| entry.value.clone())
            })
    }

    /// Insert only when absent, matching backend `store` semantics.
    pub fn store(
        &self,
        collection: Collection,
        key: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        self.values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?
            .entry(legacy_storage_key(collection, &key.into()))
            .or_insert_with(|| Entry {
                value: Some(value.into()),
                expires_at: None,
            });
        Ok(())
    }

    /// Replace the value only when present; return whether it existed.
    pub fn update_first(
        &self,
        collection: Collection,
        key: &str,
        value: impl Into<Vec<u8>>,
    ) -> Result<bool, CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        if let Some(previous) = values.get_mut(&legacy_storage_key(collection, key)) {
            previous.value = Some(value.into());
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Replace if present or insert otherwise, matching `storeOrUpdateFirst`.
    pub fn store_or_update(
        &self,
        collection: Collection,
        key: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<(), CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        let id = legacy_storage_key(collection, &key.into());
        if let Some(entry) = values.get_mut(&id) {
            entry.value = Some(value.into());
        } else {
            values.insert(
                id,
                Entry {
                    value: Some(value.into()),
                    expires_at: None,
                },
            );
        }
        Ok(())
    }

    /// Set an absolute per-key expiry deadline. The key is created as an empty
    /// expiring entry when absent, as in v3.0.17; it has no readable value.
    pub fn set_expiry_at(
        &self,
        collection: Collection,
        key: impl Into<String>,
        deadline: SystemTime,
    ) -> Result<(), CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        values
            .entry(legacy_storage_key(collection, &key.into()))
            .or_insert(Entry {
                value: None,
                expires_at: None,
            })
            .expires_at = Some(deadline);
        Ok(())
    }

    /// Set expiry relative to `now`, returning an error instead of overflowing.
    pub fn set_expiry_after(
        &self,
        collection: Collection,
        key: impl Into<String>,
        now: SystemTime,
        ttl: Duration,
    ) -> Result<(), CollectionError> {
        let deadline = now
            .checked_add(ttl)
            .ok_or(CollectionError::ExpiryOutOfRange)?;
        self.set_expiry_at(collection, key, deadline)
    }

    /// Read using a supplied clock instant (deadline is expired at equality).
    pub fn get_at(
        &self,
        collection: Collection,
        key: &str,
        now: SystemTime,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        let mut values = self
            .values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)?;
        let id = legacy_storage_key(collection, key);
        let expired = values
            .get(&id)
            .is_some_and(|e| e.expires_at.is_some_and(|d| now >= d));
        if expired {
            values.remove(&id);
            return Ok(None);
        }
        Ok(values.get(&id).and_then(|e| e.value.clone()))
    }

    /// Delete an exact collection/key pair and return its former value.
    pub fn delete(
        &self,
        collection: Collection,
        key: &str,
    ) -> Result<Option<Vec<u8>>, CollectionError> {
        self.values
            .write()
            .map_err(|_| CollectionError::LockPoisoned)
            .map(|mut values| {
                values
                    .remove(&legacy_storage_key(collection, key))
                    .and_then(|entry| entry.value)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_session_scopes_are_typed_and_isolated_from_unbound_route() {
        let store = CollectionStore::default();
        let binding = GlobalBinding { store };
        binding.set_session("color", b"legacy".to_vec()).unwrap();
        binding
            .set_session_for("label-a", "color", b"red".to_vec())
            .unwrap();
        binding
            .set_session_for("label-b", "color", b"blue".to_vec())
            .unwrap();
        assert_eq!(
            binding.get_session("color").unwrap(),
            Some(b"legacy".to_vec())
        );
        assert_eq!(
            binding.get_session_for("label-a", "color").unwrap(),
            Some(b"red".to_vec())
        );
        assert_eq!(
            binding.get_session_for("label-b", "color").unwrap(),
            Some(b"blue".to_vec())
        );
        assert_eq!(binding.get_session_for("missing", "color").unwrap(), None);
    }

    #[test]
    fn ip_storage_identity_ascii_folds_the_complete_key() {
        let store = CollectionStore::default();
        store
            .store(Collection::Ip, "Fruit::Orchard::Pear", b"first".as_slice())
            .unwrap();
        assert_eq!(
            store.get(Collection::Ip, "fruit::orchard::pear").unwrap(),
            Some(b"first".to_vec())
        );
        store
            .store_or_update(
                Collection::Ip,
                "FRUIT::ORCHARD::PEAR",
                b"updated".as_slice(),
            )
            .unwrap();
        assert_eq!(
            store.get(Collection::Ip, "Fruit::Orchard::Pear").unwrap(),
            Some(b"updated".to_vec())
        );
        assert_eq!(
            store.get(Collection::Ip, "fruit::orchard::plum").unwrap(),
            None
        );
    }

    #[test]
    fn global_binding_reads_creates_updates_and_deletes_exact_variables_across_transactions() {
        let namespace = GlobalCollection::new();
        let first_transaction = namespace.bind();
        let fresh_transaction = namespace.bind();

        assert_eq!(first_transaction.get("counter").unwrap(), None);
        assert!(
            !first_transaction
                .update("counter", b"0".as_slice())
                .unwrap()
        );
        first_transaction
            .create("counter", b"1".as_slice())
            .unwrap();
        first_transaction
            .create("counter", b"ignored".as_slice())
            .unwrap();
        first_transaction
            .create("Counter", b"separate".as_slice())
            .unwrap();
        assert_eq!(
            fresh_transaction.get("counter").unwrap(),
            Some(b"1".to_vec())
        );
        assert_eq!(
            fresh_transaction.get("Counter").unwrap(),
            Some(b"separate".to_vec())
        );
        assert!(
            fresh_transaction
                .update("counter", b"2".as_slice())
                .unwrap()
        );
        assert_eq!(
            first_transaction.get("counter").unwrap(),
            Some(b"2".to_vec())
        );
        assert_eq!(
            fresh_transaction.delete("counter").unwrap(),
            Some(b"2".to_vec())
        );
        assert_eq!(first_transaction.get("counter").unwrap(), None);
        assert_eq!(fresh_transaction.delete("counter").unwrap(), None);
        assert_eq!(
            namespace.bind().get("Counter").unwrap(),
            Some(b"separate".to_vec())
        );

        let isolated = GlobalCollection::new();
        assert_eq!(isolated.bind().get("Counter").unwrap(), None);
    }

    #[test]
    fn round_trips_isolates_collection_and_key_and_handles_empty_bytes() {
        let store = CollectionStore::default();
        assert_eq!(store.get(Collection::Ip, "a").unwrap(), None);
        store.store(Collection::Ip, "a", b"".as_slice()).unwrap();
        store.store(Collection::Ip, "b", b"two".as_slice()).unwrap();
        store
            .store(Collection::Global, "a", b"other".as_slice())
            .unwrap();
        assert_eq!(store.get(Collection::Ip, "a").unwrap(), Some(vec![]));
        assert_eq!(
            store.get(Collection::Ip, "b").unwrap(),
            Some(b"two".to_vec())
        );
        assert_eq!(
            store.get(Collection::Global, "a").unwrap(),
            Some(b"other".to_vec())
        );
    }

    #[test]
    fn store_update_delete_edge_and_error_paths() {
        let store = CollectionStore::default();
        store
            .store(Collection::Resource, "k", b"first".as_slice())
            .unwrap();
        store
            .store(Collection::Resource, "k", b"ignored".as_slice())
            .unwrap();
        assert_eq!(
            store.get(Collection::Resource, "k").unwrap(),
            Some(b"first".to_vec())
        );
        assert!(
            !store
                .update_first(Collection::Resource, "missing", b"x".as_slice())
                .unwrap()
        );
        assert!(
            store
                .update_first(Collection::Resource, "k", b"updated".as_slice())
                .unwrap()
        );
        assert_eq!(
            store.delete(Collection::Resource, "k").unwrap(),
            Some(b"updated".to_vec())
        );
        assert_eq!(store.delete(Collection::Resource, "k").unwrap(), None);
        store
            .store_or_update(Collection::Resource, "k", b"new".as_slice())
            .unwrap();
        assert_eq!(
            store.get(Collection::Resource, "k").unwrap(),
            Some(b"new".to_vec())
        );
    }

    #[test]
    fn clones_share_across_transactions_but_instances_are_isolated() {
        let engine = CollectionStore::default();
        let tx_one = engine.clone();
        let tx_two = engine.clone();
        let other_engine = CollectionStore::default();
        tx_one
            .store(Collection::Ip, "192.0.2.1", b"v".as_slice())
            .unwrap();
        assert_eq!(
            tx_two.get(Collection::Ip, "192.0.2.1").unwrap(),
            Some(b"v".to_vec())
        );
        assert_eq!(other_engine.get(Collection::Ip, "192.0.2.1").unwrap(), None);
    }

    #[test]
    fn expiry_boundary_mutation_deletion_and_recreation() {
        let store = CollectionStore::default();
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let deadline = start + Duration::from_secs(10);
        store
            .store(Collection::Ip, "k", b"initial".as_slice())
            .unwrap();
        store.set_expiry_at(Collection::Ip, "k", deadline).unwrap();
        assert_eq!(
            store
                .get_at(Collection::Ip, "k", deadline - Duration::from_secs(1))
                .unwrap(),
            Some(b"initial".to_vec())
        );
        assert_eq!(store.get_at(Collection::Ip, "k", deadline).unwrap(), None);
        assert_eq!(
            store
                .get_at(Collection::Ip, "k", deadline + Duration::from_secs(1))
                .unwrap(),
            None
        );

        store
            .store(Collection::Ip, "k", b"fresh".as_slice())
            .unwrap();
        assert_eq!(
            store.get_at(Collection::Ip, "k", deadline).unwrap(),
            Some(b"fresh".to_vec())
        );
        store
            .set_expiry_after(Collection::Ip, "k", start, Duration::from_secs(10))
            .unwrap();
        assert!(
            store
                .update_first(Collection::Ip, "k", b"updated".as_slice())
                .unwrap()
        );
        assert_eq!(store.get_at(Collection::Ip, "k", deadline).unwrap(), None);
        store
            .store_or_update(Collection::Ip, "k", b"recreated".as_slice())
            .unwrap();
        assert_eq!(
            store.get_at(Collection::Ip, "k", deadline).unwrap(),
            Some(b"recreated".to_vec())
        );
        assert_eq!(
            store.delete(Collection::Ip, "k").unwrap(),
            Some(b"recreated".to_vec())
        );
    }

    #[test]
    fn expiry_can_be_set_before_value_and_overflow_is_reported() {
        let store = CollectionStore::default();
        let start = SystemTime::UNIX_EPOCH;
        store
            .set_expiry_at(
                Collection::Resource,
                "pending",
                start + Duration::from_secs(2),
            )
            .unwrap();
        store
            .store(Collection::Resource, "pending", b"later".as_slice())
            .unwrap();
        assert_eq!(
            store
                .get_at(
                    Collection::Resource,
                    "pending",
                    start + Duration::from_secs(2)
                )
                .unwrap(),
            None
        );
        assert_eq!(
            store.set_expiry_after(Collection::Ip, "overflow", start, Duration::MAX),
            Err(CollectionError::ExpiryOutOfRange)
        );
    }

    #[test]
    fn bound_expiry_is_shared_by_clones_and_fresh_transaction_bindings() {
        let resource = ResourceCollection::new();
        let first_tx = resource.bind("fruit").unwrap();
        let clone = first_tx.clone();
        let second_tx = resource.bind("fruit").unwrap();
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let deadline = start + Duration::from_secs(5);
        first_tx.set("label", b"pear".as_slice()).unwrap();
        clone.set_expiry_at("label", deadline).unwrap();
        assert_eq!(second_tx.get_at("label", deadline).unwrap(), None);
        assert_eq!(clone.get("label").unwrap(), None);
    }

    #[test]
    fn bound_expiry_preserves_update_and_delete_interactions() {
        let resource = ResourceCollection::new();
        let binding = resource.bind("fruit").unwrap();
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let deadline = start + Duration::from_secs(5);
        binding.set("label", b"pear".as_slice()).unwrap();
        binding.set_expiry_at("label", deadline).unwrap();
        binding.set("label", b"plum".as_slice()).unwrap();
        // Updating the value preserves the existing expiry metadata.
        assert_eq!(binding.get_at("label", deadline).unwrap(), None);
        binding.set("label", b"plum".as_slice()).unwrap();
        assert_eq!(binding.unset("label").unwrap(), Some(b"plum".to_vec()));
        binding.set("label", b"fresh".as_slice()).unwrap();
        assert_eq!(
            binding.get_at("label", deadline).unwrap(),
            Some(b"fresh".to_vec())
        );
    }

    #[test]
    fn bound_expiry_reports_poisoned_store_lock() {
        let resource = ResourceCollection::new();
        let binding = resource.bind("fruit").unwrap();
        let store = resource.store.clone();
        let _ = std::thread::spawn(move || {
            let _guard = store.values.write().unwrap();
            panic!("intentional lock poisoning for error-path test");
        })
        .join();
        assert_eq!(
            binding.get_at("label", SystemTime::UNIX_EPOCH),
            Err(CollectionError::LockPoisoned)
        );
        assert_eq!(
            binding.set_expiry_at("label", SystemTime::UNIX_EPOCH),
            Err(CollectionError::LockPoisoned)
        );
    }

    #[test]
    fn concurrent_atomic_operations_are_visible() {
        let store = CollectionStore::default();
        let threads: Vec<_> = (0..8)
            .map(|n| {
                let store = store.clone();
                std::thread::spawn(move || {
                    let key = n.to_string();
                    store.store(Collection::Ip, &key, key.as_bytes()).unwrap();
                    assert_eq!(
                        store.get(Collection::Ip, &key).unwrap(),
                        Some(key.into_bytes())
                    );
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        for n in 0..8 {
            assert!(store.get(Collection::Ip, &n.to_string()).unwrap().is_some());
        }
    }
}
