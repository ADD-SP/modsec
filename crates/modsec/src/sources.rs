//! Local ordered rule-file loading and relative include expansion.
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

/// One expanded source line and the file/line it originated from.
#[derive(Debug, Clone)]
pub(super) struct SourceLine {
    pub(super) text: String,
    pub(super) path: PathBuf,
    pub(super) line: usize,
}

pub(super) fn load(path: &Path) -> Result<Vec<SourceLine>, SourceError> {
    let mut stack = Vec::new();
    let mut output = Vec::new();
    expand(path, &mut stack, &mut output)?;
    Ok(output)
}

fn expand(
    path: &Path,
    stack: &mut Vec<PathBuf>,
    output: &mut Vec<SourceLine>,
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
    stack.push(canonical.clone());
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("Include") {
            let tokens = super::lexer::lex(line).ok();
            let include = tokens.as_ref().and_then(|tokens| {
                let borrowed: Vec<_> = tokens.iter().collect();
                super::sec_lang::include_line(&borrowed).ok()
            });
            let Some(include) = include else {
                stack.pop();
                return Err(SourceError::RuleAt {
                    path: canonical.clone(),
                    source: super::LoadError::new(index + 1, "invalid Include directive syntax"),
                });
            };
            if include.is_empty() || include.contains('*') || include.contains('?') {
                stack.pop();
                return Err(SourceError::RuleAt {
                    path: canonical.clone(),
                    source: super::LoadError::new(
                        index + 1,
                        "Include requires one literal local path",
                    ),
                });
            }
            let target = canonical
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(include);
            expand(&target, stack, output)?;
        } else {
            output.push(SourceLine {
                text: line.to_owned(),
                path: canonical.clone(),
                line: index + 1,
            });
        }
    }
    stack.pop();
    Ok(())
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
    fn expands_relative_include_at_its_position() {
        let dir = directory();
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(
            dir.join("main.conf"),
            "SecRuleEngine On\nInclude nested/rules.conf\n",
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
            tx.process_request_headers(),
            super::super::Outcome::Deny {
                status: 403,
                rule_id: 9
            }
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
            got[1].path,
            fs::canonicalize(dir.join("a/child.conf")).unwrap()
        );
        assert_eq!(got[1].line, 1);
        assert_eq!(
            got[2].path,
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
        fs::write(dir.join("nested/child.conf"), "# comment\nInclude *.conf\n").unwrap();

        assert!(matches!(
            load(&dir.join("main.conf")),
            Err(SourceError::RuleAt { path, source })
                if path.ends_with("nested/child.conf") && source.line() == 2
        ));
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
}
