//! In-memory, allowlisted logical source resolver for verification fixtures.
//! It never accesses the host filesystem or interprets source text.

use std::collections::{BTreeMap, BTreeSet};

/// Resolution failure without exposing or attempting filesystem access.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolveError {
    /// Name is not a safe relative logical name.
    InvalidName(String),
    /// Name is valid but not in the explicit allowlist.
    OutsideMap(String),
    /// Name is allowed, but no content was supplied.
    Missing(String),
}

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName(name) => write!(f, "invalid logical source name: {name:?}"),
            Self::OutsideMap(name) => {
                write!(f, "logical source is outside the allowlist: {name:?}")
            }
            Self::Missing(name) => write!(
                f,
                "allowlisted logical source has no supplied content: {name:?}"
            ),
        }
    }
}

impl std::error::Error for ResolveError {}

/// Resolves only explicitly allowed names backed by caller-provided memory.
#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    allowed: BTreeSet<String>,
    sources: BTreeMap<String, String>,
    receipts: Vec<String>,
}

impl SourceMap {
    /// Construct a map from allowed logical names and in-memory source contents.
    /// Allowed names may intentionally have no content, yielding `Missing`.
    pub fn new(
        allowed: impl IntoIterator<Item = String>,
        sources: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        Self {
            allowed: allowed.into_iter().collect(),
            sources: sources.into_iter().collect(),
            receipts: Vec::new(),
        }
    }

    /// Resolve one include and append its name to the ordered receipt on success.
    pub fn read(&mut self, name: &str) -> Result<&str, ResolveError> {
        if !valid_name(name) {
            return Err(ResolveError::InvalidName(name.to_owned()));
        }
        if !self.allowed.contains(name) {
            return Err(ResolveError::OutsideMap(name.to_owned()));
        }
        let source = self
            .sources
            .get(name)
            .ok_or_else(|| ResolveError::Missing(name.to_owned()))?;
        self.receipts.push(name.to_owned());
        Ok(source)
    }

    /// Successful reads in exact resolution order.
    pub fn receipts(&self) -> &[String] {
        &self.receipts
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains('\\')
        && name
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && !name.as_bytes().contains(&0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> SourceMap {
        SourceMap::new(
            [
                "rules/main.conf".into(),
                "rules/child.conf".into(),
                "rules/absent.conf".into(),
            ],
            [
                ("rules/main.conf".into(), "include child".into()),
                ("rules/child.conf".into(), "SecRule".into()),
            ],
        )
    }

    #[test]
    fn resolves_allowed_in_memory_sources_and_records_order() {
        let mut map = fixture();
        assert_eq!(map.read("rules/main.conf"), Ok("include child"));
        assert_eq!(map.read("rules/child.conf"), Ok("SecRule"));
        assert_eq!(map.receipts(), ["rules/main.conf", "rules/child.conf"]);
    }

    #[test]
    fn allowed_but_missing_source_fails_without_receipt() {
        let mut map = fixture();
        assert_eq!(
            map.read("rules/absent.conf"),
            Err(ResolveError::Missing("rules/absent.conf".into()))
        );
        assert!(map.receipts().is_empty());
    }

    #[test]
    fn outside_map_and_unsafe_names_are_denied() {
        let mut map = fixture();
        assert_eq!(
            map.read("secret.conf"),
            Err(ResolveError::OutsideMap("secret.conf".into()))
        );
        for name in ["../secret.conf", "/etc/passwd", "rules\\child.conf"] {
            assert!(matches!(map.read(name), Err(ResolveError::InvalidName(_))));
        }
        assert!(map.receipts().is_empty());
    }
}
