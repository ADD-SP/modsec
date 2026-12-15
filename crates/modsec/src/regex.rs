//! Reusable PCRE2 byte regular expressions, independent of SecLang loading and rules.
//!
//! Patterns are compiled once and may be shared between threads. Subjects are bytes,
//! not UTF-8 strings, and capture offsets index the original subject.
//!
//! ```
//! use modsec::regex::Regex;
//!
//! let expression = Regex::new(r"(?<word>rust)(x)?")?;
//! let subject = b"rust";
//! let captures = expression.captures(subject)?.expect("the expression matches");
//! assert_eq!(&subject[captures[1].clone().unwrap()], b"rust");
//! assert_eq!(captures[2], None);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::{error::Error as StdError, fmt, ops::Range};

/// Error compiling or executing a PCRE2 expression.
#[derive(Debug)]
pub struct RegexError(pcre2::Error);

impl fmt::Display for RegexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl StdError for RegexError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.0)
    }
}

/// An immutable compiled PCRE2 expression that can be reused on byte subjects.
#[derive(Debug, Clone)]
pub struct Regex(pcre2::bytes::Regex);

impl Regex {
    /// Compile a PCRE2 pattern using the safe `pcre2` crate API.
    ///
    /// Invalid patterns and PCRE2 resource/configuration failures are returned as
    /// [`RegexError`]; they are never converted into a non-match.
    pub fn new(pattern: &str) -> Result<Self, RegexError> {
        pcre2::bytes::Regex::new(pattern)
            .map(Self)
            .map_err(RegexError)
    }

    pub(super) fn new_with_match_limit(pattern: &str, limit: u32) -> Result<Self, RegexError> {
        pcre2::bytes::Regex::new(&format!("(*LIMIT_MATCH={limit}){pattern}"))
            .map(Self)
            .map_err(RegexError)
    }

    /// Return whether `subject` contains a match.
    ///
    /// The subject may contain arbitrary bytes. PCRE2 execution errors, including
    /// configured match/depth limits, are returned rather than treated as `false`.
    pub fn is_match(&self, subject: &[u8]) -> Result<bool, RegexError> {
        self.is_match_raw(subject).map_err(RegexError)
    }

    pub(super) fn is_match_raw(&self, subject: &[u8]) -> Result<bool, pcre2::Error> {
        self.0.is_match(subject)
    }

    /// Return capture byte ranges into `subject`, or `None` if there is no match.
    ///
    /// The vector contains the full match at index zero followed by capture groups.
    /// A group that did not participate is represented by `None`. Ranges are byte
    /// offsets (not character offsets), so they can safely slice the original input.
    pub fn captures(
        &self,
        subject: &[u8],
    ) -> Result<Option<Vec<Option<Range<usize>>>>, RegexError> {
        Ok(self
            .0
            .captures(subject)
            .map_err(RegexError)?
            .map(|captures| {
                (0..captures.len())
                    .map(|index| {
                        captures
                            .get(index)
                            .map(|matched| matched.start()..matched.end())
                    })
                    .collect()
            }))
    }
}

/// Transaction-local preparation data for an `@rx` operand containing macros.
/// Unlike [`Regex`], this stores source text and compiles only after expansion.
#[derive(Debug, Clone)]
pub(crate) struct DynamicRegexOperand {
    template: String,
    match_limit: u32,
}

impl DynamicRegexOperand {
    pub(crate) fn new(template: String, match_limit: u32) -> Self {
        Self { template, match_limit }
    }

    /// Compile the supplied, already-expanded operand without changing the shared rule.
    pub(crate) fn prepare(&self, expanded: &str) -> Result<Regex, RegexError> {
        let _ = &self.template; // retain original operand as immutable IR for diagnostics.
        Regex::new_with_match_limit(expanded, self.match_limit)
    }
}

#[cfg(test)]
mod tests {
    use super::{DynamicRegexOperand, Regex};

    #[test]
    fn dynamic_operand_prepares_independent_transaction_patterns() {
        let operand = DynamicRegexOperand::new("%{TX.label}".into(), 1000);
        let apple = operand.prepare("^apple$").unwrap();
        let pear = operand.prepare("^pear$").unwrap();
        assert!(apple.is_match(b"apple").unwrap());
        assert!(!apple.is_match(b"pear").unwrap());
        assert!(pear.is_match(b"pear").unwrap());
        assert!(!pear.is_match(b"apple").unwrap());
        assert!(operand.prepare("(").is_err());
    }

    #[test]
    fn byte_ranges_include_unmatched_groups_and_are_reusable() {
        let regex = Regex::new(r"(é)(x)?(.)").unwrap();
        let bytes = b"!\xc3\xa9\xff";
        let captures = regex.captures(bytes).unwrap().unwrap();
        assert_eq!(captures, [Some(1..4), Some(1..3), None, Some(3..4)]);
        assert_eq!(&bytes[captures[3].clone().unwrap()], b"\xff");
        assert!(regex.is_match(bytes).unwrap());
        assert_eq!(regex.captures(b"no").unwrap(), None);
    }

    #[test]
    fn compile_and_match_errors_are_fallible() {
        assert!(Regex::new("(").is_err());
        let regex = Regex::new("(*LIMIT_MATCH=1)(a|b)+$").unwrap();
        assert!(regex.captures(&[b'a'; 100]).is_err());
        assert!(regex.is_match(&[b'a'; 100]).is_err());
    }

    #[test]
    fn compiled_expression_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Regex>();
    }

    #[test]
    fn cloning_keeps_expression_usable_independently() {
        let first = Regex::new("a+").unwrap();
        let second = first.clone();
        assert_eq!(
            first.captures(b"zaaz").unwrap(),
            second.captures(b"zaaz").unwrap()
        );
    }
}
