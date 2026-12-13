//! Synchronous loading of local SecLang files and their ordered include trees.
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

use crate::{
    ast::{DirectiveKind, RuleSetAst},
    error::{EngineError, ErrorKind, Result},
    seclang::parse,
    source::{Source, SourceMap},
};

/// Parsed configuration and all source bytes, retained for diagnostics and resources.
#[derive(Clone, Debug)]
pub struct LoadedRules {
    /// Directives in expansion order; Include directives are replaced by their contents.
    pub ast: RuleSetAst,
    /// Original bytes and names for every parsed file.
    pub sources: SourceMap,
    /// Directory against which relative resource paths should be resolved.
    pub base_dir: PathBuf,
}

impl LoadedRules {
    /// Resolve a downstream resource path relative to the root configuration directory.
    #[must_use]
    pub fn resource_path(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.base_dir.join(path)
        }
    }
}

/// Load a local SecLang file and recursively expand `Include` directives.
pub fn load(path: impl AsRef<Path>) -> Result<LoadedRules> {
    let path = path.as_ref();
    let base_dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let mut state = Loader {
        sources: SourceMap::default(),
        active: HashSet::new(),
    };
    let ast = state.file(path)?;
    Ok(LoadedRules {
        ast,
        sources: state.sources,
        base_dir,
    })
}

struct Loader {
    sources: SourceMap,
    active: HashSet<PathBuf>,
}
impl Loader {
    fn file(&mut self, path: &Path) -> Result<RuleSetAst> {
        let canonical =
            fs::canonicalize(path).map_err(|e| io_error(path, "opening configuration", e))?;
        if !self.active.insert(canonical.clone()) {
            return Err(EngineError::new(
                ErrorKind::Source,
                format!("include cycle at {}", path.display()),
            ));
        }
        let result = self.file_inner(path);
        self.active.remove(&canonical);
        result
    }
    fn file_inner(&mut self, path: &Path) -> Result<RuleSetAst> {
        let bytes = fs::read(path).map_err(|e| io_error(path, "reading configuration", e))?;
        let id = self
            .sources
            .add(Source::new(path, bytes.clone()))
            .map_err(|e| EngineError::new(ErrorKind::Limit, e.to_string()))?;
        let parsed = parse(id, &bytes).map_err(|e| e.context(format!("in {}", path.display())))?;
        let mut result = RuleSetAst::default();
        for directive in parsed.directives {
            if let DirectiveKind::Generic { name, arguments } = &directive.kind {
                if name.eq_ignore_ascii_case(b"Include") {
                    if arguments.len() != 1 {
                        return Err(EngineError::new(
                            ErrorKind::Directive,
                            "Include requires exactly one path",
                        )
                        .at(directive.span)
                        .context(format!("in {}", path.display())));
                    }
                    let pattern = path
                        .parent()
                        .unwrap_or(Path::new("."))
                        .join(os_path(&arguments[0].cooked)?);
                    let matches = expand(&pattern).map_err(|e| {
                        e.context(format!("Include in {}", path.display()))
                            .at(directive.span)
                    })?;
                    for child in matches {
                        result.directives.extend(
                            self.file(&child)
                                .map_err(|e| {
                                    e.context(format!("included from {}", path.display()))
                                })?
                                .directives,
                        );
                    }
                } else {
                    result.directives.push(directive);
                }
            } else {
                result.directives.push(directive);
            }
        }
        Ok(result)
    }
}

#[cfg(unix)]
fn os_path(bytes: &[u8]) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())))
}
#[cfg(not(unix))]
fn os_path(bytes: &[u8]) -> Result<PathBuf> {
    String::from_utf8(bytes.to_vec())
        .map(PathBuf::from)
        .map_err(|e| {
            EngineError::new(
                ErrorKind::Source,
                "non-UTF-8 include path is unsupported on this platform",
            )
            .with_source(e)
        })
}
fn io_error(path: &Path, action: &str, error: io::Error) -> EngineError {
    EngineError::new(ErrorKind::Source, format!("{action}: {}", path.display())).with_source(error)
}

// Expand shell-style `*`, `?`, and bracket classes in path components, sorting
// each directory's entries lexically to make expansion deterministic.
fn expand(pattern: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = vec![PathBuf::new()];
    for component in pattern.components() {
        use std::path::Component;
        match component {
            Component::RootDir => {
                for p in &mut paths {
                    p.push(Path::new("/"));
                }
            }
            Component::Prefix(prefix) => {
                for p in &mut paths {
                    p.push(prefix.as_os_str());
                }
            }
            Component::CurDir => {
                for p in &mut paths {
                    p.push(".");
                }
            }
            Component::ParentDir => {
                for p in &mut paths {
                    p.push("..");
                }
            }
            Component::Normal(part) => {
                let pat = part.to_string_lossy();
                if !pat.bytes().any(|b| matches!(b, b'*' | b'?' | b'[')) {
                    for p in &mut paths {
                        p.push(part);
                    }
                    continue;
                }
                let mut next = Vec::new();
                for dir in paths {
                    let entries =
                        fs::read_dir(&dir).map_err(|e| io_error(&dir, "expanding Include", e))?;
                    let mut names = entries
                        .filter_map(std::result::Result::ok)
                        .map(|e| e.file_name())
                        .collect::<Vec<_>>();
                    names.sort();
                    for name in names {
                        if wildcard(&pat, &name.to_string_lossy()) {
                            next.push(dir.join(name));
                        }
                    }
                }
                paths = next;
            }
        }
        if paths.is_empty() {
            return Err(EngineError::new(
                ErrorKind::Source,
                format!("Include pattern has no matches: {}", pattern.display()),
            ));
        }
    }
    Ok(paths)
}
fn wildcard(pattern: &str, value: &str) -> bool {
    let p = pattern.as_bytes();
    let v = value.as_bytes();
    fn go(p: &[u8], v: &[u8]) -> bool {
        if p.is_empty() {
            return v.is_empty();
        }
        match p[0] {
            b'*' => (0..=v.len()).any(|n| go(&p[1..], &v[n..])),
            b'?' => !v.is_empty() && go(&p[1..], &v[1..]),
            b'[' => {
                if let Some(end) = p.iter().position(|b| *b == b']') {
                    !v.is_empty() && p[1..end].contains(&v[0]) && go(&p[end + 1..], &v[1..])
                } else {
                    !v.is_empty() && v[0] == b'[' && go(&p[1..], &v[1..])
                }
            }
            ch => !v.is_empty() && ch == v[0] && go(&p[1..], &v[1..]),
        }
    }
    go(p, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "modsec-load-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos())
            ));
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn put(&self, n: &str, s: &str) {
            let p = self.0.join(n);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, s).unwrap();
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn nested_glob_expands_in_stable_order_and_keeps_file_spans() {
        let t = Temp::new();
        t.put("root.conf", "Include sub/*.conf\n");
        t.put("sub/b.conf", "SecAction \"id:2\"\n");
        t.put("sub/a.conf", "SecAction \"id:1\"\n");
        let x = load(t.0.join("root.conf")).unwrap();
        assert_eq!(x.ast.directives.len(), 2);
        assert_eq!(
            x.sources
                .get(x.ast.directives[0].span.source)
                .unwrap()
                .name(),
            t.0.join("sub/a.conf")
        );
        assert_eq!(x.resource_path("data/x"), t.0.join("data/x"));
    }
    #[test]
    fn reports_missing_invalid_cycle_and_parse_with_file_context() {
        let t = Temp::new();
        t.put("missing.conf", "Include absent.conf\n");
        assert_eq!(
            load(t.0.join("missing.conf")).unwrap_err().kind,
            ErrorKind::Source
        );
        t.put("bad.conf", "SecRule X\n");
        let e = load(t.0.join("bad.conf")).unwrap_err();
        assert_eq!(e.kind, ErrorKind::Parse);
        assert!(e.context.iter().any(|s| s.contains("bad.conf")));
        t.put("a.conf", "Include b.conf\n");
        t.put("b.conf", "Include a.conf\n");
        assert!(load(t.0.join("a.conf")).is_err());
    }
}
