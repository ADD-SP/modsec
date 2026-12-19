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
pub enum RegexError {
    /// Error returned by the safe `pcre2` crate backend.
    Pcre2(pcre2::Error),
    /// Error returned by the explicit-context PCRE2 matcher.
    Matcher(super::pcre_match::MatchError),
}

impl fmt::Display for RegexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pcre2(e) => e.fmt(f),
            Self::Matcher(e) => e.fmt(f),
        }
    }
}

impl StdError for RegexError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Pcre2(e) => Some(e),
            Self::Matcher(e) => Some(e),
        }
    }
}

impl RegexError {
    /// Returns the PCRE2 execution classification without exposing its backend type.
    pub(crate) fn failure_class(&self) -> Option<super::state::PcreFailure> {
        let Self::Pcre2(error) = self else {
            return match self {
                Self::Matcher(super::pcre_match::MatchError::LimitExceeded) => {
                    Some(super::state::PcreFailure::Limit)
                }
                Self::Matcher(_) => Some(super::state::PcreFailure::Error),
                _ => None,
            };
        };
        if !matches!(error.kind(), pcre2::ErrorKind::Match) {
            return None;
        }
        // PCRE2's negative match-limit and depth-limit results are stable API
        // codes; retain all other match failures as generic execution errors.
        match error.code() {
            -47 | -53 => Some(super::state::PcreFailure::Limit),
            _ => Some(super::state::PcreFailure::Error),
        }
    }

    pub(crate) fn is_compile_error(&self) -> bool {
        match self {
            Self::Pcre2(error) => matches!(error.kind(), pcre2::ErrorKind::Compile),
            Self::Matcher(super::pcre_match::MatchError::Compile { .. }) => true,
            _ => false,
        }
    }
}

/// An immutable compiled PCRE2 expression that can be reused on byte subjects.
#[derive(Debug, Clone)]
pub struct Regex {
    inner: Result<pcre2::bytes::Regex, pcre2::Error>,
    match_limit: Option<u32>,
    matcher: Option<std::sync::Arc<super::pcre_match::Matcher>>,
    verification: Option<Verification>,
}

/// Private checksum policy; public regex constructors remain ordinary PCRE2.
#[derive(Debug, Clone, Copy)]
pub(super) enum Verification {
    Cc,
    Ssn,
    Cpf,
    Svnr,
}

impl Regex {
    /// Compile a PCRE2 pattern using the safe `pcre2` crate API.
    ///
    /// Invalid patterns and PCRE2 resource/configuration failures are returned as
    /// [`RegexError`]; they are never converted into a non-match.
    pub fn new(pattern: &str) -> Result<Self, RegexError> {
        pcre2::bytes::Regex::new(pattern)
            .map(|inner| Self {
                inner: Ok(inner),
                match_limit: None,
                matcher: None,
                verification: None,
            })
            .map_err(RegexError::Pcre2)
    }

    pub(super) fn new_with_match_limit(pattern: &str, limit: u32) -> Result<Self, RegexError> {
        // Native v3.0.17 attempts JIT compilation before falling back to the
        // interpreter. Match-limit accounting differs between those backends,
        // even for an ordinary short literal/alternation.
        // Native zero leaves the match context at its backend default; it must
        // not become a zero-budget pattern. Retain Some(0) so expanded operands
        // still take the same JIT-enabled ruleset compilation path.
        // PCRE2's decimal pattern-option parser conservatively rejects the
        // very top of u32, unlike its match-context setter. A pattern option
        // cannot raise the backend default in any case. Use a representable
        // upper bound for that option while retaining the exact requested u32
        // in metadata; raising the context ceiling remains unsupported.
        let pattern_limit = limit.min(i32::MAX as u32);
        let budgeted = if limit == 0 {
            pattern.to_owned()
        } else {
            format!("(*LIMIT_MATCH={pattern_limit}){pattern}")
        };
        let matcher =
            super::pcre_match::Matcher::new(pattern.as_bytes()).map_err(RegexError::Matcher)?;
        pcre2::bytes::RegexBuilder::new()
            .jit_if_available(true)
            .build(&budgeted)
            .map(|inner| Self {
                inner: Ok(inner),
                match_limit: Some(limit),
                matcher: Some(std::sync::Arc::new(matcher)),
                verification: None,
            })
            .map_err(RegexError::Pcre2)
    }

    /// Compile the fixed verifyCC operand. Upstream uses DOTALL/MULTILINE,
    /// attempts JIT, and does not apply the transaction rx match limit here.
    pub(super) fn new_verify_cc(pattern: &str) -> Result<Self, RegexError> {
        // Native compilation uses PCRE2_ZERO_TERMINATED.
        let pattern = pattern.split('\0').next().unwrap_or("");
        let inner = pcre2::bytes::RegexBuilder::new()
            .dotall(true)
            .multi_line(true)
            .jit_if_available(true)
            .build(pattern)
            .map_err(RegexError::Pcre2)?;
        Ok(Self {
            inner: Ok(inner),
            match_limit: None,
            matcher: None,
            verification: Some(Verification::Cc),
        })
    }

    pub(super) fn new_verification(pattern: &str, kind: Verification) -> Self {
        // Unlike verifyCC::init, the native SSN/CPF/SVNR constructors do not
        // reject a failed Utils::Regex compilation. Preserve that load result
        // without fabricating a substitute pattern or invoking invalid FFI.
        // Evaluation of an invalid operand returns its retained structured
        // error; native execution parity for such operands remains unverified.
        let pattern = pattern.split('\0').next().unwrap_or("");
        let inner = pcre2::bytes::RegexBuilder::new()
            .dotall(true)
            .multi_line(true)
            .jit_if_available(true)
            .build(pattern);
        Self {
            inner,
            match_limit: None,
            matcher: None,
            verification: Some(kind),
        }
    }

    fn compiled(&self) -> Result<&pcre2::bytes::Regex, pcre2::Error> {
        self.inner.as_ref().map_err(Clone::clone)
    }

    pub(super) fn is_verification(&self) -> bool {
        self.verification.is_some()
    }

    fn verification_capture(&self, subject: &[u8]) -> Result<Option<Range<usize>>, pcre2::Error> {
        let Some(kind) = self.verification else {
            return Ok(None);
        };
        if matches!(kind, Verification::Cc) {
            return self.cc_capture(subject);
        }
        let inner = self.compiled()?;
        // Unlike CC, these operators search each suffix as a fresh subject.
        // Native searchAll prepends every full match and participating group,
        // then validates that reversed list. Its next offset is the end of
        // the last group, not necessarily the end of the full match.
        for suffix in 0..subject.len().saturating_sub(1) {
            let bytes = &subject[suffix..];
            let mut locations = inner.capture_locations();
            let mut candidates = Vec::new();
            let mut offset = 0;
            'search: loop {
                let previous_offset = offset;
                if inner
                    .captures_read_at(&mut locations, bytes, offset)?
                    .is_none()
                {
                    break;
                }
                for group in 0..locations.len() {
                    let Some((start, end)) = locations.get(group) else {
                        // Native stops on the out-of-subject unset sentinel.
                        // Trailing unset groups are omitted by PCRE2's count.
                        if (group + 1..locations.len()).any(|i| locations.get(i).is_some()) {
                            break 'search;
                        }
                        break;
                    };
                    candidates.push(start..end);
                    offset = end;
                    if start == end {
                        break 'search;
                    }
                }
                // Ensure termination even for lookbehind groups ending before
                // the current offset. Native behavior for such non-progressing
                // patterns is outside this compatibility slice.
                if offset <= previous_offset {
                    break;
                }
            }
            for range in candidates.into_iter().rev() {
                if kind.verify(&bytes[range.clone()]) {
                    return Ok(Some(suffix + range.start..suffix + range.end));
                }
            }
        }
        Ok(None)
    }

    fn cc_capture(&self, subject: &[u8]) -> Result<Option<Range<usize>>, pcre2::Error> {
        let mut locations = self.compiled()?.capture_locations();
        // This is intentionally not global non-overlapping matching. Native
        // retries at every byte offset, preserving anchors/lookbehind against
        // the full subject, even when the previous candidate was invalid.
        for offset in 0..subject.len() {
            let Some(found) = self
                .compiled()?
                .captures_read_at(&mut locations, subject, offset)?
            else {
                break;
            };
            let range = found.start()..found.end();
            if luhn(&subject[range.clone()]) {
                return Ok(Some(range));
            }
        }
        Ok(None)
    }

    /// Recompile an expanded operand without losing its ruleset policy.
    pub(super) fn with_pattern(&self, pattern: &str) -> Result<Self, RegexError> {
        if self.verification.is_some() {
            return Ok(self.clone());
        }
        match self.match_limit {
            Some(limit) => Self::new_with_match_limit(pattern, limit),
            None => Self::new(pattern),
        }
    }

    /// Return whether `subject` contains a match.
    ///
    /// The subject may contain arbitrary bytes. PCRE2 execution errors, including
    /// configured match/depth limits, are returned rather than treated as `false`.
    pub fn is_match(&self, subject: &[u8]) -> Result<bool, RegexError> {
        self.is_match_raw(subject).map_err(RegexError::Pcre2)
    }

    pub(super) fn is_match_raw(&self, subject: &[u8]) -> Result<bool, pcre2::Error> {
        if self.verification.is_some() {
            return Ok(self.verification_capture(subject)?.is_some());
        }
        self.compiled()?.is_match(subject)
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
        if self.verification.is_some() {
            return Ok(self
                .verification_capture(subject)
                .map_err(RegexError::Pcre2)?
                .map(|range| vec![Some(range)]));
        }
        if let Some(matcher) = &self.matcher {
            return matcher
                .captures(subject, self.match_limit.unwrap_or(1000), 1000)
                .map_err(RegexError::Matcher);
        }
        Ok(self
            .compiled()
            .map_err(RegexError::Pcre2)?
            .captures(subject)
            .map_err(RegexError::Pcre2)?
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

    /// Return global captures in the transaction slot order used by rxGlobal.
    /// Each full match and its participating groups occupy successive slots;
    /// later matches do not replace the first match's slots.
    pub(super) fn captures_global(
        &self,
        subject: &[u8],
    ) -> Result<Option<Vec<Option<Range<usize>>>>, RegexError> {
        let mut slots = Vec::new();
        let mut stored = 0;
        if let Some(matcher) = &self.matcher {
            let mut offset = 0;
            let mut retry_nonempty = false;
            while offset <= subject.len() {
                let Some(captures) = matcher
                    .captures_from_with_options(
                        subject,
                        offset,
                        self.match_limit.unwrap_or(1000),
                        1000,
                        if retry_nonempty {
                            pcre2_sys::PCRE2_ANCHORED | pcre2_sys::PCRE2_NOTEMPTY_ATSTART
                        } else {
                            0
                        },
                    )
                    .map_err(RegexError::Matcher)?
                else {
                    if retry_nonempty {
                        offset = offset.saturating_add(1);
                        retry_nonempty = false;
                        continue;
                    }
                    break;
                };
                let whole = captures
                    .first()
                    .and_then(|capture| capture.as_ref())
                    .cloned();
                let base = stored;
                for (index, capture) in captures.into_iter().enumerate() {
                    if let Some(range) = capture {
                        let slot = base + index;
                        if slots.len() <= slot {
                            slots.resize(slot + 1, None);
                        }
                        slots[slot] = Some(range);
                        stored += 1;
                    }
                }
                let Some(range) = whole else { break };
                if range.start == range.end {
                    offset = range.end;
                    retry_nonempty = true;
                } else {
                    offset = range.end;
                    retry_nonempty = false;
                }
            }
            return Ok((!slots.is_empty()).then_some(slots));
        }
        for result in self
            .compiled()
            .map_err(RegexError::Pcre2)?
            .captures_iter(subject)
        {
            let captures = result.map_err(RegexError::Pcre2)?;
            // Native global numbering starts each match at the number of
            // participating captures already stored, not the group count.
            let base = stored;
            for index in 0..captures.len() {
                if let Some(matched) = captures.get(index) {
                    let slot = base + index;
                    if slots.len() <= slot {
                        slots.resize(slot + 1, None);
                    }
                    slots[slot] = Some(matched.start()..matched.end());
                    stored += 1;
                }
            }
        }
        Ok((!slots.is_empty()).then_some(slots))
    }

    /// Return all non-overlapping captures in subject order.
    ///
    /// Offsets index the original byte subject and unmatched groups are `None`,
    /// just as in [`Self::captures`]. PCRE2's global matching rules are used,
    /// including its finite advancement after an empty match. The returned
    /// vector is bounded by the number of matches in the finite subject, but
    /// may allocate proportionally to that number. Execution errors are
    /// propagated and never truncated or interpreted as no match.
    pub fn captures_iter(
        &self,
        subject: &[u8],
    ) -> Result<Vec<Vec<Option<Range<usize>>>>, RegexError> {
        self.compiled()
            .map_err(RegexError::Pcre2)?
            .captures_iter(subject)
            .map(|result| {
                let captures = result.map_err(RegexError::Pcre2)?;
                Ok((0..captures.len())
                    .map(|index| {
                        captures
                            .get(index)
                            .map(|matched| matched.start()..matched.end())
                    })
                    .collect())
            })
            .collect()
    }
}

impl Verification {
    fn verify(self, subject: &[u8]) -> bool {
        // CPF/SVNR consume a C string and retain only the first N digits;
        // SSN counts every digit, including those beyond a NUL byte.
        let mut digits = [0u32; 11];
        let mut count = 0;
        let required = match self {
            Self::Ssn => 9,
            Self::Cpf => 11,
            Self::Svnr => 10,
            Self::Cc => return luhn(subject),
        };
        for &byte in subject {
            if byte == 0 && !matches!(self, Self::Ssn) {
                break;
            }
            if byte.is_ascii_digit() {
                if count < required {
                    digits[count] = u32::from(byte - b'0');
                }
                count += 1;
                if count == required && !matches!(self, Self::Ssn) {
                    break;
                }
            }
        }
        if count != required {
            return false;
        }
        let d = &digits[..required];
        if d.iter().all(|digit| *digit == d[0]) && (!matches!(self, Self::Svnr) || d[0] <= 7) {
            return false;
        }
        match self {
            Self::Cc => luhn(subject),
            Self::Ssn => {
                let area = d[0] * 100 + d[1] * 10 + d[2];
                let group = d[3] * 10 + d[4];
                let serial = d[5] * 1000 + d[6] * 100 + d[7] * 10 + d[8];
                area != 0
                    && area < 740
                    && area != 666
                    && group != 0
                    && serial != 0
                    && !d.windows(2).all(|w| w[0] + 1 == w[1])
            }
            Self::Cpf => {
                if d == [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0] {
                    return false;
                }
                let first = d[..9]
                    .iter()
                    .zip((2..=10).rev())
                    .map(|(d, w)| d * w)
                    .sum::<u32>()
                    % 11;
                let first = if first < 2 { 0 } else { 11 - first };
                let second = (d[..9]
                    .iter()
                    .zip((3..=11).rev())
                    .map(|(d, w)| d * w)
                    .sum::<u32>()
                    + first * 2)
                    % 11;
                d[9] == first && d[10] == if second < 2 { 0 } else { 11 - second }
            }
            Self::Svnr => {
                if d == [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] || d == [1, 2, 3, 4, 5, 6, 7, 8, 9, 0] {
                    return false;
                }
                let sum = d
                    .iter()
                    .zip([3, 7, 9, 0, 5, 8, 4, 2, 1, 6])
                    .map(|(d, w)| d * w)
                    .sum::<u32>()
                    % 11;
                d[3] == if sum == 10 { 0 } else { sum }
            }
        }
    }
}

// Only decimal ASCII digits participate; formatting bytes are ignored. The
// modulo is taken at every step so arbitrary subject lengths cannot overflow.
fn luhn(subject: &[u8]) -> bool {
    let mut sum = 0u8;
    let mut digits = 0usize;
    for byte in subject.iter().rev().filter(|byte| byte.is_ascii_digit()) {
        let value = byte - b'0';
        let weighted = if digits % 2 == 1 {
            let doubled = value * 2;
            if doubled > 9 { doubled - 9 } else { doubled }
        } else {
            value
        };
        sum = (sum + weighted) % 10;
        digits += 1;
    }
    digits != 0 && sum == 0
}

#[cfg(test)]
mod tests {
    use super::Regex;

    #[test]
    fn remaining_verification_checksums_and_byte_boundaries() {
        use super::Verification;
        for (kind, valid, invalid) in [
            (
                Verification::Ssn,
                b"123-45-6788".as_slice(),
                b"123456789".as_slice(),
            ),
            (Verification::Cpf, b"00000000191", b"00000000192"),
            (Verification::Svnr, b"0006000001", b"0005000001"),
        ] {
            assert!(kind.verify(valid));
            assert!(!kind.verify(invalid));
            assert!(!kind.verify(b""));
            assert!(!kind.verify(b"garden"));
            assert!(!kind.verify(b"00000000000"));
            let regex = Regex::new_verification(".*", kind);
            assert!(regex.is_match(valid).unwrap());
            assert!(!regex.is_match(b"\xff").unwrap());
            assert!(!regex.is_match(b"").unwrap());
            assert!(regex.with_pattern("(").unwrap().is_match(valid).unwrap());
            assert!(
                Regex::new_verification("(", kind)
                    .is_match(b"garden")
                    .is_err()
            );
        }
        assert!(!Verification::Ssn.verify(b"1234567880"));
        for invalid in [
            b"000456788",
            b"666456788",
            b"740456788",
            b"123006788",
            b"123450000",
        ] {
            assert!(!Verification::Ssn.verify(invalid));
        }
        assert!(Verification::Ssn.verify(b"123\0-45-6788"));
        assert!(!Verification::Cpf.verify(b"000000\x0000191"));
        assert!(!Verification::Svnr.verify(b"0006\x00000001"));
        assert!(Verification::Cpf.verify(b"000000001919"));
        assert!(Verification::Svnr.verify(b"00060000019"));
        assert!(Verification::Svnr.verify(b"8888888888"));
        assert!(Verification::Svnr.verify(b"9999999999"));
        assert!(!Verification::Svnr.verify(b"7777777777"));
        let regex = Regex::new_verification(".*", Verification::Cpf);
        assert!(regex.is_match(b"\xff00000000191").unwrap());
        let regex = Regex::new_verification("^(00000000191)x$", Verification::Cpf);
        assert_eq!(
            regex.captures(b"00000000191x").unwrap(),
            Some(vec![Some(0..11)])
        );
        let regex = Regex::new_verification(".*?", Verification::Cpf);
        assert!(!regex.is_match(b"00000000191").unwrap());
    }

    #[test]
    fn verify_cc_checksum_and_byte_search() {
        for (input, expected) in [
            (b"".as_slice(), false),
            (b"letters", false),
            (b"0", true),
            (b"18", true),
            (b"19", false),
            (b"0-x-0", true),
            (b"0\0x0", true),
            (b"\xff00", true),
        ] {
            let regex = Regex::new_verify_cc(".*").unwrap();
            assert_eq!(regex.is_match(input).unwrap(), expected, "{input:?}");
        }
        let overlap = Regex::new_verify_cc(r"\d{2}").unwrap();
        assert_eq!(overlap.captures(b"118").unwrap(), Some(vec![Some(1..3)]));
        let anchored = Regex::new_verify_cc(r"^\d{2}$").unwrap();
        assert_eq!(
            anchored.captures(b"xx\n18\nxx").unwrap(),
            Some(vec![Some(3..5)])
        );
        assert!(
            !Regex::new_verify_cc(r"^18$")
                .unwrap()
                .is_match(b"x18")
                .unwrap()
        );
    }

    #[test]
    fn verify_cc_compilation_and_capture_contract() {
        assert!(Regex::new_verify_cc("(").is_err());
        let regex = Regex::new_verify_cc("(1)(8)").unwrap();
        assert_eq!(regex.captures(b"18").unwrap(), Some(vec![Some(0..2)]));
        // Fixed upstream operand: macro expansion cannot replace the pattern.
        assert!(
            regex
                .with_pattern("nomatch")
                .unwrap()
                .is_match(b"18")
                .unwrap()
        );
        assert!(
            Regex::new_verify_cc("18\0(")
                .unwrap()
                .is_match(b"18")
                .unwrap()
        );
        assert!(!Regex::new_verify_cc("").unwrap().is_match(b"18").unwrap());
        assert!(
            !Regex::new_verify_cc(".*?")
                .unwrap()
                .is_match(b"18")
                .unwrap()
        );
        // A long, ordinary all-zero subject exercises bounded checksum arithmetic.
        assert!(
            Regex::new_verify_cc(".*")
                .unwrap()
                .is_match(&vec![b'0'; 10000])
                .unwrap()
        );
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

    #[test]
    fn iteration_returns_distinct_offsets_and_unmatched_groups() {
        let regex = Regex::new(r"(a)(x)?").unwrap();
        assert_eq!(
            regex.captures_iter(b"!a-a!").unwrap(),
            [
                vec![Some(1..2), Some(1..2), None],
                vec![Some(3..4), Some(3..4), None]
            ]
        );
    }

    #[test]
    fn iteration_handles_empty_and_zero_width_matches_finitely() {
        assert!(Regex::new("").unwrap().captures_iter(b"").unwrap().len() <= 1);
        assert_eq!(
            Regex::new("").unwrap().captures_iter(b"ab").unwrap().len(),
            3
        );
        assert!(Regex::new("(").is_err());
    }
}
