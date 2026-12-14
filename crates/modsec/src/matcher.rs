//! Compiled PCRE2 byte matching isolated from rule loading and evaluation.

use std::ops::Range;

/// A compiled expression, reusable across subjects and threads.
#[derive(Debug, Clone)]
pub(super) struct Regex(pcre2::bytes::Regex);

impl Regex {
    pub(super) fn new(pattern: &str) -> Result<Self, pcre2::Error> {
        pcre2::bytes::Regex::new(pattern).map(Self)
    }

    pub(super) fn is_match(&self, subject: &[u8]) -> Result<bool, pcre2::Error> {
        self.0.is_match(subject)
    }

    /// Return each capture as a byte range into `subject`; unmatched groups are `None`.
    #[allow(dead_code)] // Capture consumers are introduced by the rule evaluator.
    pub(super) fn captures(
        &self,
        subject: &[u8],
    ) -> Result<Option<Vec<Option<Range<usize>>>>, pcre2::Error> {
        Ok(self.0.captures(subject)?.map(|captures| {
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

#[cfg(test)]
mod tests {
    use super::Regex;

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
    }
}
