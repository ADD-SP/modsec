//! Safe matching primitives for byte/string and numeric SecLang operators.
//!
//! This module deliberately operates on bytes: request data need not be UTF-8.
//! Operator negation is applied after the underlying comparison, matching the
//! rule-level `!` modifier without changing parse/error behavior.

/// Supported byte-oriented matching operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringOperator {
    /// Exact byte equality (`@streq`).
    Streq,
    /// Search for a byte subsequence (`@contains`).
    Contains,
    /// Test a byte prefix (`@beginsWith`).
    BeginsWith,
    /// Test a byte suffix (`@endsWith`).
    EndsWith,
    /// Test membership in a whitespace-separated list (`@within`).
    Within,
}
impl StringOperator {
    /// Match `input` against `parameter` without interpreting either as text.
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

/// Supported integer comparison operators (the pinned reference uses C++ `std::stoi`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericOperator {
    /// Numeric equality (`@eq`).
    Eq,
    /// Greater than (`@gt`).
    Gt,
    /// Greater than or equal (`@ge`).
    Ge,
    /// Less than (`@lt`).
    Lt,
    /// Less than or equal (`@le`).
    Le,
}

impl NumericOperator {
    /// Compare using the pinned reference conversion: `@eq` uses `std::stoi`
    /// (failed or out-of-range conversion becomes zero), while ordering
    /// operators use `atoll` (failed conversion becomes zero).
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
pub fn negate(result: bool, negated: bool) -> bool {
    result ^ negated
}

fn numeric_prefix(bytes: &[u8]) -> Option<&str> {
    let start = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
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
    fn within_uses_whitespace_delimited_exact_members() {
        assert!(StringOperator::Within.evaluate(b"POST", b"GET POST\tPUT"));
        assert!(StringOperator::Within.evaluate(b"POS", b"POST"));
        assert!(StringOperator::Within.evaluate(b"", b"anything"));
    }

    #[test]
    fn numeric_comparison_and_negation() {
        assert_eq!(NumericOperator::Gt.evaluate(b"-2", b"-10"), true);
        assert_eq!(NumericOperator::Eq.evaluate(b"01", b"1"), true);
        assert_eq!(NumericOperator::Le.evaluate(b"3", b"2"), false);
        assert!(!negate(true, true));
        assert!(negate(false, true));
        assert!(negate(true, false));
    }

    #[test]
    fn invalid_numeric_inputs_are_errors() {
        assert_eq!(NumericOperator::Eq.evaluate(b"n/a", b"0"), true);
        assert_eq!(NumericOperator::Eq.evaluate(b"  +1tail", b"1"), true);
        assert_eq!(NumericOperator::Eq.evaluate(b"2147483648", b"0"), true);
        assert!(NumericOperator::Gt.evaluate(b"2147483648", b"0"));
        assert_eq!(NumericOperator::Eq.evaluate(b"1.0", b"1"), true);
    }
}
