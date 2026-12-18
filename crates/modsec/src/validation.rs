//! Byte-oriented validation operators from ModSecurity v3.0.17.
//!
//! These operators report whether input is invalid, as their SecLang matching
//! result does. Their parameters are compiled once by [`ByteRange::parse`].

use std::{error::Error, fmt};

/// Invalid byte-range parameter, retaining its byte offset and reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteRangeError {
    /// Zero-based offset in the parameter at which the invalid item starts.
    pub offset: usize,
    /// Kind of malformed range.
    pub kind: ByteRangeErrorKind,
}

/// Why a byte-range parameter could not be compiled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ByteRangeErrorKind {
    /// An item or endpoint was not an integer.
    InvalidInteger,
    /// An endpoint was outside the inclusive byte range 0 through 255.
    OutOfRange,
    /// The start endpoint is greater than the end endpoint.
    DescendingRange,
    /// An item was empty.
    EmptyItem,
}

impl fmt::Display for ByteRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid byte range at byte {}: {:?}",
            self.offset, self.kind
        )
    }
}
impl Error for ByteRangeError {}

/// Compiled 256-bit membership table for `@validateByteRange`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteRange {
    allowed: [u64; 4],
}

impl ByteRange {
    /// Compile comma-separated byte values and inclusive ranges (for example
    /// `32,34,42-59,65-90`). Values follow decimal `stoi` prefix parsing.
    pub fn parse(parameter: &[u8]) -> Result<Self, ByteRangeError> {
        let (range, initialized) = Self::compile_component(parameter);
        initialized?;
        Ok(range)
    }

    /// Initialize a component, retaining its state and initialization result separately.
    ///
    /// This verification-only API models v3.0.17 UNIT evaluation after a failed
    /// initialization. Completed items before the first error remain allowed;
    /// the failing item and subsequent items do not alter the table. An empty
    /// table rejects every nonempty input, while empty input never matches.
    /// Production rule compilation must use [`Self::parse`], which rejects errors.
    ///
    /// ```
    /// # #[cfg(feature = "verification-components")] {
    /// use modsec::validation::ByteRange;
    /// let (range, initialized) = ByteRange::initialize_component(b"65,invalid,66");
    /// assert!(initialized.is_err());
    /// assert!(!range.matches(b"A"));
    /// assert!(range.matches(b"B"));
    /// assert!(ByteRange::parse(b"65,invalid,66").is_err());
    /// # }
    /// ```
    #[cfg(feature = "verification-components")]
    pub fn initialize_component(parameter: &[u8]) -> (Self, Result<(), ByteRangeError>) {
        Self::compile_component(parameter)
    }

    // The native component constructs a zeroed table, then initializes it in
    // place. Retain both actual results internally: public rule admission must
    // discard the component on error, while UNIT can observe initialization
    // separately from evaluation. No verification code is used by production.
    fn compile_component(parameter: &[u8]) -> (Self, Result<(), ByteRangeError>) {
        let mut range = Self { allowed: [0; 4] };
        let initialized = range.initialize(parameter);
        (range, initialized)
    }

    fn initialize(&mut self, parameter: &[u8]) -> Result<(), ByteRangeError> {
        let mut offset = 0;
        for item in parameter.split(|b| *b == b',') {
            if item.is_empty() {
                return Err(ByteRangeError {
                    offset,
                    kind: ByteRangeErrorKind::EmptyItem,
                });
            }
            let hyphen = item.iter().position(|b| *b == b'-');
            let (start, end) = if let Some(pos) = hyphen {
                (
                    parse_endpoint(&item[..pos], offset)?,
                    parse_endpoint(&item[pos + 1..], offset + pos + 1)?,
                )
            } else {
                let value = parse_endpoint(item, offset)?;
                (value, value)
            };
            if start > end {
                return Err(ByteRangeError {
                    offset,
                    kind: ByteRangeErrorKind::DescendingRange,
                });
            }
            for value in start..=end {
                self.allowed[value as usize / 64] |= 1u64 << (value % 64);
            }
            offset += item.len() + 1;
        }
        Ok(())
    }

    /// Return true when any input byte falls outside the allowed set.
    /// Empty input is valid, matching the v3.0.17 operator.
    pub fn matches(&self, input: &[u8]) -> bool {
        input
            .iter()
            .any(|b| self.allowed[*b as usize / 64] & (1u64 << (*b % 64)) == 0)
    }
}

fn parse_endpoint(bytes: &[u8], offset: usize) -> Result<i32, ByteRangeError> {
    // Match std::stoi: skip C-locale whitespace, consume one optional sign and
    // the maximal decimal prefix; even non-UTF-8 trailing bytes are ignored.
    let start = bytes
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c))
        .unwrap_or(bytes.len());
    let input = &bytes[start..];
    let negative = input.first() == Some(&b'-');
    let digit_start = usize::from(matches!(input.first(), Some(b'+' | b'-')));
    let digits = input[digit_start..]
        .iter()
        .take_while(|b| b.is_ascii_digit());
    let mut saw_digit = false;
    let mut magnitude = 0i64;
    for digit in digits {
        saw_digit = true;
        magnitude = magnitude
            .saturating_mul(10)
            .saturating_add(i64::from(*digit - b'0'));
        if magnitude > i64::from(i32::MAX) + i64::from(negative) {
            return Err(ByteRangeError {
                offset,
                kind: ByteRangeErrorKind::InvalidInteger,
            });
        }
    }
    if !saw_digit {
        return Err(ByteRangeError {
            offset,
            kind: ByteRangeErrorKind::InvalidInteger,
        });
    }
    let value = if negative { -magnitude } else { magnitude } as i32;
    if !(0..=255).contains(&value) {
        return Err(ByteRangeError {
            offset,
            kind: ByteRangeErrorKind::OutOfRange,
        });
    }
    Ok(value)
}

/// Check percent escapes; returns true when the input contains an invalid `%` escape.
/// Empty input is valid (the v3.0.17 operator does not match it).
pub fn invalid_url_encoding(input: &[u8]) -> bool {
    if input.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < input.len() {
        if input[i] == b'%' {
            if i + 2 >= input.len()
                || !input[i + 1].is_ascii_hexdigit()
                || !input[i + 2].is_ascii_hexdigit()
            {
                return true;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    false
}

/// Validate UTF-8 bytes using the v3.0.17 constraints, returning true on invalid input.
/// The empty byte sequence is valid.
pub fn invalid_utf8_encoding(input: &[u8]) -> bool {
    let mut i = 0;
    while i < input.len() {
        let c = input[i];
        let n = if c < 0x80 {
            1
        } else if (0xc0..=0xdf).contains(&c) {
            2
        } else if (0xe0..=0xef).contains(&c) {
            3
        } else if (0xf0..=0xf4).contains(&c) {
            4
        } else {
            return true;
        };
        if i + n > input.len() {
            return true;
        }
        let mut cp = (c & (0x7f >> n)) as u32;
        for b in &input[i + 1..i + n] {
            if b & 0xc0 != 0x80 {
                return true;
            }
            cp = (cp << 6) | (b & 0x3f) as u32;
        }
        if (n == 2 && cp < 0x80)
            || (n == 3 && cp < 0x800)
            || (n == 4 && cp < 0x10000)
            || (0xd800..=0xdfff).contains(&cp)
            || cp > 0x10ffff
        {
            return true;
        }
        i += n;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_ranges_cover_endpoints_and_reject_bad_parameters() {
        let r = ByteRange::parse(b"32,34,42-59,65-90,127-255").unwrap();
        assert!(!r.matches(b" A\xff"));
        assert!(r.matches(b"\x1f"));
        assert!(!r.matches(b""));
        assert_eq!(
            ByteRange::parse(b"256").unwrap_err().kind,
            ByteRangeErrorKind::OutOfRange
        );
        assert_eq!(
            ByteRange::parse(b"4-3").unwrap_err().kind,
            ByteRangeErrorKind::DescendingRange
        );
        assert!(ByteRange::parse(b"x").is_err());
        // v3.0.17 uses std::stoi, accepting leading C whitespace/sign and
        // ignoring bytes after the parsed decimal prefix.
        assert!(!ByteRange::parse(b"\t+65junk").unwrap().matches(b"A"));
        assert!(!ByteRange::parse(b"65-66tail").unwrap().matches(b"AB"));
        // std::stoi stops at the first non-digit byte without decoding the
        // ignored suffix as UTF-8.
        assert!(!ByteRange::parse(b"65\xff").unwrap().matches(b"A"));
        assert!(ByteRange::parse(b"256tail").is_err());
        assert!(ByteRange::parse(&[b'9'; 128]).is_err());
    }
    mod ordinary_unit_range_components {
        use super::*;

        #[test]
        fn original_ordinals_one_through_three() {
            // Exact source records are retained in the paired evidence. The
            // original UNIT loader assigns YAJL_GET_STRING to std::string;
            // therefore JSON U+0000 becomes empty before component evaluation.
            // This is a verification-only input projection, not engine behavior.
            for (ordinal, parameter, original_input, expected) in [
                (1, b"".as_slice(), b"TestCase".as_slice(), true),
                (2, b"xxx".as_slice(), b"TestCase".as_slice(), true),
                (3, b"xxx".as_slice(), b"\0".as_slice(), false),
            ] {
                let input_end = original_input
                    .iter()
                    .position(|byte| *byte == 0)
                    .unwrap_or(original_input.len());
                let effective_input = &original_input[..input_end];
                let (component, initialized) = ByteRange::compile_component(parameter);
                let error = initialized.unwrap_err();
                assert_eq!(error.offset, 0, "ordinal {ordinal}");
                assert_eq!(
                    error.kind,
                    if ordinal == 1 {
                        ByteRangeErrorKind::EmptyItem
                    } else {
                        ByteRangeErrorKind::InvalidInteger
                    },
                    "ordinal {ordinal}"
                );
                let actual = component.matches(effective_input);
                assert_eq!(actual, expected, "ordinal {ordinal}");
                // Component execution never changes public admission.
                assert_eq!(ByteRange::parse(parameter).unwrap_err(), error);
                println!(
                    "ordinal={ordinal} init=false effective_len={} actual={} expected={} assertion={}",
                    effective_input.len(),
                    actual as u8,
                    expected as u8,
                    actual == expected
                );
            }
        }

        #[test]
        fn ordinary_initialized_component_and_public_parser_share_evaluation() {
            let (component, initialized) = ByteRange::compile_component(b"65-90");
            assert_eq!(initialized, Ok(()));
            let admitted = ByteRange::parse(b"65-90").unwrap();
            assert_eq!(component, admitted);
            for (text, expected) in [(b"ABC".as_slice(), false), (b"Hello", true), (b"", false)] {
                assert_eq!(component.matches(text), expected);
                assert_eq!(admitted.matches(text), expected);
            }
        }
    }

    #[test]
    fn url_encoding_checks_empty_valid_and_malformed() {
        assert!(!invalid_url_encoding(b""));
        assert!(!invalid_url_encoding(b"a%2f%FF"));
        assert!(invalid_url_encoding(b"%G0"));
        assert!(invalid_url_encoding(b"tail%"));
    }
    #[test]
    fn utf8_encoding_checks_boundaries_and_invalid_sequences() {
        assert!(!invalid_utf8_encoding(b""));
        assert!(!invalid_utf8_encoding("é😀".as_bytes()));
        for bad in [
            &[0x80][..],
            &[0xc0, 0x80],
            &[0xe2, 0x82],
            &[0xed, 0xa0, 0x80],
            &[0xf4, 0x90, 0x80, 0x80],
        ] {
            assert!(invalid_utf8_encoding(bad));
        }
    }
}

#[cfg(all(test, feature = "verification-components"))]
mod component_api_tests {
    use super::{ByteRange, ByteRangeErrorKind};

    #[test]
    fn initialization_preserves_only_completed_items() {
        for (parameter, kind) in [
            (b"".as_slice(), ByteRangeErrorKind::EmptyItem),
            (b"xxx", ByteRangeErrorKind::InvalidInteger),
            (b"256", ByteRangeErrorKind::OutOfRange),
            (b"90-65", ByteRangeErrorKind::DescendingRange),
        ] {
            let (range, status) = ByteRange::initialize_component(parameter);
            assert_eq!(status.unwrap_err().kind, kind);
            assert!(range.matches(b"TestCase"));
            assert!(range.matches(&[0, 255]));
            assert!(!range.matches(b""));
            assert!(ByteRange::parse(parameter).is_err());
        }
        let (range, status) = ByteRange::initialize_component(b"0,65-90,xxx,255");
        assert_eq!(status.unwrap_err().offset, 8);
        assert!(!range.matches(b"AZ\0"));
        assert!(range.matches(&[255]));
        let (range, status) = ByteRange::initialize_component(b"0-255");
        assert_eq!(status, Ok(()));
        assert!(!range.matches(&[0, 255]));
    }
}
