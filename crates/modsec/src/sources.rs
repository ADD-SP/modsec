//! Local ordered rule-file loading and include expansion.
use std::{
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
};

/// Failure to read or expand a local rule source.
#[derive(Debug)]
pub enum SourceError {
    /// An operating-system file error, including the path that failed.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// An include cycle was encountered.
    IncludeCycle(PathBuf),
    /// The inline rule syntax could not be loaded.
    Rule(super::LoadError),
    /// A rule syntax error associated with its originating included file.
    RuleAt {
        path: PathBuf,
        source: super::LoadError,
    },
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::IncludeCycle(path) => write!(f, "include cycle at {}", path.display()),
            Self::Rule(error) => error.fmt(f),
            Self::RuleAt { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl Error for SourceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Rule(error) => Some(error),
            Self::RuleAt { source, .. } => Some(source),
            Self::IncludeCycle(_) => None,
        }
    }
}

/// The physical declaration requesting a failed Include read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludeSite {
    /// Containing file's canonical path, or caller-provided memory label.
    pub path: PathBuf,
    /// One-based physical line number.
    pub line: usize,
}

/// Opt-in loading failure retaining the unchanged legacy error.
#[derive(Debug)]
pub struct SourceFailure {
    /// Original error, including its original OS error and failed path.
    pub error: SourceError,
    /// Innermost Include requesting a failed read; absent for root-open errors.
    pub include: Option<Box<IncludeSite>>,
}

impl From<SourceError> for SourceFailure {
    fn from(error: SourceError) -> Self {
        Self {
            error,
            include: None,
        }
    }
}

impl fmt::Display for SourceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(site) = &self.include {
            write!(f, "{}:{}: Include: ", site.path.display(), site.line)?;
        }
        self.error.fmt(f)
    }
}

impl Error for SourceFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}

struct ExpansionContext {
    capture: bool,
    include: Option<Box<IncludeSite>>,
}

impl ExpansionContext {
    fn containing(&mut self, error: SourceError, path: &Path, line: usize) -> SourceError {
        if self.include.is_none() && matches!(error, SourceError::Io { .. }) {
            self.include = Some(Box::new(IncludeSite {
                path: path.to_owned(),
                line,
            }));
        }
        error
    }
}

/// One expanded source line and the file/line it originated from.
#[derive(Debug, Clone)]
pub(super) struct SourceLine {
    pub(super) text: String,
    pub(super) path: PathBuf,
    pub(super) line: usize,
    /// Original byte range of this physical line, excluding its line ending.
    pub(super) bytes: std::ops::Range<usize>,
    /// Exact contents of the physical file (shared by its line records).
    pub(super) source: std::sync::Arc<str>,
    /// Only in-memory references preserve native phrase-file CWD precedence.
    pub(super) memory_reference: bool,
}

impl SourceLine {
    /// Preserve physical CR bytes when rebuilding an expanded document. The
    /// caller supplies LF separators; Include placeholders stay empty.
    pub(super) fn expanded_text(&self) -> &str {
        if self.text.is_empty() && !self.bytes.is_empty() {
            return &self.text;
        }
        let cr_len = self.source[self.bytes.end..]
            .bytes()
            .take_while(|&byte| byte == b'\r')
            .count();
        &self.source[self.bytes.start..self.bytes.end + cr_len]
    }
}

pub(super) struct LoadedSources {
    pub(super) lines: Vec<SourceLine>,
    /// Exact root-file text when no Include directive expanded the input.
    pub(super) direct_source: Option<String>,
    pub(super) reads: Vec<SourceRead>,
}

/// Immutable evidence for one successful file read during Include expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRead {
    /// Path as requested by the root argument or Include directive.
    pub requested_path: PathBuf,
    /// Canonical path actually read.
    pub resolved_path: PathBuf,
    /// Canonical files containing the Include chain, outermost first.
    pub ancestry: Vec<PathBuf>,
    /// Exact UTF-8 bytes consumed by the loader.
    pub bytes: Vec<u8>,
}

impl std::ops::Deref for LoadedSources {
    type Target = [SourceLine];

    fn deref(&self) -> &Self::Target {
        &self.lines
    }
}

#[cfg(test)]
pub(super) fn load(path: &Path) -> Result<LoadedSources, SourceError> {
    load_with_receipt(path, false)
}

#[cfg(test)]
pub(super) fn load_with_receipt(path: &Path, capture: bool) -> Result<LoadedSources, SourceError> {
    load_with_receipt_diagnostic(path, capture).map_err(|failure| failure.error)
}

pub(super) fn load_with_receipt_diagnostic(
    path: &Path,
    capture: bool,
) -> Result<LoadedSources, SourceFailure> {
    let mut context = ExpansionContext {
        capture,
        include: None,
    };
    let result = (|| -> Result<LoadedSources, SourceError> {
        let mut stack = Vec::new();
        let mut output = Vec::new();
        let mut expanded = false;
        let mut root_source = None;
        let mut reads = Vec::new();
        expand(
            path,
            &mut stack,
            &mut output,
            &mut expanded,
            &mut root_source,
            &mut reads,
            &mut context,
        )?;
        let direct_source = if expanded { None } else { root_source };
        Ok(LoadedSources {
            lines: output,
            direct_source,
            reads,
        })
    })();
    result.map_err(|error| SourceFailure {
        error,
        include: context.include,
    })
}

/// Expand an in-memory root while reading ordinary included files from disk.
/// The root identity is diagnostic/include-relative metadata only; its contents
/// are never opened or written.
pub(super) fn load_memory_root(path: &Path, text: &str) -> Result<LoadedSources, SourceError> {
    load_memory_root_with_receipt(path, text, false)
}

pub(super) fn load_memory_root_with_receipt(
    path: &Path,
    text: &str,
    capture: bool,
) -> Result<LoadedSources, SourceError> {
    load_memory_root_with_receipt_diagnostic(path, text, capture).map_err(|failure| failure.error)
}

pub(super) fn load_memory_root_with_receipt_diagnostic(
    path: &Path,
    text: &str,
    capture: bool,
) -> Result<LoadedSources, SourceFailure> {
    let mut context = ExpansionContext {
        capture,
        include: None,
    };
    let result = (|| -> Result<LoadedSources, SourceError> {
        let mut lines = Vec::new();
        let mut reads = Vec::new();
        let backing: std::sync::Arc<str> = std::sync::Arc::from(text);
        let mut offset = 0;
        let mut expanded = false;
        for (index, physical) in text.split_inclusive('\n').enumerate() {
            let line = physical
                .strip_suffix('\n')
                .unwrap_or(physical)
                .trim_end_matches('\r');
            let bytes = offset..offset + line.len();
            offset += physical.len();
            let trimmed = line.trim();
            if trimmed
                .get(..7)
                .is_some_and(|head| head.eq_ignore_ascii_case("Include"))
                && (trimmed.len() == 7
                    || trimmed
                        .as_bytes()
                        .get(7)
                        .is_some_and(u8::is_ascii_whitespace))
            {
                expanded = true;
                let tokens = super::lexer::lex(line).ok();
                let include = tokens
                    .as_ref()
                    .and_then(|tokens| {
                        let borrowed: Vec<_> = tokens.iter().collect();
                        super::sec_lang::include_line(&borrowed).ok()
                    })
                    .map(|value| value.trim_matches('"'))
                    .ok_or_else(|| SourceError::RuleAt {
                        path: path.to_owned(),
                        source: super::LoadError::new(
                            index + 1,
                            "invalid Include directive syntax",
                        ),
                    })?;
                if include.is_empty() || include.contains(['[', ']', '{', '}']) {
                    return Err(SourceError::RuleAt {
                        path: path.to_owned(),
                        source: super::LoadError::new(index + 1, "unsupported Include path"),
                    });
                }
                lines.push(SourceLine {
                    text: String::new(),
                    path: path.to_owned(),
                    line: index + 1,
                    bytes: bytes.clone(),
                    source: backing.clone(),
                    memory_reference: true,
                });
                let base = path.parent().unwrap_or_else(|| Path::new("."));
                let child = Path::new(include);
                let mut stack = Vec::new();
                if include.contains(['*', '?']) {
                    let pattern = Path::new(include);
                    let parts: Vec<_> = pattern.components().collect();
                    if parts.iter().any(|part| {
                        matches!(
                            part,
                            std::path::Component::ParentDir | std::path::Component::Prefix(_)
                        )
                    }) {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: super::LoadError::new(
                                index + 1,
                                "Include wildcard paths support local paths without parent traversal",
                            ),
                        });
                    }
                    let (root, components) = if pattern.is_absolute() {
                        (Path::new("/"), &parts[1..])
                    } else {
                        (Path::new("."), &parts[..])
                    };
                    let mut targets = expand_pattern(root, components)?;
                    if targets.is_empty() && !pattern.is_absolute() && base != Path::new(".") {
                        targets = expand_pattern(base, &parts)?;
                    }
                    if targets.is_empty() {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: super::LoadError::new(
                                index + 1,
                                "Include pattern matched no files",
                            ),
                        });
                    }
                    for target in targets {
                        expand(
                            &target,
                            &mut stack,
                            &mut lines,
                            &mut expanded,
                            &mut None,
                            &mut reads,
                            &mut context,
                        )
                        .map_err(|error| context.containing(error, path, index + 1))?;
                    }
                } else {
                    let from_cwd = Path::new(".").join(child);
                    let target = if child.is_absolute() {
                        child.to_owned()
                    } else if from_cwd.is_file() {
                        from_cwd
                    } else {
                        base.join(child)
                    };
                    expand(
                        &target,
                        &mut stack,
                        &mut lines,
                        &mut expanded,
                        &mut None,
                        &mut reads,
                        &mut context,
                    )
                    .map_err(|error| context.containing(error, path, index + 1))?;
                }
            } else {
                lines.push(SourceLine {
                    text: line.to_owned(),
                    path: path.to_owned(),
                    line: index + 1,
                    bytes,
                    source: backing.clone(),
                    memory_reference: true,
                });
            }
        }
        Ok(LoadedSources {
            lines,
            direct_source: (!expanded).then(|| text.to_owned()),
            reads,
        })
    })();
    result.map_err(|error| SourceFailure {
        error,
        include: context.include,
    })
}

fn expand(
    path: &Path,
    stack: &mut Vec<PathBuf>,
    output: &mut Vec<SourceLine>,
    expanded: &mut bool,
    root_source: &mut Option<String>,
    reads: &mut Vec<SourceRead>,
    context: &mut ExpansionContext,
) -> Result<(), SourceError> {
    let canonical = fs::canonicalize(path).map_err(|source| SourceError::Io {
        path: path.to_owned(),
        source,
    })?;
    if stack.contains(&canonical) {
        return Err(SourceError::IncludeCycle(canonical));
    }
    let text = fs::read_to_string(&canonical).map_err(|source| SourceError::Io {
        path: canonical.clone(),
        source,
    })?;
    if context.capture {
        reads.push(SourceRead {
            requested_path: path.to_owned(),
            resolved_path: canonical.clone(),
            ancestry: stack.clone(),
            bytes: text.as_bytes().to_vec(),
        });
    }
    let physical_source: std::sync::Arc<str> = std::sync::Arc::from(text.as_str());
    if stack.is_empty() {
        *root_source = Some(text.clone());
    }
    stack.push(canonical.clone());
    let mut byte_offset = 0;
    for (index, physical) in text.split_inclusive('\n').enumerate() {
        let line = physical
            .strip_suffix('\n')
            .unwrap_or(physical)
            .trim_end_matches('\r');
        let start = byte_offset;
        let bytes = start..start + line.len();
        byte_offset += physical.len();
        let trimmed = line.trim();
        if trimmed
            .get(..7)
            .is_some_and(|head| head.eq_ignore_ascii_case("Include"))
            && (trimmed.len() == 7
                || trimmed
                    .as_bytes()
                    .get(7)
                    .is_some_and(u8::is_ascii_whitespace))
        {
            *expanded = true;
            // Keep one expanded-source line for the directive so parser line
            // numbers continue to index the source-origin table.
            output.push(SourceLine {
                text: String::new(),
                path: canonical.clone(),
                line: index + 1,
                bytes: bytes.clone(),
                source: physical_source.clone(),
                memory_reference: false,
            });
            let tokens = super::lexer::lex(line).ok();
            let include = tokens.as_ref().and_then(|tokens| {
                let borrowed: Vec<_> = tokens.iter().collect();
                super::sec_lang::include_line(&borrowed).ok()
            });
            let Some(include) = include.map(|value| value.trim_matches('"')) else {
                stack.pop();
                return Err(SourceError::RuleAt {
                    path: canonical.clone(),
                    source: super::LoadError::new(index + 1, "invalid Include directive syntax"),
                });
            };
            if include.is_empty()
                || include.contains('[')
                || include.contains(']')
                || include.contains('{')
                || include.contains('}')
            {
                stack.pop();
                return Err(SourceError::RuleAt {
                    path: canonical.clone(),
                    source: super::LoadError::new(
                        index + 1,
                        "Include supports local paths and filename * or ? only (no classes, braces, or shell expansion)",
                    ),
                });
            }
            let base = canonical.parent().unwrap_or_else(|| Path::new("."));
            if include.contains('*') || include.contains('?') {
                let pattern = Path::new(include);
                let components: Vec<_> = pattern.components().collect();
                if components.is_empty()
                    || components.iter().any(|part| {
                        matches!(
                            part,
                            std::path::Component::ParentDir | std::path::Component::Prefix(_)
                        )
                    })
                {
                    stack.pop();
                    return Err(SourceError::RuleAt {
                        path: canonical.clone(),
                        source: super::LoadError::new(
                            index + 1,
                            "Include wildcard paths support local paths without parent traversal",
                        ),
                    });
                }
                // ModSecurity first interprets a relative Include from the
                // process working directory, then falls back to the including
                // file's directory. Prefer the first location only when the
                // complete pattern has at least one regular-file match.
                let (pattern_root, pattern_components) = if pattern.is_absolute() {
                    (Path::new("/"), &components[1..])
                } else {
                    (Path::new("."), &components[..])
                };
                let mut matches = expand_pattern(pattern_root, pattern_components)?;
                if matches.is_empty() && !pattern.is_absolute() && base != Path::new(".") {
                    matches = expand_pattern(base, &components)?;
                }
                if matches.is_empty() {
                    stack.pop();
                    return Err(SourceError::RuleAt {
                        path: canonical.clone(),
                        source: super::LoadError::new(
                            index + 1,
                            "Include pattern matched no files",
                        ),
                    });
                }
                for target in matches {
                    expand(
                        &target,
                        stack,
                        output,
                        expanded,
                        root_source,
                        reads,
                        context,
                    )?;
                }
            } else {
                let from_cwd = Path::new(".").join(include);
                let target = if from_cwd.is_file() {
                    from_cwd
                } else {
                    base.join(include)
                };
                expand(
                    &target,
                    stack,
                    output,
                    expanded,
                    root_source,
                    reads,
                    context,
                )
                .map_err(|error| context.containing(error, &canonical, index + 1))?;
            }
        } else {
            output.push(SourceLine {
                text: line.to_owned(),
                path: canonical.clone(),
                line: index + 1,
                bytes,
                source: physical_source.clone(),
                memory_reference: false,
            });
        }
    }
    stack.pop();
    Ok(())
}

fn expand_pattern(
    root: &Path,
    components: &[std::path::Component<'_>],
) -> Result<Vec<PathBuf>, SourceError> {
    let mut matches = vec![root.to_owned()];
    for component in components {
        let std::path::Component::Normal(component) = component else {
            continue;
        };
        let segment = component.to_string_lossy();
        let mut next = Vec::new();
        for current in matches {
            if segment.contains(['*', '?']) {
                let entries = match fs::read_dir(&current) {
                    Ok(entries) => entries,
                    Err(source)
                        if matches!(
                            source.kind(),
                            std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                        ) =>
                    {
                        continue;
                    }
                    Err(source) => {
                        return Err(SourceError::Io {
                            path: current.clone(),
                            source,
                        });
                    }
                };
                for entry in entries {
                    let entry = entry.map_err(|source| SourceError::Io {
                        path: current.clone(),
                        source,
                    })?;
                    if entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| wildcard_match(segment.as_bytes(), name.as_bytes()))
                    {
                        next.push(entry.path());
                    }
                }
            } else {
                next.push(current.join(component));
            }
        }
        next.sort();
        matches = next;
    }
    let mut matches: Vec<_> = matches.into_iter().filter(|path| path.is_file()).collect();
    matches.sort();
    Ok(matches)
}

// Byte-oriented filename matcher: `?` matches one byte and `*` any sequence.
fn wildcard_match(pattern: &[u8], text: &[u8]) -> bool {
    let (mut p, mut t, mut star, mut retry) = (0, 0, None, 0);
    while t < text.len() {
        if p < pattern.len() && pattern[p] != b'*' && (pattern[p] == b'?' || pattern[p] == text[t])
        {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == b'*' {
            star = Some(p);
            p += 1;
            retry = t;
        } else if let Some(s) = star {
            retry += 1;
            t = retry;
            p = s + 1;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == b'*' {
        p += 1;
    }
    p == pattern.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        std::env::temp_dir().join(format!("modsec-sources-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn expands_in_memory_root_include_without_materializing_root() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("fruit.conf"),
            "SecComponentSignature \"pear-child\"\n",
        )
        .unwrap();
        let root = dir.join("not-written.conf");
        let loaded = load_memory_root(
            &root,
            "SecComponentSignature \"pear-root\"\nInclude fruit.conf\n",
        )
        .unwrap();
        assert_eq!(
            loaded
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>(),
            [
                "SecComponentSignature \"pear-root\"",
                "",
                "SecComponentSignature \"pear-child\""
            ]
        );
        assert_eq!(
            loaded[2].path,
            fs::canonicalize(dir.join("fruit.conf")).unwrap()
        );
        assert!(!root.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn in_memory_root_include_reports_missing_and_invalid_child_origin() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        let root = dir.join("virtual.conf");
        let missing = match load_memory_root(&root, "Include absent.conf\n") {
            Err(error) => error,
            Ok(_) => panic!("missing child unexpectedly loaded"),
        };
        assert!(matches!(missing, SourceError::Io { path, .. } if path == dir.join("absent.conf")));
        fs::write(dir.join("bad.conf"), "not-a-rule\n").unwrap();
        let loaded = load_memory_root(&root, "Include bad.conf\n").unwrap();
        assert_eq!(
            loaded[1].path,
            fs::canonicalize(dir.join("bad.conf")).unwrap()
        );
        assert_eq!(loaded[1].line, 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn records_leaf_physical_line_byte_ranges_for_lf_and_crlf_in_nested_files() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(dir.join("root.conf"), "Include nested/child.conf\n").unwrap();
        let child = "🍐\r\nSecRuleEngine On\n";
        fs::write(dir.join("nested/child.conf"), child).unwrap();
        let loaded = load(&dir.join("root.conf")).unwrap();
        let rule = loaded.iter().find(|line| line.line == 2).unwrap();
        assert_eq!(&child.as_bytes()[rule.bytes.clone()], b"SecRuleEngine On");
        assert_eq!(
            rule.path,
            fs::canonicalize(dir.join("nested/child.conf")).unwrap()
        );
        assert_eq!(rule.bytes, "🍐\r\n".len()..child.len() - 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expands_relative_include_at_its_position() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\niNcLuDe nested/rules.conf\n",
        )
        .unwrap();
        fs::write(
            dir.join("nested/rules.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9,phase:1,deny\"\n",
        )
        .unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap();
        let mut tx = rules.transaction(super::super::Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::super::Outcome::Deny {
                status: 403,
                rule_id: 9
            }
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn relative_include_prefers_working_directory_then_falls_back_to_parent() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        let cwd_file = std::env::current_dir().unwrap().join(format!(
            "include-{}-{}.conf",
            std::process::id(),
            dir.file_name().unwrap().to_string_lossy()
        ));
        let include_name = cwd_file.file_name().unwrap().to_string_lossy();
        fs::write(
            dir.join("nested/main.conf"),
            format!("Include {include_name}\n"),
        )
        .unwrap();
        fs::write(
            dir.join("nested").join(include_name.as_ref()),
            "SecRuleEngine On\n",
        )
        .unwrap();
        fs::write(&cwd_file, "SecRuleEngine Off\n").unwrap();
        let loaded = load(&dir.join("nested/main.conf")).unwrap();
        assert_eq!(loaded[1].path, fs::canonicalize(&cwd_file).unwrap());
        fs::remove_file(&cwd_file).unwrap();
        fs::write(
            dir.join("nested/main.conf"),
            format!("Include {include_name}\n"),
        )
        .unwrap();
        let loaded = load(&dir.join("nested/main.conf")).unwrap();
        assert_eq!(
            loaded[1].path,
            fs::canonicalize(dir.join("nested").join(include_name.as_ref())).unwrap()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn target_update_for_missing_rule_is_accepted_by_public_loader() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\nSecRuleUpdateTargetById 942100 \"ARGS:password\"\n",
        )
        .unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap();
        assert!(rules.rules.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn malformed_target_update_fails_through_public_loader_at_its_source_line() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\nSecRuleUpdateTargetById 942100 \"ARGS:password\n",
        )
        .unwrap();
        let error = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap_err();
        assert!(matches!(error, SourceError::RuleAt { source, .. }
            if source.line() == 2
                && !source.to_string().contains("target updates are not implemented")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_load_file_executes_relative_absolute_and_digit_paths() {
        let dir = directory();
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(
            dir.join("rules.conf"),
            "SecRuleEngine On\nInclude ./sub/child.conf\n",
        )
        .unwrap();
        fs::write(
            dir.join("sub/child.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:31,phase:1,deny,status:409\"\n",
        )
        .unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("rules.conf"))
            .unwrap();
        let mut tx = rules.transaction(super::super::Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::super::Outcome::Deny {
                status: 409,
                rule_id: 31
            }
        );

        fs::write(dir.join("sub/cycle.conf"), "Include ../sub/cycle.conf\n").unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("sub/cycle.conf")),
            Err(SourceError::IncludeCycle(_))
        ));
        fs::write(dir.join("rules.conf"), "Include 123.conf\n").unwrap();
        fs::write(dir.join("123.conf"), "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:32,phase:1,deny,status:410\"\n").unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("rules.conf"))
            .unwrap();
        let mut tx = rules.transaction(super::super::Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::super::Outcome::Deny {
                status: 410,
                rule_id: 32
            }
        );
        fs::write(
            dir.join("rules.conf"),
            format!("Include {}\n", dir.join("123.conf").display()),
        )
        .unwrap();
        fs::write(dir.join("123.conf"), "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:33,phase:1,deny,status:411\"\n").unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("rules.conf"))
            .unwrap();
        let mut tx = rules.transaction(super::super::Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::super::Outcome::Deny {
                status: 411,
                rule_id: 33
            }
        );
        fs::write(dir.join("with space.conf"), "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:34,phase:1,deny,status:412\"\n").unwrap();
        fs::write(dir.join("rules.conf"), "Include \"with space.conf\"\n").unwrap();
        let rules = super::super::Engine
            .load_file(dir.join("rules.conf"))
            .unwrap();
        let mut tx = rules.transaction(super::super::Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::super::Outcome::Deny {
                status: 412,
                rule_id: 34
            }
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unsupported_include_prefix_is_not_treated_as_include() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("rules.conf"),
            "SecRuleEngine On\nIncludeFoo value\n",
        )
        .unwrap();
        assert!(
            matches!(super::super::Engine.load_file(dir.join("rules.conf")), Err(SourceError::RuleAt { source, .. }) if source.line() == 2)
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reports_missing_files_and_cycles() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.conf"), "Include b.conf\n").unwrap();
        fs::write(dir.join("b.conf"), "Include a.conf\n").unwrap();
        assert!(matches!(
            load(&dir.join("a.conf")),
            Err(SourceError::IncludeCycle(_))
        ));
        assert!(matches!(
            load(&dir.join("absent.conf")),
            Err(SourceError::Io { .. })
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nested_expansion_retains_each_origin_and_line() {
        let dir = directory();
        fs::create_dir_all(dir.join("a")).unwrap();
        fs::write(dir.join("main.conf"), "# root\nInclude a/child.conf\n").unwrap();
        fs::write(
            dir.join("a/child.conf"),
            "SecRuleEngine On\nInclude grand.conf\n",
        )
        .unwrap();
        fs::write(
            dir.join("a/grand.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny\"\n",
        )
        .unwrap();
        let got = load(&dir.join("main.conf")).unwrap();
        assert_eq!(
            got[2].path,
            fs::canonicalize(dir.join("a/child.conf")).unwrap()
        );
        assert_eq!(got[2].line, 1);
        assert_eq!(
            got[4].path,
            fs::canonicalize(dir.join("a/grand.conf")).unwrap()
        );
        assert_eq!(got[2].line, 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn malformed_nested_include_reports_its_origin_and_line() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(dir.join("main.conf"), "Include nested/child.conf\n").unwrap();
        fs::write(dir.join("nested/child.conf"), "# comment\nInclude\n").unwrap();

        assert!(matches!(
            load(&dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source })
                if path.ends_with("nested/child.conf") && source.line() == 2
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expands_local_filename_globs_in_sorted_order() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.conf"), "Include rule?.conf\n").unwrap();
        fs::write(dir.join("ruleb.conf"), "SecRuleEngine On\n").unwrap();
        fs::write(dir.join("rulea.conf"), "SecRuleEngine Off\n").unwrap();
        let lines = load(&dir.join("main.conf")).unwrap();
        assert_eq!(
            lines
                .iter()
                .map(|line| line.text.as_str())
                .collect::<Vec<_>>(),
            ["", "SecRuleEngine Off", "SecRuleEngine On"]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_receipts_preserve_order_paths_ancestry_bytes_and_snapshot() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(
            dir.join("main.conf"),
            "Include nested/child.conf\nInclude nested/*.conf\n",
        )
        .unwrap();
        fs::write(dir.join("nested/child.conf"), "Include empty.conf\n").unwrap();
        fs::write(dir.join("nested/empty.conf"), "").unwrap();
        let (rules, receipts) = super::super::Engine
            .load_file_with_receipt(dir.join("main.conf"))
            .unwrap();
        assert!(rules.rules.is_empty());
        assert_eq!(receipts.len(), 6); // root, child, empty, child, empty, child, empty
        assert_eq!(receipts[0].requested_path, dir.join("main.conf"));
        assert_eq!(
            receipts[0].bytes,
            b"Include nested/child.conf\nInclude nested/*.conf\n"
        );
        let child = fs::canonicalize(dir.join("nested/child.conf")).unwrap();
        let empty = fs::canonicalize(dir.join("nested/empty.conf")).unwrap();
        assert_eq!(receipts[1].resolved_path, child);
        assert_eq!(receipts[1].ancestry, [receipts[0].resolved_path.clone()]);
        assert_eq!(receipts[2].resolved_path, empty);
        assert_eq!(
            receipts[2].ancestry,
            [receipts[0].resolved_path.clone(), child.clone()]
        );
        assert_eq!(receipts[3].resolved_path, child);
        assert_eq!(receipts[5].resolved_path, empty);
        assert!(receipts[2].bytes.is_empty());
        fs::write(dir.join("nested/empty.conf"), "SecRuleEngine On\n").unwrap();
        assert!(
            receipts[2].bytes.is_empty(),
            "receipt is a stable snapshot after file edits"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_receipt_load_errors_do_not_return_partial_receipts() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("missing-root.conf"), "Include absent.conf\n").unwrap();
        assert!(matches!(
            super::super::Engine.load_file_with_receipt(dir.join("missing-root.conf")),
            Err(SourceError::Io { .. })
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expands_wildcard_directory_and_leaf_in_sorted_order_and_repeats_direct_include() {
        let dir = directory();
        let root = dir.join("ordinary-fruit");
        fs::create_dir_all(root.join("apple*garden/pear")).unwrap();
        fs::create_dir_all(root.join("apricot-garden/pear")).unwrap();
        fs::write(
            root.join("main.conf"),
            "Include apple*/pear/rule-?.conf\nInclude apple*/pear/shared.conf\nInclude apple*/pear/shared.conf\n",
        )
        .unwrap();
        fs::write(
            root.join("apple*garden/pear/shared.conf"),
            "SecRuleEngine On\n",
        )
        .unwrap();
        fs::write(
            root.join("apple*garden/pear/rule-a.conf"),
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8801,phase:1,pass,msg:'fruit-apple'\"\n",
        )
        .unwrap();
        fs::write(
            root.join("apple*garden/pear/rule-b.conf"),
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8802,phase:1,pass,msg:'fruit-banana'\"\n",
        )
        .unwrap();
        fs::write(
            root.join("apricot-garden/pear/rule-a.conf"),
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8803,phase:1,pass,msg:'fruit-apricot'\"\n",
        )
        .unwrap();
        let rules = super::super::Engine
            .load_file(root.join("main.conf"))
            .unwrap();
        assert_eq!(
            rules.rules.iter().map(|rule| rule.id).collect::<Vec<_>>(),
            [8801, 8802],
            "wildcard matches load in path order; the unrelated directory is excluded"
        );
        fs::write(
            root.join("duplicate.conf"),
            "Include apple*/pear/once.conf\nInclude apple*/pear/once.conf\n",
        )
        .unwrap();
        fs::write(
            root.join("apple*garden/pear/once.conf"),
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8804,phase:1,pass,msg:'direct-include'\"\n",
        )
        .unwrap();
        let expanded = load(&root.join("duplicate.conf")).unwrap();
        assert_eq!(
            expanded
                .iter()
                .filter(|line| line.text.starts_with("SecRule "))
                .count(),
            2,
            "source expansion preserves repeated includes before compilation"
        );
        assert!(
            super::super::Engine
                .load_file(root.join("duplicate.conf"))
                .is_err(),
            "duplicate conditional SecRule IDs remain rejected; repeated SecRule-include semantics remain a separate gap"
        );
        fs::write(
            root.join("repeated-action.conf"),
            "Include apple*/pear/action.conf\nInclude apple*/pear/action.conf\n",
        )
        .unwrap();
        fs::write(
            root.join("apple*garden/pear/action.conf"),
            "SecAction \"id:8805,phase:1,pass,msg:'repeated-action'\"\n",
        )
        .unwrap();
        let repeated_actions = super::super::Engine
            .load_file(root.join("repeated-action.conf"))
            .unwrap();
        assert_eq!(
            repeated_actions
                .rules
                .iter()
                .map(|rule| rule.id)
                .collect::<Vec<_>>(),
            [8805, 8805],
            "v3.0.17 accepts repeated SecAction IDs from repeated physical includes"
        );
        fs::write(
            root.join("duplicate-action-declarations.conf"),
            "SecAction \"id:8806,phase:1,pass,msg:'first-action'\"\nSecAction \"id:8806,phase:1,pass,msg:'second-action'\"\n",
        )
        .unwrap();
        let duplicate_actions = super::super::Engine
            .load_file(root.join("duplicate-action-declarations.conf"))
            .unwrap();
        assert_eq!(
            duplicate_actions
                .rules
                .iter()
                .map(|rule| rule.id)
                .collect::<Vec<_>>(),
            [8806, 8806],
            "duplicate SecAction IDs in one ordinary source are accepted"
        );
        fs::write(
            root.join("mixed-declaration-kinds.conf"),
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:8807,phase:1,pass,msg:'conditional'\"\nSecAction \"id:8807,phase:1,pass,msg:'action'\"\n",
        )
        .unwrap();
        let mixed = super::super::Engine
            .load_file(root.join("mixed-declaration-kinds.conf"))
            .unwrap();
        assert_eq!(
            mixed.rules.iter().map(|rule| rule.id).collect::<Vec<_>>(),
            [8807, 8807],
            "native v3.0.17 permits a SecAction ID matching a SecRule ID"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expands_absolute_nested_wildcard_in_sorted_rule_order_and_logs_ids() {
        use super::super::{Outcome, Request};
        let dir = directory();
        let tree = dir.join("absolute-fruit");
        fs::create_dir_all(tree.join("apple-tree/pear")).unwrap();
        fs::create_dir_all(tree.join("apple-tree-b/pear")).unwrap();
        fs::write(
            tree.join("main.conf"),
            format!(
                "SecRuleEngine On\nInclude {}/apple*/pear/rule-?.conf\n",
                tree.display()
            ),
        )
        .unwrap();
        for (path, id, label) in [
            ("apple-tree-b/pear/rule-b.conf", 8822, "banana"),
            ("apple-tree/pear/rule-a.conf", 8821, "apple"),
        ] {
            fs::write(tree.join(path), format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log,msg:'fruit-{label}'\"\n")).unwrap();
        }
        let rules = super::super::Engine
            .load_file(tree.join("main.conf"))
            .unwrap();
        assert_eq!(
            rules.rules.iter().map(|rule| rule.id).collect::<Vec<_>>(),
            [8821, 8822]
        );
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [8821, 8822]
        );
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.message.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["fruit-apple", "fruit-banana"]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expands_absolute_leaf_wildcard_in_sorted_rule_order_and_logs_ids() {
        use super::super::{Outcome, Request};
        let dir = directory();
        let tree = dir.join("absolute-leaf-fruit");
        fs::create_dir_all(&tree).unwrap();
        fs::write(
            tree.join("main.conf"),
            format!("SecRuleEngine On\nInclude {}/rule-?.conf\n", tree.display()),
        )
        .unwrap();
        for (name, id, label) in [
            ("rule-b.conf", 8824, "banana"),
            ("rule-a.conf", 8823, "apple"),
        ] {
            fs::write(
                tree.join(name),
                format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log,msg:'fruit-{label}'\"\n"),
            )
            .unwrap();
        }
        let rules = super::super::Engine
            .load_file(tree.join("main.conf"))
            .unwrap();
        assert_eq!(
            rules.rules.iter().map(|rule| rule.id).collect::<Vec<_>>(),
            [8823, 8824]
        );
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [8823, 8824]
        );
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.message.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["fruit-apple", "fruit-banana"]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unmatched_glob_and_shell_forms_fail_at_include_source() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.conf"), "Include missing*.conf\n").unwrap();
        assert!(
            matches!(load(&dir.join("main.conf")), Err(SourceError::RuleAt { source, .. }) if source.line() == 1)
        );
        fs::write(dir.join("main.conf"), "Include absent*/child.conf\n").unwrap();
        assert!(matches!(
            load(&dir.join("main.conf")),
            Err(SourceError::RuleAt { source, .. })
                if source.line() == 1 && source.to_string().contains("matched no files")
        ));
        fs::write(dir.join("main.conf"), "Include $(touch nope)\n").unwrap();
        assert!(load(&dir.join("main.conf")).is_err());
        assert!(!dir.join("nope").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nested_rule_errors_report_included_file_line() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\nInclude child.conf\n",
        )
        .unwrap();
        fs::write(dir.join("child.conf"), "# comment\nBadDirective\n").unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("child.conf") && source.line() == 2
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_load_file_accepts_indented_rule_and_preserves_error_line() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\n  SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n",
        )
        .unwrap();
        let loaded = super::super::Engine.load_file(dir.join("main.conf"));
        assert!(
            loaded.is_ok(),
            "indented valid SecRule must load: {loaded:?}"
        );

        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\n  SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n  BadDirective\n",
        )
        .unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("main.conf") && source.line() == 3
        ));
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\n  SecRule REQUEST_METHOD \\\n    \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n  BadDirective\n",
        )
        .unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("main.conf") && source.line() == 4
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_errors_after_include_keep_parent_and_child_physical_locations() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "Include child.conf\n\nBadDirective\n",
        )
        .unwrap();
        fs::write(dir.join("child.conf"), "# first\n\nBadDirective\n").unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("child.conf") && source.line() == 3
        ));
        fs::write(dir.join("main.conf"), "Include child.conf\nBadDirective\n").unwrap();
        fs::write(dir.join("child.conf"), "SecRuleEngine On\n").unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("main.conf") && source.line() == 2
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn public_load_error_kind_survives_file_mapping_and_causes_remain_chained() {
        use super::super::LoadErrorKind;
        use std::error::Error;

        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("direct.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:no,phase:1,pass\"\n",
        )
        .unwrap();
        let direct = super::super::Engine
            .load_file(dir.join("direct.conf"))
            .unwrap_err();
        let source = direct
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert_eq!(source.kind(), LoadErrorKind::Syntax);

        fs::write(
            dir.join("child.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:no,phase:1,pass\"\n",
        )
        .unwrap();
        fs::write(dir.join("main.conf"), "Include child.conf\n").unwrap();
        let included = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap_err();
        let source = included
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert_eq!(source.kind(), LoadErrorKind::Syntax);
        assert_eq!(source.line(), 1);

        // The included-file wrapper must retain the original typed cause,
        // rather than replacing it with a display-only diagnostic.
        fs::write(
            dir.join("child.conf"),
            "SecRule ARGS \"@validateByteRange 0-300\" \"id:1001,phase:1,pass\"\n",
        )
        .unwrap();
        let ranged = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap_err();
        let source = ranged
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert_eq!(source.kind(), LoadErrorKind::Syntax);
        assert!(source.source().is_some(), "byte-range cause was lost");
        assert!(
            source.diagnostic_range().is_none(),
            "expanded-buffer offset must not be exposed as a child-local range"
        );
        assert!(source.to_string().contains("line 1:"));

        fs::write(dir.join("child.conf"), "SecRule ARGS \"unterminated\n").unwrap();
        let truncated = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap_err();
        let source = truncated
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert_eq!(source.kind(), LoadErrorKind::Syntax);
        assert_eq!(source.line(), 1);
        assert!(source.to_string().contains("line 1:"));

        fs::write(dir.join("direct.conf"), "SecRequestBodyLimit nope\n").unwrap();
        let numeric = super::super::Engine
            .load_file(dir.join("direct.conf"))
            .unwrap_err();
        assert_eq!(
            numeric
                .source()
                .unwrap()
                .downcast_ref::<super::super::LoadError>()
                .unwrap()
                .kind(),
            LoadErrorKind::Configuration
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn included_error_after_multibyte_parent_never_reports_expanded_offset_as_child_offset() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "# 🍐 parent padding\nInclude child.conf\n",
        )
        .unwrap();
        fs::write(
            dir.join("child.conf"),
            "SecRule ARGS \"@validateByteRange 0-300\" \"id:no,phase:1,pass\"\n",
        )
        .unwrap();
        let error = super::super::Engine
            .load_file(dir.join("main.conf"))
            .unwrap_err();
        let source = error
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert!(source.diagnostic_range().is_none());
        assert!(matches!(error, SourceError::RuleAt { path, .. } if path.ends_with("child.conf")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ordinary_file_parse_error_keeps_its_source_range() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("rules.conf"),
            "SecRule REQUEST_METHOD \"@streq POST\n",
        )
        .unwrap();
        let error = super::super::Engine
            .load_file(dir.join("rules.conf"))
            .unwrap_err();
        let source = error
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        assert!(
            source.diagnostic_range().is_some(),
            "an unexpanded source has valid physical byte offsets"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_diagnostics_slice_original_lf_and_crlf_bytes_after_multibyte_prefix() {
        for newline in ["\n", "\r\n"] {
            let dir = directory();
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join("rules.conf");
            let text = format!("# 🍐 label{newline}SecRule REQUEST_METHOD \"@streq POST{newline}");
            fs::write(&path, text.as_bytes()).unwrap();
            let error = super::super::Engine.load_file(&path).unwrap_err();
            let SourceError::RuleAt {
                path: found,
                source,
            } = error
            else {
                panic!("expected RuleAt")
            };
            assert_eq!(found, fs::canonicalize(&path).unwrap());
            assert_eq!(source.line(), 2);
            assert_eq!(source.kind(), super::super::LoadErrorKind::Syntax);
            let range = source.diagnostic_range().expect("parser span");
            let slice = &text.as_bytes()[range.start.byte..range.end.byte];
            assert!(
                slice.is_empty(),
                "unterminated token should be a zero-width EOF span"
            );
            let physical_line_end = text.trim_end_matches(['\r', '\n']).len();
            assert_eq!(range.start.byte, physical_line_end);
            assert_eq!(range.start.line, 2);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn final_line_and_empty_file_load_without_fabricating_ranges() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rules.conf");
        fs::write(&path, b"SecRule REQUEST_METHOD \"unterminated").unwrap();
        let error = super::super::Engine.load_file(&path).unwrap_err();
        let source = error
            .source()
            .unwrap()
            .downcast_ref::<super::super::LoadError>()
            .unwrap();
        let range = source.diagnostic_range().unwrap();
        assert_eq!(range.end.byte, fs::read(&path).unwrap().len());
        fs::write(&path, b"").unwrap();
        assert!(super::super::Engine.load_file(&path).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn continuation_error_maps_to_original_physical_line() {
        let dir = directory();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\n\\\nBadDirective\n",
        )
        .unwrap();
        assert!(matches!(
            super::super::Engine.load_file(dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source }) if path.ends_with("main.conf") && source.line() == 2
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}
