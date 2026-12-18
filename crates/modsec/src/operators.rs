//! Safe matching primitives for byte/string and numeric SecLang operators.
//!
//! This module deliberately operates on bytes: request data need not be UTF-8.
//! Operator negation is applied after the underlying comparison, matching the
//! rule-level `!` modifier without changing parse/error behavior.

use std::{error::Error, fmt, net::IpAddr, str::FromStr};

/// A compiled literal IPv4/IPv6 address and CIDR list for `@ipMatch`.
///
/// Entries are separated by commas; comma tokenization skips empty entries,
/// while whitespace within a nonempty entry is significant. `#` starts a
/// comment to end of line. Like v3.0.17, explicit IPv6 prefix length 128
/// is rejected, although a plain IPv6 literal is accepted. Compile failures are
/// reported instead of silently dropping malformed entries. File-backed
/// sources are deliberately not loaded here; callers can read their source
/// using a host-controlled file API and pass the contents to [`IpMatch::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpMatch {
    networks: Vec<IpNetwork>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct IpNetwork {
    address: IpAddr,
    prefix: u8,
}

/// Invalid entry in an `@ipMatch` list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpMatchError {
    entry: String,
}
impl fmt::Display for IpMatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid IP address or CIDR entry {:?}", self.entry)
    }
}
impl Error for IpMatchError {}

impl IpMatch {
    /// Compile a comma-separated list of literal addresses/CIDRs.
    pub fn parse(list: &str) -> Result<Self, IpMatchError> {
        let (matcher, result) = Self::initialize(list);
        result.map(|()| matcher)
    }

    /// Initialize the real matcher while preserving initialization failure separately.
    ///
    /// This verification-only entry point models the upstream unit harness, which
    /// evaluates even after failed initialization. Entries inserted before the first
    /// error remain available. It does not admit an invalid production rule: use
    /// [`Self::parse`] for compilation. No file or network input is read.
    #[cfg(feature = "verification-components")]
    pub fn initialize_component(list: &str) -> (Self, Result<(), IpMatchError>) {
        Self::initialize(list)
    }

    fn initialize(list: &str) -> (Self, Result<(), IpMatchError>) {
        let mut networks = Vec::new();
        let result = (|| {
            // `std::getline` in v3.0.17 removes only LF; in particular, CR from
            // CRLF input remains part of the token and is rejected by inet_pton.
            for line in list.split_terminator('\n') {
                let line = line.split('#').next().unwrap_or("");
                // v3.0.17 uses `strtok_r` on commas: adjacent/leading/trailing
                // delimiters are skipped, but tokens are passed verbatim onward.
                for item in line.split(',').filter(|s| !s.is_empty()) {
                    let (addr, prefix) = match item.split_once('/') {
                        Some((addr, prefix)) => {
                            let address = IpAddr::from_str(addr)
                                .map_err(|_| IpMatchError { entry: item.into() })?;
                            let bits = match address {
                                IpAddr::V4(_) => 32,
                                IpAddr::V6(_) => 128,
                            };
                            let prefix = prefix
                                .parse::<u8>()
                                .ok()
                                // v3.0.17 leaves the slash suffix on IPv6 text
                                // when the parsed length is 128, so inet_pton
                                // rejects it. Plain literals take the other arm.
                                .filter(|p| *p <= bits && !(address.is_ipv6() && *p == 128))
                                .ok_or_else(|| IpMatchError { entry: item.into() })?;
                            (address, prefix)
                        }
                        None => {
                            let address = IpAddr::from_str(item)
                                .map_err(|_| IpMatchError { entry: item.into() })?;
                            let bits = match address {
                                IpAddr::V4(_) => 32,
                                IpAddr::V6(_) => 128,
                            };
                            (address, bits)
                        }
                    };
                    networks.push(IpNetwork {
                        address: addr,
                        prefix,
                    });
                }
            }
            Ok(())
        })();
        (Self { networks }, result)
    }

    /// Test a byte subject. Non-UTF-8 or malformed subjects never match.
    pub fn evaluate(&self, subject: &[u8]) -> bool {
        let Ok(text) = std::str::from_utf8(subject) else {
            return false;
        };
        let Ok(address) = IpAddr::from_str(text) else {
            return false;
        };
        self.networks
            .iter()
            .any(|network| network.contains(address))
    }
}

impl IpNetwork {
    fn contains(self, candidate: IpAddr) -> bool {
        match (self.address, candidate) {
            (IpAddr::V4(network), IpAddr::V4(candidate)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - self.prefix)
                };
                u32::from(network) & mask == u32::from(candidate) & mask
            }
            (IpAddr::V6(network), IpAddr::V6(candidate)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u128::MAX << (128 - self.prefix)
                };
                u128::from(network) & mask == u128::from(candidate) & mask
            }
            _ => false,
        }
    }
}

/// Supported byte-oriented matching operators.
///
/// All comparisons are case-sensitive and operate on raw bytes, including
/// non-UTF-8 bytes and embedded NUL bytes. No conversion or normalization occurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringOperator {
    /// Exact byte equality (`@streq`); lengths and every byte must match.
    Streq,
    /// Search for `parameter` as a byte subsequence of `input` (`@contains`).
    Contains,
    /// Match a complete ASCII word in the input (`@containsWord`).
    ContainsWord,
    /// Search for the parameter as a byte substring (`@strmatch`).
    Strmatch,
    /// Test whether `input` starts with `parameter` (`@beginsWith`).
    BeginsWith,
    /// Test whether `input` ends with `parameter` (`@endsWith`).
    EndsWith,
    /// Always match, independent of the supplied byte strings (`@unconditionalMatch`).
    UnconditionalMatch,
    /// Never match, independent of the supplied byte strings (`@noMatch`).
    NoMatch,
    /// Search for `input` as a byte subsequence of `parameter` (`@within`).
    Within,
}
impl StringOperator {
    /// Match `input` against `parameter` without interpreting either as text.
    ///
    /// Empty subsequences match, following the byte-slice search semantics:
    /// an empty `parameter` matches `Contains`, and an empty `input` matches
    /// `Within`. An empty prefix or suffix also matches.
    ///
    /// # Examples
    /// ```
    /// # use modsec::operators::StringOperator;
    /// assert!(StringOperator::Streq.evaluate(b"\xff", b"\xff"));
    /// assert!(StringOperator::Within.evaluate(b"POST", b"GET POST"));
    /// assert!(StringOperator::UnconditionalMatch.evaluate(b"marigold", b"ignored"));
    /// assert!(!StringOperator::NoMatch.evaluate(b"anything", b""));
    /// ```
    pub fn evaluate(self, input: &[u8], parameter: &[u8]) -> bool {
        match self {
            Self::Streq => input == parameter,
            Self::Contains => {
                parameter.is_empty() || input.windows(parameter.len()).any(|part| part == parameter)
            }
            Self::ContainsWord => contains_word(input, parameter),
            Self::Strmatch => {
                parameter.is_empty() || input.windows(parameter.len()).any(|part| part == parameter)
            }
            Self::BeginsWith => input.starts_with(parameter),
            Self::EndsWith => input.ends_with(parameter),
            Self::UnconditionalMatch => unconditional_match(),
            Self::NoMatch => no_match(),
            Self::Within => {
                input.is_empty() || parameter.windows(input.len()).any(|part| part == input)
            }
        }
    }
}

/// The shared predicate for the constant-true `@unconditionalMatch` operator.
///
/// Both direct byte evaluation and rule evaluation use this primitive.
#[inline]
pub(crate) const fn unconditional_match() -> bool {
    true
}

/// The shared predicate for the constant-false `@noMatch` operator.
///
/// Keeping the constant result in one primitive lets both the public string
/// operator and the rule evaluator use exactly the same implementation.
#[inline]
pub(crate) const fn no_match() -> bool {
    false
}

fn contains_word(input: &[u8], word: &[u8]) -> bool {
    if word.is_empty() {
        return true;
    }
    input.windows(word.len()).enumerate().any(|(start, part)| {
        let end = start + part.len();
        part == word
            && (start == 0 || !is_word_byte(input[start - 1]))
            && (end == input.len() || !is_word_byte(input[end]))
    })
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphabetic()
}

/// Supported integer comparison operators.
///
/// Equality follows the pinned reference's `std::stoi` conversion; ordering
/// follows its `atoll` conversion. See [`NumericOperator::evaluate`] for the
/// non-error fallback and prefix parsing contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericOperator {
    /// Integer equality (`@eq`), converting each operand as a signed 32-bit integer.
    Eq,
    /// Signed 64-bit greater-than comparison (`@gt`).
    Gt,
    /// Signed 64-bit greater-than-or-equal comparison (`@ge`).
    Ge,
    /// Signed 64-bit less-than comparison (`@lt`).
    Lt,
    /// Signed 64-bit less-than-or-equal comparison (`@le`).
    Le,
}

impl NumericOperator {
    /// Compare using the pinned reference conversion: `@eq` uses `std::stoi`
    /// (failed or out-of-range conversion becomes zero), while ordering
    /// operators use `atoll` (failed conversion becomes zero). Both conversions
    /// accept leading ASCII whitespace, an optional sign, and a decimal digit
    /// prefix; trailing bytes are ignored. For ordering operations, values
    /// outside the `i64` range saturate to its minimum or maximum. Inputs are
    /// bytes and need not be UTF-8. Conversion failure is not returned as an
    /// error: it yields zero, matching the reference operator contract.
    ///
    /// # Examples
    /// ```
    /// # use modsec::operators::NumericOperator;
    /// assert!(NumericOperator::Eq.evaluate(b"  +1tail", b"1"));
    /// assert!(NumericOperator::Gt.evaluate(b"2147483648", b"0"));
    /// ```
    pub fn evaluate(self, input: &[u8], parameter: &[u8]) -> bool {
        match self {
            Self::Eq => parse_i32(input) == parse_i32(parameter),
            Self::Gt => parse_i64(input) > parse_i64(parameter),
            Self::Ge => parse_i64(input) >= parse_i64(parameter),
            Self::Lt => parse_i64(input) < parse_i64(parameter),
            Self::Le => parse_i64(input) <= parse_i64(parameter),
        }
    }
}

/// Apply a rule's negation after evaluating its operator.
///
/// Returns `result` unchanged when `negated` is false and its logical
/// complement when true. This is an infallible boolean operation.
pub fn negate(result: bool, negated: bool) -> bool {
    result ^ negated
}

fn numeric_prefix(bytes: &[u8]) -> Option<&str> {
    let start = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace() && *byte != b'\x0b')
        .unwrap_or(bytes.len());
    let trimmed = &bytes[start..];
    let digit_start = usize::from(matches!(trimmed.first(), Some(b'+') | Some(b'-')));
    let end_digits = trimmed[digit_start..]
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .map_or(trimmed.len(), |offset| digit_start + offset);
    if end_digits == digit_start {
        return None;
    }
    std::str::from_utf8(&trimmed[..end_digits]).ok()
}

fn parse_i32(bytes: &[u8]) -> i32 {
    numeric_prefix(bytes)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

fn parse_i64(bytes: &[u8]) -> i64 {
    let Some(text) = numeric_prefix(bytes) else {
        return 0;
    };
    match text.parse() {
        Ok(number) => number,
        Err(_) if text.starts_with('-') => i64::MIN,
        Err(_) => i64::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_strings_include_non_utf8_and_empty_parameters() {
        assert!(StringOperator::Streq.evaluate(b"\xffx", b"\xffx"));
        assert!(!StringOperator::Streq.evaluate(b"X", b"x"));
        assert!(StringOperator::Contains.evaluate(b"abc", b""));
        assert!(StringOperator::BeginsWith.evaluate(b"abc", b""));
        assert!(StringOperator::EndsWith.evaluate(b"abc", b""));
        assert!(!StringOperator::Contains.evaluate(b"", b"a"));
    }

    #[test]
    fn no_match_uses_the_shared_constant_false_predicate() {
        assert!(!no_match());
        let operator = StringOperator::NoMatch;
        assert!(!operator.evaluate(b"pear", b"pear"));
        assert!(!operator.evaluate(b"apple", b""));
        assert!(!operator.evaluate(b"\xff\0", b"\xff\0"));
    }

    #[test]
    fn word_search_uses_ascii_letter_boundaries_and_raw_bytes() {
        let op = StringOperator::ContainsWord;
        assert!(op.evaluate(b"red apple, green pear", b"apple"));
        assert!(!op.evaluate(b"pineapple", b"apple"));
        assert!(op.evaluate(b"pear2", b"pear"));
        assert!(op.evaluate(b"2pear", b"pear"));
        assert!(op.evaluate(b"_pear_", b"pear"));
        assert!(op.evaluate(b"pear-tree", b"pear"));
        assert!(!op.evaluate(b"pearTree", b"pear"));
        assert!(!op.evaluate(b"spear", b"pear"));
        assert!(op.evaluate(b"apple apple", b"apple"));
        assert!(op.evaluate(b"apple\0pear", b"apple"));
        assert!(op.evaluate(b"x", b""));
        assert!(!op.evaluate(b"", b"fruit"));
        assert!(op.evaluate(b"fruit", b"fruit"));
        assert!(!op.evaluate(b"Fruit", b"fruit"));
    }

    #[test]
    fn strmatch_is_a_byte_substring_search() {
        let op = StringOperator::Strmatch;
        assert!(op.evaluate(b"fruit", b""));
        assert!(op.evaluate(b"red apple", b"apple"));
        assert!(op.evaluate(b"pineapple", b"apple"));
        assert!(!op.evaluate(b"", b"fruit"));
        assert!(op.evaluate(b"pear", b"pear"));
    }

    #[test]
    fn within_uses_substring_semantics() {
        assert!(StringOperator::Within.evaluate(b"POST", b"GET POST\tPUT"));
        assert!(StringOperator::Within.evaluate(b"POS", b"POST"));
        assert!(StringOperator::Within.evaluate(b"", b"anything"));
    }

    #[test]
    fn raw_strings_preserve_nul_bytes() {
        assert!(StringOperator::Streq.evaluate(b"a\0b", b"a\0b"));
        assert!(!StringOperator::Streq.evaluate(b"a\0b", b"a"));
        assert!(StringOperator::Within.evaluate(b"\0b", b"a\0b\0c"));
        assert!(StringOperator::Within.evaluate(b"", b"\0"));
    }

    #[test]
    fn numeric_comparison_and_negation() {
        assert!(NumericOperator::Gt.evaluate(b"-2", b"-10"));
        assert!(NumericOperator::Eq.evaluate(b"01", b"1"));
        assert!(!NumericOperator::Le.evaluate(b"3", b"2"));
        assert!(!negate(true, true));
        assert!(negate(false, true));
        assert!(negate(true, false));
    }

    #[test]
    fn numeric_conversion_uses_reference_fallbacks() {
        assert!(NumericOperator::Eq.evaluate(b"n/a", b"0"));
        assert!(NumericOperator::Eq.evaluate(b"  +1tail", b"1"));
        assert!(NumericOperator::Eq.evaluate(b"2147483648", b"0"));
        assert!(NumericOperator::Gt.evaluate(b"2147483648", b"0"));
        assert!(NumericOperator::Eq.evaluate(b"1.0", b"1"));
    }

    #[test]
    fn numeric_conversion_handles_invalid_and_nul_bytes() {
        assert!(NumericOperator::Eq.evaluate(b"invalid", b"\xff"));
        assert!(NumericOperator::Eq.evaluate(b"\0ignored", b"0"));
        assert!(NumericOperator::Eq.evaluate(b"12\0ignored", b"12"));
        assert!(NumericOperator::Gt.evaluate(b"12\0ignored", b"11"));
        assert!(NumericOperator::Eq.evaluate(b"-2147483649", b"invalid"));
        assert!(NumericOperator::Gt.evaluate(b"999999999999999999999999", b"0"));
        assert!(NumericOperator::Lt.evaluate(b"-999999999999999999999999", b"0"));
    }

    #[test]
    fn numeric_conversion_accepts_leading_vertical_tab() {
        // C-locale isspace, used by the v3.0.17 numeric conversions,
        // includes vertical tab (0x0b) as well as ordinary spaces.
        assert!(NumericOperator::Eq.evaluate(b"\x0b1", b"1"));
        assert!(NumericOperator::Gt.evaluate(b"\x0b2", b"1"));
        assert!(!NumericOperator::Eq.evaluate(b"\x0b1", b"2"));
    }
}
