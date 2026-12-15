//! Byte-oriented implementation of the `@pm`, `@pmFromFile` and `@pmf`
//! phrase operators. Patterns are matched case-insensitively using ASCII
//! folding; input and patterns need not be UTF-8.

use std::{error::Error, fmt, fs, path::Path};

/// Failure to compile a phrase set or read a local phrase file.
#[derive(Debug)]
pub enum PhraseError {
    /// A phrase cannot be empty because it would match every input.
    EmptyPhrase,
    /// The pattern source contains no usable phrases.
    NoPhrases,
    /// Reading a phrase file failed.
    Io(std::io::Error),
}

impl fmt::Display for PhraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPhrase => f.write_str("phrase must not be empty"),
            Self::NoPhrases => f.write_str("phrase source contains no phrases"),
            Self::Io(error) => write!(f, "cannot read phrase file: {error}"),
        }
    }
}

impl Error for PhraseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

/// Compiled collection of phrases. The current compact matcher scans each
/// phrase directly; it is immutable and safe to share between transactions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhraseMatcher {
    phrases: Vec<Vec<u8>>,
}

impl PhraseMatcher {
    /// Compile phrases from a whitespace-separated `@pm` operand.
    pub fn compile(operand: &str) -> Result<Self, PhraseError> {
        Self::from_phrases(operand.split_ascii_whitespace().map(str::as_bytes))
    }

    /// Compile phrases without requiring UTF-8 pattern data.
    pub fn from_phrases<I, B>(phrases: I) -> Result<Self, PhraseError>
    where
        I: IntoIterator<Item = B>,
        B: AsRef<[u8]>,
    {
        let mut compiled = Vec::new();
        for phrase in phrases {
            let phrase = phrase.as_ref();
            if phrase.is_empty() {
                return Err(PhraseError::EmptyPhrase);
            }
            compiled.push(phrase.iter().map(u8::to_ascii_lowercase).collect());
        }
        if compiled.is_empty() {
            return Err(PhraseError::NoPhrases);
        }
        Ok(Self { phrases: compiled })
    }

    /// Load one phrase per line from a local file. Blank lines and lines whose
    /// first non-whitespace byte is `#` are ignored.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, PhraseError> {
        let path = path.as_ref();
        let contents = fs::read(path).map_err(PhraseError::Io)?;
        Self::from_file_contents(&contents)
    }

    /// Compile a phrase matcher and retain the exact bytes read from its file.
    /// The receipt is returned from the same read used for compilation; the
    /// file is never reopened to construct it.
    pub fn from_file_with_receipt(
        path: impl AsRef<Path>,
    ) -> Result<(Self, PhraseResourceReceipt), PhraseError> {
        let path = path.as_ref();
        let contents = fs::read(path).map_err(PhraseError::Io)?;
        let matcher = Self::from_file_contents(&contents)?;
        Ok((
            matcher,
            PhraseResourceReceipt {
                path: path.to_owned(),
                contents,
            },
        ))
    }

    fn from_file_contents(contents: &[u8]) -> Result<Self, PhraseError> {
        let phrases = contents
            .split(|byte| *byte == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .map(trim_ascii)
            .filter(|line| !line.is_empty() && !line.starts_with(b"#"));
        let phrases: Vec<_> = phrases.collect();
        // ModSecurity accepts an empty or comment-only @pmFromFile source;
        // the resulting operator simply has no possible match.
        if phrases.is_empty() {
            return Ok(Self {
                phrases: Vec::new(),
            });
        }
        Self::from_phrases(phrases)
    }

    /// Load a phrase file, resolving a relative pattern path against the
    /// directory containing the rule source file. Absolute pattern paths are
    /// used unchanged; the process working directory is never consulted for
    /// relative pattern paths.
    pub fn from_file_relative_to(
        path: impl AsRef<Path>,
        rule_source: impl AsRef<Path>,
    ) -> Result<Self, PhraseError> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_owned()
        } else {
            rule_source
                .as_ref()
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(path)
        };
        Self::from_file(resolved)
    }

    /// Load a phrase file relative to the rule source and retain its actual
    /// input bytes. See [`PhraseMatcher::from_file_with_receipt`].
    pub fn from_file_relative_to_with_receipt(
        path: impl AsRef<Path>,
        rule_source: impl AsRef<Path>,
    ) -> Result<(Self, PhraseResourceReceipt), PhraseError> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_owned()
        } else {
            rule_source
                .as_ref()
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(path)
        };
        let (matcher, mut receipt) = Self::from_file_with_receipt(&resolved)?;
        receipt.path = resolved;
        Ok((matcher, receipt))
    }

    /// Return whether any compiled phrase occurs in the input bytes.
    pub fn is_match(&self, input: &[u8]) -> bool {
        self.phrases.iter().any(|phrase| {
            input.windows(phrase.len()).any(|window| {
                window
                    .iter()
                    .map(u8::to_ascii_lowercase)
                    .eq(phrase.iter().copied())
            })
        })
    }

    /// Number of phrases in this matcher.
    pub fn len(&self) -> usize {
        self.phrases.len()
    }

    /// Whether the matcher contains no phrases (normally false after compile).
    pub fn is_empty(&self) -> bool {
        self.phrases.is_empty()
    }
}

/// Exact byte input successfully read for a compiled phrase-file matcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhraseResourceReceipt {
    path: std::path::PathBuf,
    contents: Vec<u8>,
}

impl PhraseResourceReceipt {
    /// Bytes from the successful read that supplied the compiled matcher.
    pub fn contents(&self) -> &[u8] {
        &self.contents
    }

    /// Path used for the successful read (resolved relative to the rule source).
    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn trim_ascii(mut bytes: &[u8]) -> &[u8] {
    while bytes.first().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[1..];
    }
    while bytes.last().is_some_and(u8::is_ascii_whitespace) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_case_insensitive_bytes_and_boundaries() {
        let matcher = PhraseMatcher::compile("cat dog").unwrap();
        assert!(matcher.is_match(b"a DOG!"));
        assert!(matcher.is_match(b"\xffCAT\x80"));
        assert!(matcher.is_match(b"concatenate"));
        assert!(!matcher.is_match(b"bird"));
    }

    #[test]
    fn rejects_empty_sources_and_phrases() {
        assert!(matches!(
            PhraseMatcher::compile("  "),
            Err(PhraseError::NoPhrases)
        ));
        assert!(matches!(
            PhraseMatcher::from_phrases([b"".as_slice()]),
            Err(PhraseError::EmptyPhrase)
        ));
    }

    #[test]
    fn reads_pattern_lines_and_reports_missing_file() {
        let path = std::env::temp_dir().join(format!("modsec-phrases-{}", std::process::id()));
        fs::write(&path, b"# comment\r\n\n cat \r\nDog\n").unwrap();
        let matcher = PhraseMatcher::from_file(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(matcher.len(), 2);
        assert!(matcher.is_match(b"DOG"));
        assert!(matches!(
            PhraseMatcher::from_file(path),
            Err(PhraseError::Io(_))
        ));
    }

    #[test]
    fn receipt_is_the_successful_read_not_a_later_file_state() {
        let dir =
            std::env::temp_dir().join(format!("modsec-phrase-receipt-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("labels.txt");
        fs::write(&path, b"first-label\n").unwrap();
        let (matcher, receipt) = PhraseMatcher::from_file_with_receipt(&path).unwrap();
        fs::write(&path, b"changed-label\n").unwrap();
        assert_eq!(receipt.contents(), b"first-label\n");
        assert!(matcher.is_match(b"FIRST-LABEL"));
        assert!(!matcher.is_match(b"changed-label"));
        fs::remove_dir_all(dir).unwrap();
        assert!(matches!(
            PhraseMatcher::from_file_with_receipt(&path),
            Err(PhraseError::Io(_))
        ));
    }

    #[test]
    fn resolves_relative_files_from_rule_source_and_separates_same_names() {
        let root =
            std::env::temp_dir().join(format!("modsec-phrase-resolution-{}", std::process::id()));
        let first = root.join("first");
        let second = root.join("second");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::write(first.join("rules.conf"), b"").unwrap();
        fs::write(second.join("rules.conf"), b"").unwrap();
        fs::write(first.join("phrases.data"), b"alpha\n").unwrap();
        fs::write(second.join("phrases.data"), b"beta\n").unwrap();

        let alpha =
            PhraseMatcher::from_file_relative_to("phrases.data", first.join("rules.conf")).unwrap();
        let beta = PhraseMatcher::from_file_relative_to("phrases.data", second.join("rules.conf"))
            .unwrap();
        assert!(alpha.is_match(b"ALPHA"));
        assert!(!alpha.is_match(b"beta"));
        assert!(beta.is_match(b"BETA"));
        assert!(!beta.is_match(b"alpha"));

        assert!(matches!(
            PhraseMatcher::from_file_relative_to("absent.data", first.join("rules.conf")),
            Err(PhraseError::Io(_))
        ));
        fs::remove_dir_all(root).unwrap();
    }
}
