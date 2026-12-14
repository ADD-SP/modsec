//! Safe matching primitives for byte/string and numeric SecLang operators.
//!
//! This module deliberately operates on bytes: request data need not be UTF-8.
//! Operator negation is applied after the underlying comparison, matching the
//! rule-level `!` modifier without changing parse/error behavior.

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
    /// Test whether `input` starts with `parameter` (`@beginsWith`).
    BeginsWith,
    /// Test whether `input` ends with `parameter` (`@endsWith`).
    EndsWith,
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
    /// ```
    pub fn evaluate(self, input: &[u8], parameter: &[u8]) -> bool {
        match self {
            Self::Streq => input == parameter,
            Self::Contains => {
                parameter.is_empty() || input.windows(parameter.len()).any(|part| part == parameter)
            }
            Self::BeginsWith => input.starts_with(parameter),
            Self::EndsWith => input.ends_with(parameter),
            Self::Within => {
                input.is_empty() || parameter.windows(input.len()).any(|part| part == input)
            }
        }
    }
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
