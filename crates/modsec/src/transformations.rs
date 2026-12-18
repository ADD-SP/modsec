//! Safe byte-oriented transformations used before operator evaluation.
//!
//! `Cow` keeps unchanged values borrowed and allocates only when a selected
//! transformation changes the bytes. Transformations are applied in source
//! order. `None` models `t:none`: it clears earlier transformations from the
//! current action list; it does not transform bytes itself.

use std::borrow::Cow;
use std::sync::Arc;

/// A transformation prepared for execution, including per-ruleset extensions.
#[derive(Clone)]
pub enum PreparedTransformation {
    BuiltIn(Transformation),
    Custom(Arc<dyn crate::extension::Transformation>),
}

/// Resolve a SecLang transformation name against the built-in vocabulary and
/// one loader's custom registry. Custom registrations intentionally take
/// precedence only for names that are not built-ins.
pub(crate) fn prepare(
    name: &str,
    registry: &crate::TransformationRegistry,
) -> Result<PreparedTransformation, String> {
    if let Some(builtin) = resolve_builtin(name) {
        return Ok(PreparedTransformation::BuiltIn(builtin));
    }
    registry
        .get(name)
        .map(PreparedTransformation::Custom)
        .ok_or_else(|| format!("unsupported transformation `{name}`"))
}

/// Resolve a transformation name against this loader's built-ins and custom registry.
/// This is a compilation-time operation; the returned immutable plan can be shared.
pub fn prepare_registered(
    name: &str,
    registry: &crate::TransformationRegistry,
) -> Result<PreparedTransformation, TransformationResolutionError> {
    prepare(name, registry).map_err(|_| TransformationResolutionError::UnknownName(name.to_owned()))
}

/// A transformation name could not be resolved during compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformationResolutionError {
    /// Neither a built-in nor this registry contains the requested name.
    UnknownName(String),
}
impl std::fmt::Display for TransformationResolutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownName(name) => write!(f, "unsupported transformation `{name}`"),
        }
    }
}
impl std::error::Error for TransformationResolutionError {}

impl std::fmt::Debug for PreparedTransformation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BuiltIn(t) => f.debug_tuple("BuiltIn").field(t).finish(),
            Self::Custom(t) => f.debug_tuple("Custom").field(t).finish(),
        }
    }
}

/// Apply one prepared extension or built-in transformation, retaining typed extension failures.
pub fn apply_prepared(
    input: &[u8],
    transformation: &PreparedTransformation,
) -> Result<Vec<u8>, crate::extension::TransformationError> {
    match transformation {
        PreparedTransformation::Custom(t) => t.transform(input),
        PreparedTransformation::BuiltIn(t) => {
            Ok(apply_transformations(input, std::slice::from_ref(t)).into_owned())
        }
    }
}

/// Apply one prepared transformation while preserving a custom provider's typed cause.
///
/// Unlike `apply_prepared`, this invokes the fallible `try_transform` hook.
/// Existing providers inherit a default implementation backed by `transform`.
pub fn try_apply_prepared(
    input: &[u8],
    transformation: &PreparedTransformation,
) -> Result<Vec<u8>, crate::extension::TransformationFailure> {
    apply_prepared_failure(input, transformation)
}

pub(crate) fn apply_prepared_failure(
    input: &[u8],
    transformation: &PreparedTransformation,
) -> Result<Vec<u8>, crate::extension::TransformationFailure> {
    match transformation {
        PreparedTransformation::Custom(t) => t.try_transform(input),
        PreparedTransformation::BuiltIn(t) => {
            Ok(apply_transformations(input, std::slice::from_ref(t)).into_owned())
        }
    }
}

/// Apply a compiled sequence while preserving the borrowed-input fast path until
/// a transformation actually needs owned bytes. `None` resets the sequence to
/// its original input, matching `t:none`; failures stop evaluation immediately.
pub fn apply_prepared_sequence<'a>(
    input: &'a [u8],
    transformations: &[PreparedTransformation],
    unicode_map: Option<&UnicodeMap>,
) -> Result<Cow<'a, [u8]>, crate::extension::TransformationError> {
    let start = transformations
        .iter()
        .rposition(|item| matches!(item, PreparedTransformation::BuiltIn(Transformation::None)))
        .map_or(0, |index| index + 1);
    let mut value: Option<Vec<u8>> = None;
    for transformation in &transformations[start..] {
        let current = value.as_deref().unwrap_or(input);
        value = Some(match transformation {
            PreparedTransformation::Custom(custom) => custom.transform(current)?,
            PreparedTransformation::BuiltIn(builtin) => apply_transformations_with_unicode_map(
                current,
                std::slice::from_ref(builtin),
                unicode_map.map(UnicodeMap::table),
            )
            .into_owned(),
        });
    }
    Ok(value.map_or(Cow::Borrowed(input), Cow::Owned))
}

/// Apply a prepared sequence in order, preserving typed custom-provider failures.
///
/// Processing stops at the first error. The last `t:none` resets the active
/// sequence to its original input, consistent with `apply_prepared_sequence`.
pub fn try_apply_prepared_sequence<'a>(
    input: &'a [u8],
    transformations: &[PreparedTransformation],
    unicode_map: Option<&UnicodeMap>,
) -> Result<Cow<'a, [u8]>, crate::extension::TransformationFailure> {
    apply_prepared_sequence_failure(input, transformations, unicode_map)
}

pub(crate) fn apply_prepared_sequence_failure<'a>(
    input: &'a [u8],
    transformations: &[PreparedTransformation],
    map: Option<&UnicodeMap>,
) -> Result<Cow<'a, [u8]>, crate::extension::TransformationFailure> {
    apply_prepared_sequence_observed(input, transformations, map, |_, _, _, _, _| {})
}

/// Runs the same sequence once; callbacks report only successfully completed steps.
pub(crate) fn apply_prepared_sequence_observed<'a>(
    input: &'a [u8],
    transformations: &[PreparedTransformation],
    map: Option<&UnicodeMap>,
    mut completed: impl FnMut(usize, &PreparedTransformation, &[u8], &[u8], Option<bool>),
) -> Result<Cow<'a, [u8]>, crate::extension::TransformationFailure> {
    let start = transformations
        .iter()
        .rposition(|item| matches!(item, PreparedTransformation::BuiltIn(Transformation::None)))
        .map_or(0, |index| index + 1);
    let mut value: Option<Vec<u8>> = None;
    for (index, transformation) in transformations.iter().enumerate().skip(start) {
        let current = value.as_deref().unwrap_or(input);
        let next = match transformation {
            PreparedTransformation::Custom(_) => apply_prepared_failure(current, transformation)?,
            PreparedTransformation::BuiltIn(builtin) => apply_transformations_with_unicode_map(
                current,
                std::slice::from_ref(builtin),
                map.map(UnicodeMap::table),
            )
            .into_owned(),
        };
        let changed = match native_change_status(transformation, current, &next) {
            NativeChangeStatus::Changed => Some(true),
            NativeChangeStatus::Unchanged => Some(false),
            NativeChangeStatus::Unknown => None,
        };
        completed(index, transformation, current, &next, changed);
        value = Some(next);
    }
    Ok(value.map_or(Cow::Borrowed(input), Cow::Owned))
}

/// Report the transformation's native application/change flag, which is not
/// universally equivalent to byte inequality (notably hashes and length).
/// Custom providers expose no such flag, so their successful invocation is
/// reported as applied by the established extension contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NativeChangeStatus {
    Changed,
    Unchanged,
    Unknown,
}

fn native_change_status(
    transformation: &PreparedTransformation,
    before: &[u8],
    after: &[u8],
) -> NativeChangeStatus {
    match transformation {
        PreparedTransformation::BuiltIn(
            Transformation::Length
            | Transformation::Md5
            | Transformation::Sha1
            | Transformation::Base64Encode
            | Transformation::Base64Decode
            | Transformation::Base64DecodeExt,
        ) => NativeChangeStatus::Changed,
        PreparedTransformation::BuiltIn(
            Transformation::ParityEven7bit
            | Transformation::ParityOdd7bit
            | Transformation::ParityZero7bit,
        ) => {
            if before.is_empty() {
                NativeChangeStatus::Unchanged
            } else {
                NativeChangeStatus::Changed
            }
        }
        PreparedTransformation::BuiltIn(
            Transformation::Trim
            | Transformation::CmdLine
            | Transformation::CompressWhitespace
            | Transformation::HtmlEntityDecode,
        ) => {
            if before.len() != after.len() {
                NativeChangeStatus::Changed
            } else {
                NativeChangeStatus::Unchanged
            }
        }
        PreparedTransformation::Custom(_) => NativeChangeStatus::Changed,
        // The generic Rust transform output is not evidence of every native
        // transform's `ret` semantics. Keep the status explicitly unknown.
        PreparedTransformation::BuiltIn(_) => NativeChangeStatus::Unknown,
    }
}

#[cfg(test)]
mod prepared_extension_tests {
    use super::*;
    use crate::extension::TransformationError;
    use std::error::Error as _;

    #[test]
    fn native_change_status_is_not_inferred_from_output_bytes() {
        let same_length = PreparedTransformation::BuiltIn(Transformation::Length);
        assert_eq!(
            native_change_status(&same_length, b"1", b"1"),
            NativeChangeStatus::Changed
        );
        let empty_parity = PreparedTransformation::BuiltIn(Transformation::ParityZero7bit);
        assert_eq!(
            native_change_status(&empty_parity, b"", b""),
            NativeChangeStatus::Unchanged
        );
        let spelling = PreparedTransformation::BuiltIn(Transformation::CmdLine);
        assert_eq!(
            native_change_status(&spelling, b"A", b"a"),
            NativeChangeStatus::Unchanged
        );
        let ordinary = PreparedTransformation::BuiltIn(Transformation::Lowercase);
        assert_eq!(
            native_change_status(&ordinary, b"abc", b"abc"),
            NativeChangeStatus::Unknown
        );
        assert_eq!(
            native_change_status(&ordinary, b"ABC", b"abc"),
            NativeChangeStatus::Unknown
        );
        // ModSecurity v3.0.17 html_entity_decode::inplace returns d != end:
        // its native ret flag is whether the resulting string length differs.
        let html = PreparedTransformation::BuiltIn(Transformation::HtmlEntityDecode);
        assert_eq!(
            native_change_status(&html, b"&amp;", b"&"),
            NativeChangeStatus::Changed
        );
        assert_eq!(
            native_change_status(&html, b"&unknown;", b"&unknown;"),
            NativeChangeStatus::Unchanged
        );
    }

    #[test]
    fn observed_status_comes_from_invoked_native_transformations() {
        use Transformation::*;
        type ObservedCase<'a> = (&'a [u8], Transformation, &'a [u8], Option<bool>);
        let cases: &[ObservedCase<'_>] = &[
            (b"AbC", Lowercase, b"abc", Option::None),
            (b"abc", Lowercase, b"abc", Option::None),
            (b"  leaf  ", Trim, b"leaf", Some(true)),
            (b"leaf", Trim, b"leaf", Some(false)),
            (b"FERN", CmdLine, b"fern", Some(false)),
            (b"leaf", Length, b"4", Some(true)),
            // The v3.0.17 UNIT fixture declares ret=1 for all five rows in
            // transformation-hash-base64.json, including invalid decode.
            (
                b"abc",
                Sha1,
                b"\xa9\x99\x3e\x36\x47\x06\x81\x6a\xba\x3e\x25\x71\x78\x50\xc2\x6c\x9c\xd0\xd8\x9d",
                Some(true),
            ),
            (
                b"abc",
                Md5,
                b"\x90\x01\x50\x98\x3c\xd2\x4f\xb0\xd6\x96\x3f\x7d\x28\xe1\x7f\x72",
                Some(true),
            ),
            (b"hello", Base64Encode, b"aGVsbG8=", Some(true)),
            (b"aGVsbG8=", Base64Decode, b"hello", Some(true)),
            (b"!!!!", Base64Decode, b"!!!!", Some(true)),
        ];
        for &(input, transformation, expected, status) in cases {
            let prepared = [PreparedTransformation::BuiltIn(transformation)];
            let mut observation: Option<(Vec<u8>, Vec<u8>, Option<bool>)> = Option::None;
            let output = apply_prepared_sequence_observed(
                input,
                &prepared,
                Option::None,
                |_, _, before, after, changed| {
                    observation = Some((before.to_vec(), after.to_vec(), changed));
                },
            )
            .unwrap();
            assert_eq!(output.as_ref(), expected);
            assert_eq!(
                observation,
                Some((input.to_vec(), expected.to_vec(), status))
            );
        }
    }

    #[test]
    fn original_v3017_html_entity_decode_unit_rows_replay_with_native_status() {
        use Transformation::HtmlEntityDecode;
        let cases: &[(&[u8], &[u8], bool)] = &[
            (b"javascript&colon;alert(1)", b"javascript:alert(1)", true),
            (b"it&apos;s", b"it's", true),
            (b"&num;&dollar;&percnt;&lpar;&rpar;&ast;&plus;&comma;&period;&sol;&semi;&equals;&quest;&commat;&excl;", b"#$%()*+,./;=?@!", true),
            (b"&lbrack;&bsol;&rbrack;&lowbar;&grave;&lbrace;&verbar;&rbrace;&Hat;", b"[\\]_`{|}^", true),
            (b"&lcub;&rcub;&lsqb;&rsqb;&vert;&VerticalLine;&midast;&UnderBar;&DiacriticalGrave;", b"{}[]||*_`", true),
            (b"&NewLine;&Tab;&shy;&NonBreakingSpace;", b"\n\t\xad\xa0", true),
            (b"&dollar;&lcub;jndi&colon;ldap&rcub;", b"${jndi:ldap}", true),
            (b"&caret;&hyphen;&tilde;", b"&caret;&hyphen;&tilde;", false),
            (b"&ltest;&amped;&gtfoo;", b"&ltest;&amped;&gtfoo;", false),
            (b"&COLON;&Apos;", b":'", true),
            (b"&ltest;", b"&ltest;", false),
            (b"&amped;", b"&amped;", false),
            (b"&gtfoo;", b"&gtfoo;", false),
            (b"&unknown;", b"&unknown;", false),
        ];
        for (index, &(input, expected, native_changed)) in cases.iter().enumerate() {
            let plan = [PreparedTransformation::BuiltIn(HtmlEntityDecode)];
            let mut observed = None;
            let output =
                apply_prepared_sequence_observed(input, &plan, None, |_, _, _, _, status| {
                    observed = status
                })
                .unwrap();
            assert_eq!(output.as_ref(), expected, "original row {}", index + 1);
            assert_eq!(
                observed,
                Some(native_changed),
                "native status row {}",
                index + 1
            );
        }
        // The official fixture's ret is 1 for rows 11-14 despite native
        // v3.0.17 returning false when decoded output length is unchanged.
    }

    #[test]
    fn multimatch_status_controls_actual_round_emission_and_keeps_outputs() {
        use Transformation::*;
        let transforms = [Lowercase, Lowercase, Length, ParityZero7bit]
            .into_iter()
            .map(PreparedTransformation::BuiltIn)
            .collect::<Vec<_>>();
        let rounds =
            prepared_multimatch_rounds_with_map(b"leaf", &transforms, Option::None).unwrap();
        assert_eq!(rounds, [b"leaf".to_vec(), b"4".to_vec(), b"4".to_vec()]);
        let transforms = [CmdLine, Uppercase]
            .into_iter()
            .map(PreparedTransformation::BuiltIn)
            .collect::<Vec<_>>();
        let rounds =
            prepared_multimatch_rounds_with_map(b"FERN", &transforms, Option::None).unwrap();
        assert_eq!(rounds, [b"FERN".to_vec(), b"FERN".to_vec()]);
    }

    #[derive(Debug)]
    struct Prefix;
    impl crate::extension::Transformation for Prefix {
        fn transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationError> {
            let mut out = b"fruit:".to_vec();
            out.extend_from_slice(value);
            Ok(out)
        }
    }

    #[test]
    fn prepared_custom_transformation_produces_bytes_and_preserves_typed_failure() {
        let prepared = PreparedTransformation::Custom(Arc::new(Prefix));
        assert_eq!(apply_prepared(b"apple", &prepared).unwrap(), b"fruit:apple");
        #[derive(Debug)]
        struct Fail;
        impl crate::extension::Transformation for Fail {
            fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
                Err(TransformationError("failed".into()))
            }
        }
        assert_eq!(
            apply_prepared(b"apple", &PreparedTransformation::Custom(Arc::new(Fail))),
            Err(TransformationError("failed".into()))
        );
    }

    #[test]
    fn prepared_sequence_composes_in_order_resets_and_borrows_without_changes() {
        let mut registry = crate::TransformationRegistry::new();
        registry.register("fruit", Prefix).unwrap();
        let custom = registry.prepare("fruit").unwrap();
        let lowercase = registry.prepare("lowercase").unwrap();
        let value =
            apply_prepared_sequence(b"APPLE", &[custom.clone(), lowercase.clone()], None).unwrap();
        assert_eq!(value.as_ref(), b"fruit:apple");
        let reset = apply_prepared_sequence(
            b"APPLE",
            &[
                lowercase,
                PreparedTransformation::BuiltIn(Transformation::None),
                custom,
            ],
            None,
        )
        .unwrap();
        assert_eq!(reset.as_ref(), b"fruit:APPLE");
        let unchanged = apply_prepared_sequence(b"APPLE", &[], None).unwrap();
        assert!(matches!(unchanged, Cow::Borrowed(b"APPLE")));
    }

    #[test]
    fn registry_prepares_custom_and_builtin_but_returns_typed_unknown_name() {
        let mut registry = crate::TransformationRegistry::new();
        registry.register("fruit", Prefix).unwrap();
        let custom = registry.prepare("fruit").unwrap();
        assert_eq!(apply_prepared(b"pear", &custom).unwrap(), b"fruit:pear");
        let builtin = registry.prepare("lowercase").unwrap();
        assert_eq!(apply_prepared(b"PEAR", &builtin).unwrap(), b"pear");
        assert!(matches!(
            registry.prepare("unknown"),
            Err(TransformationResolutionError::UnknownName(name)) if name == "unknown"
        ));
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<PreparedTransformation>();
    }

    #[test]
    fn public_fallible_paths_preserve_custom_source_and_stop_at_first_error() {
        use std::fmt;
        use std::sync::atomic::{AtomicUsize, Ordering};
        #[derive(Debug)]
        struct FruitError;
        impl fmt::Display for FruitError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("fruit failed")
            }
        }
        impl std::error::Error for FruitError {}
        #[derive(Debug)]
        struct Fail(Arc<AtomicUsize>);
        impl crate::extension::Transformation for Fail {
            fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
                Ok(b"legacy-hook".to_vec())
            }
            fn try_transform(
                &self,
                _: &[u8],
            ) -> Result<Vec<u8>, crate::extension::TransformationFailure> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err(crate::extension::TransformationFailure::new(FruitError))
            }
        }
        #[derive(Debug)]
        struct Count(Arc<AtomicUsize>);
        impl crate::extension::Transformation for Count {
            fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Ok(b"counted".to_vec())
            }
        }
        let calls = Arc::new(AtomicUsize::new(0));
        let fail = PreparedTransformation::Custom(Arc::new(Fail(calls.clone())));
        assert_eq!(
            try_apply_prepared(b"pear", &fail)
                .unwrap_err()
                .source()
                .unwrap()
                .to_string(),
            "fruit failed"
        );
        assert_eq!(apply_prepared(b"pear", &fail).unwrap(), b"legacy-hook");
        let prefix = PreparedTransformation::Custom(Arc::new(Prefix));
        let result = try_apply_prepared_sequence(
            b"pear",
            &[
                prefix,
                fail,
                PreparedTransformation::BuiltIn(Transformation::Lowercase),
            ],
            None,
        );
        assert_eq!(
            result.unwrap_err().source().unwrap().to_string(),
            "fruit failed"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        for failing_index in [0, 1, 2] {
            let invocations = Arc::new(AtomicUsize::new(0));
            let sequence = (0..3)
                .map(|index| {
                    if index == failing_index {
                        PreparedTransformation::Custom(Arc::new(Fail(invocations.clone())))
                    } else {
                        PreparedTransformation::Custom(Arc::new(Count(invocations.clone())))
                    }
                })
                .collect::<Vec<_>>();
            let error = try_apply_prepared_sequence(b"pear", &sequence, None).unwrap_err();
            assert_eq!(error.source().unwrap().to_string(), "fruit failed");
            assert_eq!(
                invocations.load(Ordering::SeqCst),
                failing_index + 1,
                "providers through the failing position run exactly once; later providers stop"
            );
        }
        assert_eq!(
            try_apply_prepared_sequence(b"pear", &[], None).unwrap(),
            Cow::Borrowed(b"pear".as_slice())
        );
    }
}

/// Parsed, immutable Unicode code-page mapping table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnicodeMap {
    code_page: u32,
    table: Box<[u8; 65536]>,
    mapped: Box<[bool; 65536]>,
}

impl UnicodeMap {
    /// Load a Unicode mapping text file for `code_page`.
    ///
    /// Sections start with a decimal code page; following `XXXX:YY` entries
    /// map Unicode code points to bytes until the next section.
    pub fn load(
        path: impl AsRef<std::path::Path>,
        code_page: u32,
    ) -> Result<Self, UnicodeMapError> {
        let text = std::fs::read_to_string(path).map_err(UnicodeMapError::Io)?;
        Self::parse(&text, code_page)
    }

    /// Load a mapping file, resolving relative paths against the directory
    /// containing its configuration source. Absolute paths are used unchanged.
    pub fn load_relative_to(
        path: impl AsRef<std::path::Path>,
        source: impl AsRef<std::path::Path>,
        code_page: u32,
    ) -> Result<Self, UnicodeMapError> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_owned()
        } else {
            source
                .as_ref()
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(path)
        };
        Self::load(resolved, code_page)
    }

    /// Parse a Unicode mapping text file for `code_page`.
    pub fn parse(text: &str, code_page: u32) -> Result<Self, UnicodeMapError> {
        let mut table = Box::new([b'?'; 65536]);
        let mut mapped = Box::new([false; 65536]);
        for (code, byte) in [
            (0x3002, b'.'),
            (0xff61, b'.'),
            (0xff0e, b'.'),
            (0x002e, b'.'),
        ] {
            table[code] = byte;
            mapped[code] = true;
        }
        let mut current = None;
        for token in text.split_ascii_whitespace() {
            if let Some((left, right)) = token.split_once(':') {
                if current != Some(code_page) {
                    continue;
                }
                // The reference format uses exactly four hex digits for a code
                // point and two for its mapped byte. Reject bad entries instead
                // of silently producing a partially initialized table.
                if left.len() != 4 || right.len() != 2 {
                    return Err(UnicodeMapError::Malformed(token.to_owned()));
                }
                let cp = u16::from_str_radix(left, 16)
                    .map_err(|_| UnicodeMapError::Malformed(token.to_owned()))?;
                let value = u8::from_str_radix(right, 16)
                    .map_err(|_| UnicodeMapError::Malformed(token.to_owned()))?;
                table[usize::from(cp)] = value;
                mapped[usize::from(cp)] = true;
            } else if let Ok(page) = token.parse::<u32>() {
                if current == Some(code_page) {
                    break;
                }
                current = Some(page);
            }
        }
        if current != Some(code_page) {
            return Err(UnicodeMapError::CodePageNotFound(code_page));
        }
        Ok(Self {
            code_page,
            table,
            mapped,
        })
    }

    /// Code page represented by this table.
    pub fn code_page(&self) -> u32 {
        self.code_page
    }
    pub(crate) fn table(&self) -> (&[u8; 65536], &[bool; 65536]) {
        (&self.table, &self.mapped)
    }
}

/// Unicode mapping input or file error.
#[derive(Debug)]
pub enum UnicodeMapError {
    /// File could not be read.
    Io(std::io::Error),
    /// A token was not a valid page or hexadecimal mapping.
    Malformed(String),
    /// Requested page has no section in the file.
    CodePageNotFound(u32),
}
impl std::fmt::Display for UnicodeMapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "cannot read Unicode map: {e}"),
            Self::Malformed(t) => write!(f, "malformed Unicode map token `{t}`"),
            Self::CodePageNotFound(p) => write!(f, "Unicode map has no code page {p}"),
        }
    }
}
impl std::error::Error for UnicodeMapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        if let Self::Io(e) = self {
            Some(e)
        } else {
            None
        }
    }
}

/// A supported byte transformation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transformation {
    /// Reset transformations collected earlier in the same action list.
    None,
    /// Convert ASCII uppercase bytes to lowercase.
    Lowercase,
    /// Convert ASCII lowercase bytes to uppercase.
    Uppercase,
    /// Represent valid non-ASCII UTF-8 code points as lowercase `%uXXXX` text.
    /// Invalid UTF-8 bytes and ASCII bytes are preserved unchanged.
    Utf8ToUnicode,
    /// Remove ASCII whitespace from both ends.
    Trim,
    /// Remove ASCII whitespace from the beginning only.
    TrimLeft,
    /// Remove ASCII whitespace from the end only.
    TrimRight,
    /// Replace each run of ASCII whitespace with a single space byte.
    CompressWhitespace,
    /// Lowercase ordinary bytes, remove selected quote/escape bytes, and
    /// collapse the transform's selected separators. This is purely a byte
    /// normalization; it does not interpret or execute the resulting text.
    CmdLine,
    /// Remove ASCII whitespace and the two byte values used by ModSecurity's
    /// byte-oriented non-breaking-space filter (0xA0 and 0xC2).
    RemoveWhitespace,
    /// Remove NUL bytes.
    RemoveNulls,
    /// Replace every NUL byte with an ASCII space.
    ReplaceNulls,
    /// Decode valid `%HH` escapes; malformed escapes are preserved verbatim.
    UrlDecode,
    /// Decode percent escapes, `+`, and `%uXXXX` using the default US-ASCII
    /// Unicode mapping (including full-width ASCII). Other mappings are not configurable yet.
    UrlDecodeUni,
    /// Encode each byte as two lowercase hexadecimal ASCII digits.
    HexEncode,
    /// Replace the input with its raw 20-byte SHA-1 digest.
    ///
    /// This is the v3 `sha1` transform; hexadecimal formatting is a separate
    /// transform (`HexEncode`) and may be composed afterward.
    Sha1,
    /// Replace the input with the raw 16-byte legacy MD5 digest. This is
    /// provided for compatibility only and is not suitable for security use.
    Md5,
    /// Decode a selected set of common HTML named and numeric character references.
    HtmlEntityDecode,
    /// Decode JavaScript backslash escapes, preserving malformed sequences.
    JsDecode,
    /// Decode ANSI-C-style escaped bytes (`\\n`, `\\xHH`, and octal escapes).
    EscapeSeqDecode,
    /// Decode CSS hexadecimal and single-character backslash escapes.
    CssDecode,
    /// Collapse ordinary dot segments and repeated separators in a path.
    NormalizePath,
    /// As `NormalizePath`, also treating backslashes as Windows separators.
    NormalizePathWin,
    /// Decode standard Base64; malformed input is preserved unchanged.
    Base64Decode,
    /// Forgivingly decode Base64, ignoring non-alphabet bytes.
    Base64DecodeExt,
    /// Encode input bytes as standard padded Base64.
    Base64Encode,
    /// Decode pairs of hexadecimal digits; invalid input is preserved unchanged.
    HexDecode,
    /// Decode hexadecimal byte runs introduced by a `0x`/`0X` marker.
    SqlHexDecode,
    /// Percent-encode bytes using the v3 urlEncode safe set.
    UrlEncode,
    /// Replace the input with its decimal byte length in ASCII.
    Length,
    /// Set the high bit so each byte has even parity over its low seven bits.
    ParityEven7bit,
    /// Set the high bit so each byte has odd parity over its low seven bits.
    ParityOdd7bit,
    /// Clear the high bit of every byte.
    ParityZero7bit,
    /// Replace each `/* ... */` comment with one space; unterminated comments
    /// consume the rest of the input and are also replaced with one space.
    ReplaceComments,
    /// Remove comment delimiter bytes (`/*`, `*/`, `<!--`, `-->`, `--`, `#`).
    RemoveCommentsChar,
    /// Remove C/HTML block comments; replace `#` and `--` tail comments with a space.
    RemoveComments,
}

/// Resolve a SecLang transformation name to its built-in implementation.
/// Built-in spellings use the ASCII case-insensitive matching of the v3 SecLang scanner.
pub(crate) fn resolve_builtin(name: &str) -> Option<Transformation> {
    if name.eq_ignore_ascii_case("none") {
        return Some(Transformation::None);
    }
    let canonical = [
        ("lowercase", "lowercase"),
        ("uppercase", "uppercase"),
        ("trimLeft", "trimLeft"),
        ("trimRight", "trimRight"),
        ("replaceNulls", "replaceNulls"),
        ("utf8toUnicode", "utf8toUnicode"),
        ("trim", "trim"),
        ("removeWhitespace", "removeWhitespace"),
        ("removeNulls", "removeNulls"),
        ("urlDecode", "urlDecode"),
        ("urlDecodeUni", "urlDecodeUni"),
        ("hexEncode", "hexEncode"),
        ("sha1", "sha1"),
        ("md5", "md5"),
        ("htmlEntityDecode", "htmlEntityDecode"),
        ("jsDecode", "jsDecode"),
        ("escapeSeqDecode", "escapeSeqDecode"),
        ("cssDecode", "cssDecode"),
        ("normalizePath", "normalizePath"),
        ("normalisePath", "normalisePath"),
        ("normalizePathWin", "normalizePathWin"),
        ("normalisePathWin", "normalisePathWin"),
        ("base64Decode", "base64Decode"),
        ("base64DecodeExt", "base64DecodeExt"),
        ("base64Encode", "base64Encode"),
        ("hexDecode", "hexDecode"),
        ("sqlHexDecode", "sqlHexDecode"),
        ("urlEncode", "urlEncode"),
        ("length", "length"),
        ("parityEven7bit", "parityEven7bit"),
        ("parityOdd7bit", "parityOdd7bit"),
        ("parityZero7bit", "parityZero7bit"),
        ("compressWhitespace", "compressWhitespace"),
        ("cmdLine", "cmdLine"),
        ("replaceComments", "replaceComments"),
        ("removeCommentsChar", "removeCommentsChar"),
        ("removeComments", "removeComments"),
    ]
    .iter()
    .find(|(spelling, _)| spelling.eq_ignore_ascii_case(name))?
    .1;
    Some(match canonical {
        "lowercase" => Transformation::Lowercase,
        "uppercase" => Transformation::Uppercase,
        "trimLeft" => Transformation::TrimLeft,
        "trimRight" => Transformation::TrimRight,
        "replaceNulls" => Transformation::ReplaceNulls,
        "utf8toUnicode" => Transformation::Utf8ToUnicode,
        "trim" => Transformation::Trim,
        "removeWhitespace" => Transformation::RemoveWhitespace,
        "removeNulls" => Transformation::RemoveNulls,
        "urlDecode" => Transformation::UrlDecode,
        "urlDecodeUni" => Transformation::UrlDecodeUni,
        "hexEncode" => Transformation::HexEncode,
        "sha1" => Transformation::Sha1,
        "md5" => Transformation::Md5,
        "htmlEntityDecode" => Transformation::HtmlEntityDecode,
        "jsDecode" => Transformation::JsDecode,
        "escapeSeqDecode" => Transformation::EscapeSeqDecode,
        "cssDecode" => Transformation::CssDecode,
        "normalizePath" | "normalisePath" => Transformation::NormalizePath,
        "normalizePathWin" | "normalisePathWin" => Transformation::NormalizePathWin,
        "base64Decode" => Transformation::Base64Decode,
        "base64DecodeExt" => Transformation::Base64DecodeExt,
        "base64Encode" => Transformation::Base64Encode,
        "hexDecode" => Transformation::HexDecode,
        "sqlHexDecode" => Transformation::SqlHexDecode,
        "urlEncode" => Transformation::UrlEncode,
        "length" => Transformation::Length,
        "parityEven7bit" => Transformation::ParityEven7bit,
        "parityOdd7bit" => Transformation::ParityOdd7bit,
        "parityZero7bit" => Transformation::ParityZero7bit,
        "compressWhitespace" => Transformation::CompressWhitespace,
        "cmdLine" => Transformation::CmdLine,
        "replaceComments" => Transformation::ReplaceComments,
        "removeCommentsChar" => Transformation::RemoveCommentsChar,
        "removeComments" => Transformation::RemoveComments,
        _ => return None,
    })
}

/// Apply a transformation list to bytes, preserving an input borrow when possible.
///
/// A `None` entry resets the pending list, matching its role as a transform-list
/// control action. If there is no effective transformation, the returned `Cow`
/// borrows `input`.
///
/// ```
/// use modsec::{apply_transformations, Transformation};
/// let result = apply_transformations(
///     b"%48ELLO", &[Transformation::UrlDecode, Transformation::Lowercase]);
/// assert_eq!(result.as_ref(), b"hello");
/// ```
pub fn apply_transformations<'a>(
    input: &'a [u8],
    transformations: &[Transformation],
) -> Cow<'a, [u8]> {
    apply_transformations_with_unicode_map(input, transformations, None)
}

/// Apply transformations using an explicit Unicode map for `urlDecodeUni`.
/// Mapped entries take precedence. A missing entry uses the same low-byte
/// fallback as conversion without a map, with U+FF01..U+FF5E folded to ASCII.
/// Other transformations and standalone defaults are unchanged.
pub fn apply_transformations_with_map<'a>(
    input: &'a [u8],
    transformations: &[Transformation],
    unicode_map: &UnicodeMap,
) -> Cow<'a, [u8]> {
    apply_transformations_with_unicode_map(input, transformations, Some(unicode_map.table()))
}

pub(crate) fn apply_transformations_with_unicode_map<'a>(
    input: &'a [u8],
    transformations: &[Transformation],
    unicode_map: Option<(&[u8; 65536], &[bool; 65536])>,
) -> Cow<'a, [u8]> {
    let start = transformations
        .iter()
        .rposition(|item| *item == Transformation::None)
        .map_or(0, |index| index + 1);
    let mut value = Cow::Borrowed(input);
    for transformation in &transformations[start..] {
        value = match transformation {
            Transformation::None => value,
            Transformation::Lowercase => map_if_changed(value, |byte| byte.to_ascii_lowercase()),
            Transformation::Uppercase => map_if_changed(value, |byte| byte.to_ascii_uppercase()),
            Transformation::Utf8ToUnicode => utf8_to_unicode(value),
            Transformation::Trim => trim(value),
            Transformation::TrimLeft => trim_left(value),
            Transformation::TrimRight => trim_right(value),
            Transformation::CompressWhitespace => compress_whitespace(value),
            Transformation::CmdLine => cmd_line(value),
            Transformation::RemoveWhitespace => remove_whitespace(value),
            Transformation::RemoveNulls => remove_nulls(value),
            Transformation::ReplaceNulls => {
                map_if_changed(value, |byte| if byte == 0 { b' ' } else { byte })
            }
            Transformation::UrlDecode => url_decode(value),
            Transformation::UrlDecodeUni => url_decode_uni(value, unicode_map),
            Transformation::HexEncode => hex_encode(value),
            Transformation::Sha1 => sha1(value),
            Transformation::Md5 => md5(value),
            Transformation::HtmlEntityDecode => html_entity_decode(value),
            Transformation::JsDecode => js_decode(value),
            Transformation::EscapeSeqDecode => escape_seq_decode(value),
            Transformation::CssDecode => css_decode(value),
            Transformation::NormalizePath => normalize_path(value, false),
            Transformation::NormalizePathWin => normalize_path(value, true),
            Transformation::Base64Decode => base64_decode(value),
            Transformation::Base64DecodeExt => base64_decode_ext(value),
            Transformation::Base64Encode => base64_encode(value),
            Transformation::HexDecode => hex_decode(value),
            Transformation::SqlHexDecode => sql_hex_decode(value),
            Transformation::UrlEncode => url_encode(value),
            Transformation::Length => Cow::Owned(value.len().to_string().into_bytes()),
            Transformation::ParityEven7bit => parity_7bit(value, true),
            Transformation::ParityOdd7bit => parity_7bit(value, false),
            Transformation::ParityZero7bit => map_if_changed(value, |byte| byte & 0x7f),
            Transformation::ReplaceComments => replace_comments(value),
            Transformation::RemoveCommentsChar => remove_comments_char(value),
            Transformation::RemoveComments => remove_comments(value),
        };
    }
    value
}

fn parity_7bit(value: Cow<'_, [u8]>, even: bool) -> Cow<'_, [u8]> {
    map_if_changed(value, |byte| {
        let low = byte & 0x7f;
        let odd_ones = low.count_ones() % 2 != 0;
        if odd_ones == even { low | 0x80 } else { low }
    })
}

fn sql_hex_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut output = Vec::with_capacity(input.len());
    let mut index = 0;
    let mut changed = false;
    while index < input.len() {
        if index + 3 < input.len()
            && input[index] == b'0'
            && input[index + 1].eq_ignore_ascii_case(&b'x')
            && input[index + 2].is_ascii_hexdigit()
            && input[index + 3].is_ascii_hexdigit()
        {
            changed = true;
            index += 2;
            while index + 1 < input.len() {
                if !input[index].is_ascii_hexdigit() || !input[index + 1].is_ascii_hexdigit() {
                    break;
                }
                let (high, low) = (hex_digit(input[index]), hex_digit(input[index + 1]));
                output.push((high << 4) | low);
                index += 2;
            }
        } else {
            output.push(input[index]);
            index += 1;
        }
    }
    if changed { Cow::Owned(output) } else { value }
}

#[allow(dead_code)]
pub(crate) fn transformation_rounds_with_map(
    input: &[u8],
    transformations: &[Transformation],
    unicode_map: Option<&UnicodeMap>,
) -> Vec<Vec<u8>> {
    let mut rounds = Vec::with_capacity(transformations.len() + 1);
    let mut current = input.to_vec();
    rounds.push(current.clone());
    for transformation in transformations {
        current = if *transformation == Transformation::None {
            input.to_vec()
        } else if let Some(map) = unicode_map {
            apply_transformations_with_map(&current, std::slice::from_ref(transformation), map)
                .into_owned()
        } else {
            apply_transformations(&current, std::slice::from_ref(transformation)).into_owned()
        };
        rounds.push(current.clone());
    }
    rounds
}

pub(crate) fn prepared_transformation_rounds_with_map(
    input: &[u8],
    transformations: &[PreparedTransformation],
    map: Option<&UnicodeMap>,
) -> Result<Vec<Vec<u8>>, crate::extension::TransformationFailure> {
    prepared_rounds(input, transformations, map, false)
}

/// Native multiMatch retains the original subject and transformation applications,
/// not every intermediate result and not a set of distinct byte strings.
pub(crate) fn prepared_multimatch_rounds_with_map(
    input: &[u8],
    transformations: &[PreparedTransformation],
    map: Option<&UnicodeMap>,
) -> Result<Vec<Vec<u8>>, crate::extension::TransformationFailure> {
    prepared_rounds(input, transformations, map, true)
}

fn prepared_rounds(
    input: &[u8],
    transformations: &[PreparedTransformation],
    map: Option<&UnicodeMap>,
    applications_only: bool,
) -> Result<Vec<Vec<u8>>, crate::extension::TransformationFailure> {
    let mut rounds = Vec::with_capacity(transformations.len() + 1);
    rounds.push(input.to_vec());
    let mut current = input.to_vec();
    let start = transformations
        .iter()
        .rposition(|item| matches!(item, PreparedTransformation::BuiltIn(Transformation::None)))
        .map_or(0, |index| index + 1);
    for transformation in &transformations[start..] {
        let next = match transformation {
            PreparedTransformation::BuiltIn(t) => apply_transformations_with_unicode_map(
                &current,
                std::slice::from_ref(t),
                map.map(UnicodeMap::table),
            )
            .into_owned(),
            PreparedTransformation::Custom(_) => apply_prepared_failure(&current, transformation)?,
        };
        let status = native_change_status(transformation, &current, &next);
        // Round emission and native status observation are separate concerns:
        // Round collection is not the native status observation. For unknown
        // built-ins, preserve the established output-based round behavior,
        // without passing that inference to the observer as native status.
        let applied = match status {
            NativeChangeStatus::Changed => true,
            NativeChangeStatus::Unchanged => false,
            NativeChangeStatus::Unknown => current != next,
        };
        if !applications_only || applied {
            rounds.push(next.clone());
        }
        current = next;
    }
    Ok(rounds)
}

fn replace_comments(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    let mut in_comment = false;
    let mut changed = false;
    while i < input.len() {
        if in_comment {
            if input.get(i..i + 2) == Some(b"*/") {
                in_comment = false;
                out.push(b' ');
                i += 2;
            } else {
                i += 1;
            }
        } else if input.get(i..i + 2) == Some(b"/*") {
            changed = true;
            in_comment = true;
            i += 2;
        } else {
            out.push(input[i]);
            i += 1;
        }
    }
    if in_comment {
        out.push(b' ');
    }
    if changed { Cow::Owned(out) } else { value }
}

fn remove_comments_char(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let skip = if input.get(i..i + 4) == Some(b"<!--") {
            4
        } else if input.get(i..i + 3) == Some(b"-->") {
            3
        } else if input.get(i..i + 2) == Some(b"/*")
            || input.get(i..i + 2) == Some(b"*/")
            || input.get(i..i + 2) == Some(b"--")
        {
            2
        } else if input[i] == b'#' {
            1
        } else {
            out.push(input[i]);
            i += 1;
            continue;
        };
        i += skip;
    }
    if out == input { value } else { Cow::Owned(out) }
}

fn remove_comments(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let (mut i, mut in_comment, mut changed) = (0, false, false);
    while i < input.len() {
        if in_comment {
            if input.get(i..i + 2) == Some(b"*/") {
                in_comment = false;
                i += 2;
            } else if input.get(i..i + 3) == Some(b"-->") {
                in_comment = false;
                i += 3;
            } else {
                i += 1;
            }
        } else if input.get(i..i + 2) == Some(b"/*") {
            in_comment = true;
            changed = true;
            i += 2;
        } else if input.get(i..i + 4) == Some(b"<!--") {
            in_comment = true;
            changed = true;
            i += 4;
        } else if input.get(i..i + 2) == Some(b"--") || input[i] == b'#' {
            out.push(b' ');
            changed = true;
            break;
        } else {
            out.push(input[i]);
            i += 1;
        }
    }
    if in_comment {
        out.push(b' ');
    }
    if changed { Cow::Owned(out) } else { value }
}

fn utf8_to_unicode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let first = input[i];
        if first < 0x80 {
            out.push(first);
            i += 1;
            continue;
        }
        let width = match first {
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => 0,
        };
        let Some(bytes) = input.get(i..i.saturating_add(width)) else {
            out.push(first);
            i += 1;
            continue;
        };
        let valid = width != 0 && std::str::from_utf8(bytes).is_ok();
        if !valid {
            out.push(first);
            i += 1;
            continue;
        }
        let character = std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| s.chars().next());
        if let Some(character) = character {
            out.extend_from_slice(format!("%u{:04x}", character as u32).as_bytes());
            i += width;
        } else {
            out.push(first);
            i += 1;
        }
    }
    if out == input { value } else { Cow::Owned(out) }
}

fn normalize_path(value: Cow<'_, [u8]>, win: bool) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    if input.is_empty() {
        return value;
    }
    let separator = |b: u8| b == b'/' || (win && b == b'\\');
    let absolute = separator(input[0]);
    let trailing = separator(*input.last().unwrap_or(&0));
    let mut segments: Vec<&[u8]> = Vec::new();
    let mut hit_root = false;
    let mut start = 0;
    for i in 0..=input.len() {
        if i == input.len() || separator(input[i]) {
            let part = &input[start..i];
            if part == b"." {
            } else if part == b".." {
                if absolute {
                    if !segments.is_empty() {
                        segments.pop();
                    }
                } else if !hit_root && segments.last().is_some_and(|s| *s != b"..") {
                    segments.pop();
                    if segments.is_empty() {
                        hit_root = true;
                    }
                } else {
                    hit_root = true;
                    segments.push(part);
                }
            } else if !part.is_empty() {
                segments.push(part);
                hit_root = false;
            }
            start = i + 1;
        }
    }
    let mut out = Vec::with_capacity(input.len());
    if absolute {
        out.push(b'/');
    }
    for (n, part) in segments.iter().enumerate() {
        if n > 0 {
            out.push(b'/');
        }
        out.extend_from_slice(part);
    }
    if trailing && !out.is_empty() && out.last() != Some(&b'/') {
        out.push(b'/');
    }
    if out == input { value } else { Cow::Owned(out) }
}

fn base64_decode_ext(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    if input.is_empty() {
        return value;
    }
    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut accumulator = 0_u32;
    let mut bits = 0_u8;
    let mut symbols = 0_usize;
    for (index, &byte) in input.iter().enumerate() {
        if byte == b'=' {
            // v3.0.17 only treats padding as an early failure when the
            // following byte is not another '=' and the decoded-symbol
            // count leaves a single incomplete sextet.
            if symbols % 4 == 1 && input.get(index + 1) != Some(&b'=') {
                return Cow::Owned(Vec::new());
            }
            continue;
        }
        let digit = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        symbols += 1;
        accumulator = (accumulator << 6) | u32::from(digit);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
            accumulator &= (1 << bits) - 1;
        }
    }
    if symbols % 4 == 1 {
        return Cow::Owned(Vec::new());
    }
    if output == input {
        value
    } else {
        Cow::Owned(output)
    }
}

fn base64_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    if input.is_empty() {
        return value;
    }
    // v3.0.17's strict decoder passes strlen(data.c_str()) to mbedtls.
    // Only the prefix before the first NUL is decoded; a rejected prefix
    // must still return the entire original value, including its suffix.
    let input = &input[..input
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(input.len())];
    // The released decoder permits spaces at the end of a line or buffer,
    // but not between digits on the same line. Keep the original input as
    // the fallback for rejected layouts.
    let mut compact = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        match input[index] {
            b'\r' if input.get(index + 1) == Some(&b'\n') => index += 2,
            b'\n' => index += 1,
            b' ' => {
                while input.get(index) == Some(&b' ') {
                    index += 1;
                }
                if index == input.len() {
                    break;
                }
                if input[index] != b'\n'
                    && !(input[index] == b'\r' && input.get(index + 1) == Some(&b'\n'))
                {
                    return value;
                }
            }
            b'\r' | b'\t' | 0x0b | 0x0c => return value,
            byte => {
                compact.push(byte);
                index += 1;
            }
        }
    }
    let encoded = compact.as_slice();
    if !encoded.contains(&b'=') && !encoded.len().is_multiple_of(4) {
        return value;
    }
    let mut output = Vec::with_capacity(encoded.len() * 3 / 4);
    let mut accumulator = 0_u32;
    let mut bits = 0_u8;
    for (index, &byte) in encoded.iter().enumerate() {
        if byte == b'=' {
            let remaining = &encoded[index..];
            if remaining.len() > 2
                || remaining.iter().any(|b| *b != b'=')
                || !matches!(bits, 2 | 4)
                || (bits == 4 && remaining.len() != 2)
                || (bits == 2 && remaining.len() != 1)
            {
                return value;
            }
            break;
        }
        let digit = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return value,
        };
        accumulator = (accumulator << 6) | u32::from(digit);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
            accumulator &= (1 << bits) - 1;
        }
    }
    if bits == 6 || accumulator != 0 {
        return value;
    }
    Cow::Owned(output)
}

fn sha1(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    use sha1::Digest;
    let digest = sha1::Sha1::digest(value.as_ref());
    Cow::Owned(digest.to_vec())
}

fn md5(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    use md5::Digest;
    Cow::Owned(md5::Md5::digest(value.as_ref()).to_vec())
}

fn base64_encode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let input = value.as_ref();
    let mut output = Vec::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let a = chunk[0];
        let b = *chunk.get(1).unwrap_or(&0);
        let c = *chunk.get(2).unwrap_or(&0);
        output.extend_from_slice(&[
            TABLE[(a >> 2) as usize],
            TABLE[(((a & 3) << 4) | (b >> 4)) as usize],
        ]);
        output.push(if chunk.len() > 1 {
            TABLE[(((b & 15) << 2) | (c >> 6)) as usize]
        } else {
            b'='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(c & 63) as usize]
        } else {
            b'='
        });
    }
    Cow::Owned(output)
}

fn hex_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    if input.is_empty() {
        return value;
    }
    let mut output = Vec::with_capacity(input.len() / 2);
    for pair in input[..input.len() / 2 * 2].chunks(2) {
        if let [high, low] = pair {
            // x2c multiplies and adds unsigned bytes, rather than OR-ing
            // nibbles: out-of-alphabet digits can exceed 15.
            output.push(
                hex_digit(*high)
                    .wrapping_mul(16)
                    .wrapping_add(hex_digit(*low)),
            );
        }
    }
    Cow::Owned(output)
}

fn url_encode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let mut output = Vec::with_capacity(value.len().saturating_mul(3));
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in value.as_ref() {
        if byte == b' ' {
            output.push(b'+');
        } else if byte == b'*' || byte.is_ascii_alphanumeric() {
            output.push(byte);
        } else {
            output.extend_from_slice(&[b'%', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
        }
    }
    Cow::Owned(output)
}

fn html_entity_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    // The reference consumes whole alphanumeric names and numeric digit runs;
    // a trailing semicolon is optional. Unknown names remain unchanged.
    let bytes = value.as_ref();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            let rest = &bytes[i..];
            let name_end = 1 + rest[1..]
                .iter()
                .take_while(|byte| byte.is_ascii_alphanumeric())
                .count();
            if let Some(decoded) = decode_named_entity(&rest[1..name_end]) {
                out.push(decoded);
                i += name_end + usize::from(rest.get(name_end) == Some(&b';'));
                continue;
            }
            if rest.starts_with(b"&#") {
                let hex_mode = rest.get(2).is_some_and(|b| matches!(b, b'x' | b'X'));
                let start = if hex_mode { 3 } else { 2 };
                let mut end = start;
                while let Some(byte) = rest.get(end) {
                    let valid = if hex_mode {
                        hex(*byte).is_some()
                    } else {
                        byte.is_ascii_digit()
                    };
                    if !valid {
                        break;
                    }
                    end += 1;
                }
                if end > start {
                    // Match positive strtol conversion followed by unsigned-char
                    // narrowing, including saturation at the platform's LONG_MAX.
                    // Digits were validated above; no text/UTF-8 conversion is needed.
                    let radix = if hex_mode { 16 } else { 10 };
                    let parsed = rest[start..end].iter().fold(0_u64, |number, byte| {
                        let digit = if hex_mode {
                            // The scan above accepts only hexadecimal digits.
                            u64::from(hex(*byte).unwrap_or(0))
                        } else {
                            u64::from(*byte - b'0')
                        };
                        number
                            .saturating_mul(radix)
                            .saturating_add(digit)
                            .min(std::ffi::c_long::MAX as u64)
                    });
                    out.push(parsed as u8);
                    i += end + usize::from(rest.get(end) == Some(&b';'));
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    if out == bytes { value } else { Cow::Owned(out) }
}

// ModSecurity 3.0.17 recognizes this single-byte name set case-insensitively.
// Preserve byte semantics; unknown and multi-byte names remain unchanged.
fn decode_named_entity(name: &[u8]) -> Option<u8> {
    const ENTITIES: &[(&[u8], u8)] = &[
        (b"amp", b'&'),
        (b"apos", b'\''),
        (b"ast", b'*'),
        (b"bsol", b'\\'),
        (b"colon", b':'),
        (b"comma", b','),
        (b"commat", b'@'),
        (b"diacriticalgrave", b'`'),
        (b"dollar", b'$'),
        (b"equals", b'='),
        (b"excl", b'!'),
        (b"grave", b'`'),
        (b"gt", b'>'),
        (b"hat", b'^'),
        (b"lbrace", b'{'),
        (b"lbrack", b'['),
        (b"lcub", b'{'),
        (b"lowbar", b'_'),
        (b"lpar", b'('),
        (b"lsqb", b'['),
        (b"lt", b'<'),
        (b"midast", b'*'),
        (b"nbsp", 0xa0),
        (b"newline", b'\n'),
        (b"nonbreakingspace", 0xa0),
        (b"num", b'#'),
        (b"percnt", b'%'),
        (b"period", b'.'),
        (b"plus", b'+'),
        (b"quest", b'?'),
        (b"quot", b'"'),
        (b"rbrace", b'}'),
        (b"rbrack", b']'),
        (b"rcub", b'}'),
        (b"rpar", b')'),
        (b"rsqb", b']'),
        (b"semi", b';'),
        (b"shy", 0xad),
        (b"sol", b'/'),
        (b"tab", b'\t'),
        (b"underbar", b'_'),
        (b"verbar", b'|'),
        (b"vert", b'|'),
        (b"verticalline", b'|'),
    ];
    ENTITIES.iter().find_map(|(entity, value)| {
        (entity.len() == name.len() && entity.eq_ignore_ascii_case(name)).then_some(*value)
    })
}

fn escape_seq_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    let mut changed = false;
    while i < input.len() {
        if input[i] != b'\\' || i + 1 == input.len() {
            out.push(input[i]);
            i += 1;
            continue;
        }
        changed = true;
        let escaped = input[i + 1];
        let simple = match escaped {
            b'a' => Some(7),
            b'b' => Some(8),
            b'f' => Some(12),
            b'n' => Some(b'\n'),
            b'r' => Some(b'\r'),
            b't' => Some(b'\t'),
            b'v' => Some(11),
            b'\\' => Some(b'\\'),
            b'?' => Some(b'?'),
            b'\'' => Some(b'\''),
            b'"' => Some(b'"'),
            _ => None,
        };
        if let Some(byte) = simple {
            out.push(byte);
            i += 2;
        } else if matches!(escaped, b'x' | b'X')
            && input.get(i + 2).is_some_and(u8::is_ascii_hexdigit)
            && input.get(i + 3).is_some_and(u8::is_ascii_hexdigit)
        {
            out.push((hex_digit(input[i + 2]) << 4) | hex_digit(input[i + 3]));
            i += 4;
        } else if (b'0'..=b'7').contains(&escaped) {
            let mut end = i + 1;
            let mut byte = 0u8;
            while end < input.len() && end < i + 4 && (b'0'..=b'7').contains(&input[end]) {
                byte = byte.wrapping_mul(8).wrapping_add(input[end] - b'0');
                end += 1;
            }
            out.push(byte);
            i = end;
        } else {
            out.push(escaped);
            i += 2;
        }
    }
    if changed { Cow::Owned(out) } else { value }
}

fn css_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let input = value.as_ref();
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if input[i] != b'\\' {
            out.push(input[i]);
            i += 1;
            continue;
        }
        i += 1;
        if i == input.len() {
            break;
        }
        let start = i;
        while i < input.len() && i - start < 6 && input[i].is_ascii_hexdigit() {
            i += 1;
        }
        let count = i - start;
        if count > 0 {
            let byte = if count == 1 {
                hex_digit(input[start])
            } else {
                (hex_digit(input[i - 2]) << 4) | hex_digit(input[i - 1])
            };
            let full_width = match count {
                4 => true,
                5 => input[start] == b'0',
                6 => input[start] == b'0' && input[start + 1] == b'0',
                _ => false,
            };
            if full_width
                && (1..0x5f).contains(&byte)
                && input[i - 3].eq_ignore_ascii_case(&b'f')
                && input[i - 4].eq_ignore_ascii_case(&b'f')
            {
                out.push(byte + 0x20);
            } else {
                out.push(byte);
            }
            if input.get(i).is_some_and(u8::is_ascii_whitespace) {
                i += 1;
            }
        } else if input[i] == b'\n' {
            i += 1;
        } else {
            out.push(input[i]);
            i += 1;
        }
    }
    if out == input { value } else { Cow::Owned(out) }
}

fn hex_digit(byte: u8) -> u8 {
    // ModSecurity v3.0.17's xsingle2c uses this ASCII bit-folding formula
    // without validating the digit alphabet. Preserve its byte-wrapping result
    // for non-hex bytes as well as its ordinary hexadecimal conversion.
    if byte >= b'A' {
        (byte & 0xdf).wrapping_sub(b'A').wrapping_add(10)
    } else {
        byte.wrapping_sub(b'0')
    }
}

fn js_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let bytes = value.as_ref();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\\' || i + 1 == bytes.len() {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let next = bytes[i + 1];
        if next == b'u'
            && i + 5 < bytes.len()
            && let (Some(a), Some(b), Some(c), Some(d)) = (
                hex(bytes[i + 2]),
                hex(bytes[i + 3]),
                hex(bytes[i + 4]),
                hex(bytes[i + 5]),
            )
        {
            let high = (a << 4) | b;
            let mut low = (c << 4) | d;
            if low > 0 && low < 0x5f && high.eq_ignore_ascii_case(&0xff) {
                low += 0x20;
            }
            out.push(low);
            i += 6;
        } else if next == b'x'
            && i + 3 < bytes.len()
            && let (Some(a), Some(b)) = (hex(bytes[i + 2]), hex(bytes[i + 3]))
        {
            out.push((a << 4) | b);
            i += 4;
        } else if (b'0'..=b'7').contains(&next) {
            let mut end = i + 1;
            while end < bytes.len() && end < i + 4 && (b'0'..=b'7').contains(&bytes[end]) {
                end += 1;
            }
            if end - (i + 1) == 3 && bytes[i + 1] > b'3' {
                end -= 1;
            }
            let decoded = bytes[i + 1..end]
                .iter()
                .fold(0u16, |acc, digit| acc * 8 + u16::from(digit - b'0'));
            out.push(decoded as u8);
            i = end;
        } else {
            out.push(match next {
                b'a' => 7,
                b'b' => 8,
                b'f' => 12,
                b'n' => 10,
                b'r' => 13,
                b't' => 9,
                b'v' => 11,
                other => other,
            });
            i += 2;
        }
    }
    if out == bytes { value } else { Cow::Owned(out) }
}

fn map_if_changed<'a>(value: Cow<'a, [u8]>, map: impl Fn(u8) -> u8) -> Cow<'a, [u8]> {
    if value.iter().all(|byte| map(*byte) == *byte) {
        return value;
    }
    Cow::Owned(value.iter().map(|byte| map(*byte)).collect())
}

fn trim(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let start = value
        .iter()
        .position(|byte| !is_trim_whitespace(*byte))
        .unwrap_or(value.len());
    let end = value
        .iter()
        .rposition(|byte| !is_trim_whitespace(*byte))
        .map_or(start, |i| i + 1);
    if start == 0 && end == value.len() {
        value
    } else {
        Cow::Owned(value[start..end].to_vec())
    }
}

fn trim_left(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let start = value
        .iter()
        .position(|byte| !is_trim_whitespace(*byte))
        .unwrap_or(value.len());
    if start == 0 {
        value
    } else {
        Cow::Owned(value[start..].to_vec())
    }
}

fn trim_right(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let end = value
        .iter()
        .rposition(|byte| !is_trim_whitespace(*byte))
        .map_or(0, |index| index + 1);
    if end == value.len() {
        value
    } else {
        Cow::Owned(value[..end].to_vec())
    }
}

// ModSecurity's default C-locale trim semantics include vertical tab, which
// Rust's `u8::is_ascii_whitespace` intentionally does not classify as space.
fn is_trim_whitespace(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == b'\x0b'
}

fn remove_nulls(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    if !value.contains(&0) {
        value
    } else {
        Cow::Owned(value.iter().copied().filter(|byte| *byte != 0).collect())
    }
}

fn remove_whitespace(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    if !value.iter().any(|byte| is_modsec_whitespace(*byte)) {
        return value;
    }
    Cow::Owned(
        value
            .iter()
            .copied()
            .filter(|byte| !is_modsec_whitespace(*byte))
            .collect(),
    )
}

fn is_modsec_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r' | 0xa0 | 0xc2)
}

fn url_decode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let bytes = value.as_ref();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'+' {
            decoded.push(b' ');
            index += 1;
            continue;
        }
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            decoded.push((high << 4) | low);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    if decoded == bytes {
        value
    } else {
        Cow::Owned(decoded)
    }
}

fn hex_encode(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = Vec::with_capacity(value.len().saturating_mul(2));
    for &byte in value.iter() {
        result.push(HEX[(byte >> 4) as usize]);
        result.push(HEX[(byte & 0x0f) as usize]);
    }
    Cow::Owned(result)
}

fn url_decode_uni<'a>(
    value: Cow<'a, [u8]>,
    unicode_map: Option<(&[u8; 65536], &[bool; 65536])>,
) -> Cow<'a, [u8]> {
    let bytes = value.as_ref();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        if bytes[i] == b'%'
            && i + 5 < bytes.len()
            && bytes[i + 1].eq_ignore_ascii_case(&b'u')
            && let (Some(a), Some(b), Some(c), Some(d)) = (
                hex(bytes[i + 2]),
                hex(bytes[i + 3]),
                hex(bytes[i + 4]),
                hex(bytes[i + 5]),
            )
        {
            let cp = (a as u16) << 12 | (b as u16) << 8 | (c as u16) << 4 | d as u16;
            // A configured entry takes precedence; a missing entry uses the
            // same low-byte/fullwidth fallback as conversion without a map.
            if let Some((map, mapped)) = unicode_map
                && mapped[cp as usize]
            {
                out.push(map[cp as usize]);
            } else {
                let low = cp as u8;
                out.push(if (0xff01..=0xff5e).contains(&cp) {
                    low + 0x20
                } else {
                    low
                });
            }
            i += 6;
            continue;
        }
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push((a << 4) | b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    if out == bytes { value } else { Cow::Owned(out) }
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn compress_whitespace(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let bytes = value.as_ref();
    let mut out = Vec::with_capacity(bytes.len());
    let mut in_whitespace = false;
    for &byte in bytes {
        // Match C `isspace` for byte inputs in the reference's default C locale.
        if matches!(byte, b' ' | b'\t'..=b'\r') {
            if !in_whitespace {
                out.push(b' ');
            }
            in_whitespace = true;
        } else {
            out.push(byte);
            in_whitespace = false;
        }
    }
    if out == bytes { value } else { Cow::Owned(out) }
}

fn cmd_line(value: Cow<'_, [u8]>) -> Cow<'_, [u8]> {
    let bytes = value.as_ref();
    let mut out = Vec::with_capacity(bytes.len());
    let mut separator = false;
    for &byte in bytes {
        match byte {
            b'"' | b'\'' | b'\\' | b'^' => {}
            b' ' | b',' | b';' | b'\t' | b'\r' | b'\n' => {
                if !separator {
                    out.push(b' ');
                }
                separator = true;
            }
            b'/' | b'(' => {
                if separator {
                    out.pop();
                }
                separator = false;
                out.push(byte);
            }
            _ => {
                separator = false;
                out.push(byte.to_ascii_lowercase());
            }
        }
    }
    if out == bytes { value } else { Cow::Owned(out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multimatch_rounds_follow_application_signals_not_distinct_bytes() {
        use Transformation::*;
        type RoundCase<'a> = (&'a [u8], &'a [Transformation], &'a [&'a [u8]]);
        let cases: &[RoundCase<'_>] = &[
            (b"fern", &[Lowercase, Lowercase], &[b"fern"]),
            (
                b"fern",
                &[Uppercase, Lowercase],
                &[b"fern", b"FERN", b"fern"],
            ),
            (b" fern ", &[Trim, Trim], &[b" fern ", b"fern"]),
            (b"fern", &[Uppercase, None, Lowercase], &[b"fern"]),
            (b"1", &[Length], &[b"1", b"1"]),
            (b"fern", &[ParityZero7bit], &[b"fern", b"fern"]),
            (b"FERN", &[CmdLine, Uppercase], &[b"FERN", b"FERN"]),
            (b"fern\tleaf", &[CompressWhitespace], &[b"fern\tleaf"]),
            (b"", &[Lowercase, Trim, ParityZero7bit], &[b""]),
            (b"\xffA", &[Lowercase], &[b"\xffA", b"\xffa"]),
        ];
        for &(input, transforms, expected) in cases {
            let prepared: Vec<_> = transforms
                .iter()
                .copied()
                .map(PreparedTransformation::BuiltIn)
                .collect();
            let actual =
                prepared_multimatch_rounds_with_map(input, &prepared, Option::None).unwrap();
            assert_eq!(
                actual.iter().map(Vec::as_slice).collect::<Vec<_>>(),
                expected,
                "{input:?} {transforms:?}"
            );
        }
    }

    #[test]
    fn multimatch_custom_transformation_failure_is_not_silently_skipped() {
        #[derive(Debug)]
        struct Failure;
        impl crate::extension::Transformation for Failure {
            fn transform(
                &self,
                _: &[u8],
            ) -> Result<Vec<u8>, crate::extension::TransformationError> {
                Err(crate::extension::TransformationError(
                    "round failure".into(),
                ))
            }
        }
        let transforms = [
            PreparedTransformation::BuiltIn(Transformation::Lowercase),
            PreparedTransformation::Custom(Arc::new(Failure)),
        ];
        let error =
            prepared_multimatch_rounds_with_map(b"fern", &transforms, Option::None).unwrap_err();
        assert!(error.to_string().contains("round failure"));
    }

    #[test]
    fn seven_bit_parity_transforms_cover_every_byte_and_borrow_unchanged_inputs() {
        let input: Vec<u8> = (0..=255).collect();
        for (transformation, even) in [
            (Transformation::ParityEven7bit, true),
            (Transformation::ParityOdd7bit, false),
        ] {
            let output = apply_transformations(&input, &[transformation]);
            let expected: Vec<u8> = input
                .iter()
                .map(|byte| {
                    let low = byte & 0x7f;
                    let odd_ones = low.count_ones() % 2 != 0;
                    if odd_ones == even { low | 0x80 } else { low }
                })
                .collect();
            assert_eq!(output.as_ref(), expected);
        }
        assert_eq!(
            apply_transformations(b"label", &[Transformation::ParityZero7bit]).as_ref(),
            b"label"
        );
        assert_eq!(
            apply_transformations(b"", &[Transformation::ParityEven7bit]).as_ref(),
            b""
        );
        assert!(matches!(
            apply_transformations(b"label", &[Transformation::ParityZero7bit]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            apply_transformations(&[0xff, 0x80, 0x41], &[Transformation::ParityZero7bit]).as_ref(),
            &[0x7f, 0, 0x41]
        );
    }

    #[test]
    fn base64_decode_ext_is_forgiving_and_distinct_from_strict_decode() {
        for (input, expected) in [
            (&b""[..], &b""[..]),
            (&b"VGVzdENhc2U="[..], &b"TestCase"[..]),
            (&b"VGVzdENhc2Ux"[..], &b"TestCase1"[..]),
            (&b"V.GVzdENhc2U="[..], &b"TestCase"[..]),
            (&b"VGVz dENh\tc2U="[..], &b"TestCase"[..]),
            (&b"TQ=A"[..], &b"M\0"[..]),
            (&b"TQ==A"[..], &b"M\0"[..]),
            (&b"T=A"[..], &b""[..]),
        ] {
            assert_eq!(
                apply_transformations(input, &[Transformation::Base64DecodeExt]).as_ref(),
                expected
            );
        }
        assert_eq!(
            apply_transformations(b"VGVzdENhc2U=", &[Transformation::Base64Decode]).as_ref(),
            b"TestCase"
        );
        assert_eq!(
            apply_transformations(
                b"VGVzdENhc2U=",
                &[Transformation::Base64DecodeExt, Transformation::Uppercase]
            )
            .as_ref(),
            b"TESTCASE"
        );
        assert_eq!(
            resolve_builtin("base64DecodeExt"),
            Some(Transformation::Base64DecodeExt)
        );
        assert_eq!(
            apply_transformations(b"A", &[Transformation::Base64DecodeExt]).as_ref(),
            b""
        );
    }

    #[test]
    fn base64_decode_accepts_line_folds_and_trailing_spaces_only() {
        for input in [
            b"YXBwbGU=".as_slice(),
            b"YXBw\nbGU=",
            b"YXBw\r\nbGU=",
            b"YXBwbGU=  ",
            b"YXBwbGU= \n",
            b"YXBw  \nbGU=",
            b"YXBw  \r\nbGU=",
        ] {
            assert_eq!(
                apply_transformations(input, &[Transformation::Base64Decode]).as_ref(),
                b"apple"
            );
        }
        for invalid in [
            b" YXBwbGU=".as_slice(),
            b"YXBw bGU=",
            b"YXBw\tbGU=",
            b"YXBwbGU=Z",
            b"YXBwbG!=",
            b"YXBwbGU",
        ] {
            assert_eq!(
                apply_transformations(invalid, &[Transformation::Base64Decode]).as_ref(),
                invalid
            );
        }
        assert_eq!(
            apply_transformations(b"AP8=", &[Transformation::Base64Decode]).as_ref(),
            &[0, 255]
        );
        assert_eq!(
            apply_transformations(b"YXBw\nbGU=", &[Transformation::Base64DecodeExt]).as_ref(),
            b"apple"
        );
    }

    #[test]
    fn base64_decode_nul_prefix_and_full_value_fallback() {
        for (input, expected) in [
            (
                b"VGVzdENhc2U=\0VGVzdENhc2U=".as_slice(),
                b"TestCase".as_slice(),
            ),
            (b"\0YXBwbGU=", b""),
            (b"Zmln\0!", b"fig"),
            (b"YXBwbGU=  \0!", b"apple"),
            (b"YXBwbGU=\0\0", b"apple"),
            (b"YXBwbGU\0=", b"YXBwbGU\0="),
            (b"YXBw!\0YXBwbGU=", b"YXBw!\0YXBwbGU="),
            (b"YXBwbGU=\x01", b"YXBwbGU=\x01"),
            (b"YXBwbGU=\xff", b"YXBwbGU=\xff"),
            (b"AP8=\0ignored", b"\0\xff"),
        ] {
            for value in [Cow::Borrowed(input), Cow::Owned(input.to_vec())] {
                let actual = base64_decode(value);
                assert_eq!(actual.len(), expected.len(), "{input:?}");
                assert_eq!(actual.as_ref(), expected, "{input:?}");
            }
        }
        assert_eq!(
            apply_transformations(
                b"YXBwbGU=\0cGVhcg==",
                &[
                    Transformation::Base64Decode,
                    Transformation::Uppercase,
                    Transformation::HexEncode
                ]
            )
            .as_ref(),
            b"4150504c45"
        );
        // The forgiving decoder remains length-aware and consumes both groups.
        assert_eq!(
            apply_transformations(b"Zmln\0cGVhcg==", &[Transformation::Base64DecodeExt]).as_ref(),
            b"figpear"
        );
    }

    #[test]
    fn base64_decode_nul_at_every_original_offset_and_arbitrary_suffix() {
        let encoded = b"VGVzdENhc2U=";
        for offset in 0..=encoded.len() {
            let mut input = encoded.to_vec();
            input.insert(offset, 0);
            let expected = match offset {
                0 => b"".as_slice(),
                4 => b"Tes",
                8 => b"TestCa",
                12 => b"TestCase",
                _ => input.as_slice(),
            };
            for value in [Cow::Borrowed(input.as_slice()), Cow::Owned(input.clone())] {
                assert_eq!(base64_decode(value).as_ref(), expected, "offset {offset}");
            }
        }
        for suffix in 0..=u8::MAX {
            // Suffix contents never affect a valid prefix, including binary output.
            let valid = [b'A', b'A', b'=', b'=', 0, suffix];
            assert_eq!(base64_decode(Cow::Borrowed(&valid)).as_ref(), &[0]);
            // Rejection must retain *all* bytes, not merely the inspected prefix.
            let invalid = [b'!', 0, suffix];
            assert_eq!(base64_decode(Cow::Borrowed(&invalid)).as_ref(), &invalid);
        }
    }

    #[test]
    fn base64_decode_ordinary_fruit_layout_boundaries() {
        for (encoded, fruit) in [
            ("Zmln", "fig"),
            ("cGVhcg==", "pear"),
            ("YXBwbGU=", "apple"),
            ("YmFuYW5h", "banana"),
            ("YXByaWNvdA==", "apricot"),
            ("bXVsYmVycnk=", "mulberry"),
        ] {
            for separator in ["\n", "\r\n", "  \n", "  \r\n"] {
                let folded = format!("{}{separator}{}", &encoded[..4], &encoded[4..]);
                assert_eq!(
                    apply_transformations(folded.as_bytes(), &[Transformation::Base64Decode])
                        .as_ref(),
                    fruit.as_bytes()
                );
            }
            for suffix in [" \n", "  ", " \r\n"] {
                let input = format!("{encoded}{suffix}");
                assert_eq!(
                    apply_transformations(input.as_bytes(), &[Transformation::Base64Decode])
                        .as_ref(),
                    fruit.as_bytes()
                );
            }
            for input in [
                format!(" {encoded}"),
                format!("{} {}", &encoded[..2], &encoded[2..]),
                format!("{encoded}\t"),
                format!("{encoded}\r"),
            ] {
                assert_eq!(
                    apply_transformations(input.as_bytes(), &[Transformation::Base64Decode])
                        .as_ref(),
                    input.as_bytes()
                );
            }
            let unpadded = encoded.trim_end_matches('=');
            let expected = if unpadded.len() == encoded.len() {
                fruit
            } else {
                unpadded
            };
            assert_eq!(
                apply_transformations(unpadded.as_bytes(), &[Transformation::Base64Decode])
                    .as_ref(),
                expected.as_bytes()
            );
        }
        for input in [b"".as_slice(), b"   ", b" \n", b"  \r\n "] {
            assert_eq!(
                apply_transformations(input, &[Transformation::Base64Decode]).as_ref(),
                b""
            );
        }
    }

    #[test]
    fn byte_conversion_transformations_cover_known_answers_and_invalid_hex() {
        assert_eq!(
            apply_transformations(b"", &[Transformation::Base64Encode]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(&[0, 255], &[Transformation::Base64Encode]).as_ref(),
            b"AP8="
        );
        assert_eq!(
            apply_transformations(b"4869", &[Transformation::HexDecode]).as_ref(),
            b"Hi"
        );
        assert_eq!(
            resolve_builtin("sqlHexDecode"),
            Some(Transformation::SqlHexDecode)
        );
        assert_eq!(
            resolve_builtin("SQLHEXDECODE"),
            Some(Transformation::SqlHexDecode)
        );
        assert_eq!(resolve_builtin("notSqlHexDecode"), None);
        assert_eq!(
            apply_transformations(b"Fruit: 0x6170706c65", &[Transformation::SqlHexDecode]).as_ref(),
            b"Fruit: apple"
        );
        assert_eq!(
            apply_transformations(b"Fruit: apple", &[Transformation::SqlHexDecode]).as_ref(),
            b"Fruit: apple"
        );
        assert_eq!(
            apply_transformations(b"", &[Transformation::SqlHexDecode]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"4", &[Transformation::HexDecode]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"4x", &[Transformation::HexDecode]).as_ref(),
            &[0x61]
        );
        assert_eq!(
            apply_transformations(b"01234567890a0z01234567890a", &[Transformation::HexDecode])
                .as_ref(),
            &[
                0x01, 0x23, 0x45, 0x67, 0x89, 0x0a, b'#', 0x01, 0x23, 0x45, 0x67, 0x89, 0x0a
            ]
        );
        assert_eq!(
            apply_transformations(&[b'a', b' ', 0xff], &[Transformation::UrlEncode]).as_ref(),
            b"a+%ff"
        );
        assert_eq!(
            apply_transformations(b"*~", &[Transformation::UrlEncode]).as_ref(),
            b"*%7e"
        );
        assert_eq!(
            apply_transformations(b"-._", &[Transformation::UrlEncode]).as_ref(),
            b"%2d%2e%5f"
        );
        assert_eq!(
            apply_transformations(b"fruit", &[Transformation::UrlEncode]).as_ref(),
            b"fruit"
        );
        assert_eq!(
            apply_transformations(b"fruit", &[Transformation::UrlEncode, Transformation::None])
                .as_ref(),
            b"fruit"
        );
    }

    #[test]
    fn uppercase_directional_trim_and_replace_nulls_are_byte_oriented() {
        assert_eq!(
            apply_transformations(b"Fuji APPLE", &[Transformation::Uppercase]).as_ref(),
            b"FUJI APPLE"
        );
        assert_eq!(
            apply_transformations(b" \tpear\t ", &[Transformation::TrimLeft]).as_ref(),
            b"pear\t "
        );
        assert_eq!(
            apply_transformations(b" \tpear\t ", &[Transformation::TrimRight]).as_ref(),
            b" \tpear"
        );
        assert_eq!(
            apply_transformations(b" \t", &[Transformation::TrimLeft]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b" \t", &[Transformation::TrimRight]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"a\0\0b", &[Transformation::ReplaceNulls]).as_ref(),
            b"a  b"
        );
        assert_eq!(
            apply_transformations(
                b"\0",
                &[Transformation::RemoveNulls, Transformation::ReplaceNulls]
            )
            .as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(
                b"\0",
                &[Transformation::ReplaceNulls, Transformation::RemoveNulls]
            )
            .as_ref(),
            b" "
        );
    }

    #[test]
    fn cmd_line_matches_label_byte_normalization() {
        assert_eq!(
            apply_transformations(b"Green-apple!  Red", &[Transformation::CmdLine]).as_ref(),
            b"green-apple! red"
        );
        assert!(matches!(
            apply_transformations(b"green-apple!", &[Transformation::CmdLine]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            apply_transformations(b"", &[Transformation::CmdLine]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(&[b'a', b'-', 0xff], &[Transformation::CmdLine]).as_ref(),
            &[b'a', b'-', 0xff]
        );
        assert_eq!(
            apply_transformations(b"Green,;\t apple /(Red", &[Transformation::CmdLine]).as_ref(),
            b"green apple/(red"
        );
    }

    #[test]
    fn cmd_line_composes_in_transformation_order() {
        let forward = apply_transformations(
            b"%41pple",
            &[Transformation::UrlDecode, Transformation::CmdLine],
        );
        let reversed = apply_transformations(
            b"%41pple",
            &[Transformation::CmdLine, Transformation::UrlDecode],
        );
        assert_eq!(forward.as_ref(), b"apple");
        assert_eq!(reversed.as_ref(), b"Apple");
    }

    #[test]
    fn compress_whitespace_collapses_ascii_runs_and_preserves_bytes() {
        assert_eq!(
            apply_transformations(
                b" \tA\r\n\0\xff  B\n",
                &[Transformation::CompressWhitespace]
            )
            .as_ref(),
            b" A \0\xff B "
        );
        assert_eq!(
            apply_transformations(b"plain", &[Transformation::CompressWhitespace]).as_ref(),
            b"plain"
        );
        assert!(matches!(
            apply_transformations(b"plain", &[Transformation::CompressWhitespace]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            apply_transformations(
                b"a  b",
                &[
                    Transformation::CompressWhitespace,
                    Transformation::CompressWhitespace
                ]
            )
            .as_ref(),
            b"a b"
        );
        assert_eq!(
            apply_transformations(
                b"a  b",
                &[Transformation::CompressWhitespace, Transformation::None]
            )
            .as_ref(),
            b"a  b"
        );
    }

    #[test]
    fn compress_whitespace_replays_official_v3017_language_fixture() {
        // Cases from test/test-cases/secrules-language-tests/transformations/
        // compressWhitespace.json in the supplied, unmodified v3.0.17 source.
        let cases: &[(&[u8], &[u8])] = &[
            (b"", b""),
            (b"TestCase", b"TestCase"),
            (b"Test\0Case", b"Test\0Case"),
            (b"Test Case", b"Test Case"),
            (b"  Test  \t   Case  ", b" Test Case "),
            (
                b"This is a   test case with a tab \t, vtab \x0b, newline \n, return \r, formfeed \x0c, and a NUL\0 in it with a CRLF at the end.\r\n",
                b"This is a test case with a tab , vtab , newline , return , formfeed , and a NUL\0 in it with a CRLF at the end. ",
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(
                apply_transformations(input, &[Transformation::CompressWhitespace]).as_ref(),
                *expected
            );
        }
    }

    #[test]
    fn length_counts_bytes_and_observes_pipeline_order_and_reset() {
        assert_eq!(
            apply_transformations(b"", &[Transformation::Length]).as_ref(),
            b"0"
        );
        assert_eq!(
            apply_transformations("é".as_bytes(), &[Transformation::Length]).as_ref(),
            b"2"
        );
        assert_eq!(
            apply_transformations(b"Test\0Case", &[Transformation::Length]).as_ref(),
            b"9"
        );
        assert_eq!(
            apply_transformations(&[b'a'; 17], &[Transformation::Length]).as_ref(),
            b"17"
        );
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::Length, Transformation::Lowercase])
                .as_ref(),
            b"3"
        );
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::Length, Transformation::None]).as_ref(),
            b"abc"
        );
        assert!(matches!(
            apply_transformations(b"abc", &[]),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn utf8_to_unicode_converts_codepoints_and_preserves_invalid_bytes() {
        assert_eq!(
            apply_transformations("pear café 🍐".as_bytes(), &[Transformation::Utf8ToUnicode])
                .as_ref(),
            b"pear caf%u00e9 %u1f350"
        );
        assert_eq!(
            apply_transformations(b"plain ASCII", &[Transformation::Utf8ToUnicode]).as_ref(),
            b"plain ASCII"
        );
        assert_eq!(
            apply_transformations(&[0xff, 0xc3, b'(', 0xc3], &[Transformation::Utf8ToUnicode])
                .as_ref(),
            &[0xff, 0xc3, b'(', 0xc3]
        );
        assert_eq!(
            apply_transformations(
                "é".as_bytes(),
                &[Transformation::Utf8ToUnicode, Transformation::None]
            )
            .as_ref(),
            "é".as_bytes()
        );
        assert_eq!(
            apply_transformations(
                "É".as_bytes(),
                &[Transformation::Lowercase, Transformation::Utf8ToUnicode]
            )
            .as_ref(),
            b"%u00c9"
        );
    }

    #[test]
    fn path_normalization_edge_and_platform_cases() {
        assert_eq!(
            apply_transformations(b"", &[Transformation::NormalizePath]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"/fruit/pear/", &[Transformation::NormalizePath]).as_ref(),
            b"/fruit/pear/"
        );
        assert_eq!(
            apply_transformations(b"fruit//apple/../pear/.", &[Transformation::NormalizePath])
                .as_ref(),
            b"fruit/pear"
        );
        assert_eq!(
            apply_transformations(
                b"C:\\fruit\\apple\\..\\pear\\",
                &[Transformation::NormalizePath]
            )
            .as_ref(),
            b"C:\\fruit\\apple\\..\\pear\\"
        );
        assert_eq!(
            apply_transformations(
                b"C:\\fruit\\apple\\..\\pear\\",
                &[Transformation::NormalizePathWin]
            )
            .as_ref(),
            b"C:/fruit/pear/"
        );
        assert_eq!(
            apply_transformations(
                b"/fruit/./pear/",
                &[Transformation::NormalizePath, Transformation::None]
            )
            .as_ref(),
            b"/fruit/./pear/"
        );
    }

    #[test]
    fn compose_transforms_in_order_and_process_arbitrary_bytes() {
        let result = apply_transformations(
            b" %41\0BC ",
            &[
                Transformation::UrlDecode,
                Transformation::RemoveNulls,
                Transformation::Trim,
                Transformation::Lowercase,
            ],
        );
        assert_eq!(result.as_ref(), b"abc");
    }

    #[test]
    fn composes_common_crs_url_decode_null_removal_and_case_normalization() {
        // CRS rules commonly normalize request data with this transform chain.
        assert_eq!(
            apply_transformations(
                b"%41%00BC",
                &[
                    Transformation::UrlDecodeUni,
                    Transformation::RemoveNulls,
                    Transformation::Lowercase,
                ],
            )
            .as_ref(),
            b"abc"
        );
    }

    #[test]
    fn unchanged_and_empty_inputs_remain_borrowed() {
        let input = b"already lowercase";
        let result = apply_transformations(input, &[Transformation::Lowercase]);
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(
            apply_transformations(b"", &[Transformation::Trim]).as_ref(),
            b""
        );
    }

    #[test]
    fn reset_discards_prior_actions_and_malformed_escapes_survive() {
        assert_eq!(
            apply_transformations(
                b"MiXeD",
                &[Transformation::Lowercase, Transformation::None,]
            )
            .as_ref(),
            b"MiXeD"
        );
        assert_eq!(
            apply_transformations(b"x%Q1%2", &[Transformation::UrlDecode]).as_ref(),
            b"x%Q1%2"
        );
    }

    #[test]
    fn url_decode_maps_plus_to_space_and_preserves_percent_decoding_semantics() {
        assert_eq!(
            apply_transformations(b"peach+apple", &[Transformation::UrlDecode]).as_ref(),
            b"peach apple"
        );
        assert_eq!(
            apply_transformations(b"peach%20apple", &[Transformation::UrlDecode]).as_ref(),
            b"peach apple"
        );
        assert_eq!(
            apply_transformations(b"peach apple", &[Transformation::UrlDecode]).as_ref(),
            b"peach apple"
        );
    }

    #[test]
    fn trim_handles_all_whitespace_and_url_decode_is_single_pass() {
        assert_eq!(
            apply_transformations(b" \t\n", &[Transformation::Trim]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"%2520", &[Transformation::UrlDecode]).as_ref(),
            b"%20"
        );
    }

    #[test]
    fn trim_family_is_byte_oriented_and_preserves_interior_and_unchanged_values() {
        for transformation in [
            Transformation::Trim,
            Transformation::TrimLeft,
            Transformation::TrimRight,
        ] {
            assert_eq!(apply_transformations(b"", &[transformation]).as_ref(), b"");
            assert_eq!(
                apply_transformations(b"pear", &[transformation]).as_ref(),
                b"pear"
            );
            assert_eq!(
                apply_transformations(b"pe ar", &[transformation]).as_ref(),
                b"pe ar"
            );
        }
        assert_eq!(
            apply_transformations(b" \t\x0bpear \t\x0b", &[Transformation::Trim]).as_ref(),
            b"pear"
        );
        assert_eq!(
            apply_transformations(b" \t\x0bpear \t\x0b", &[Transformation::TrimLeft]).as_ref(),
            b"pear \t\x0b"
        );
        assert_eq!(
            apply_transformations(b" \t\x0bpear \t\x0b", &[Transformation::TrimRight]).as_ref(),
            b" \t\x0bpear"
        );
        assert_eq!(
            apply_transformations(b"pe\x0bar", &[Transformation::Trim]).as_ref(),
            b"pe\x0bar"
        );
        assert_eq!(
            apply_transformations(b" \t\x0b", &[Transformation::Trim]).as_ref(),
            b""
        );
    }

    #[test]
    fn remove_whitespace_matches_reference_vectors_and_composes_in_order() {
        assert_eq!(
            apply_transformations(b"", &[Transformation::RemoveWhitespace]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(b"TestCase", &[Transformation::RemoveWhitespace]).as_ref(),
            b"TestCase"
        );
        assert_eq!(
            apply_transformations(b"Test\0Case", &[Transformation::RemoveWhitespace]).as_ref(),
            b"Test\0Case"
        );
        assert_eq!(
            apply_transformations(b"  Test  \t   Case  ", &[Transformation::RemoveWhitespace])
                .as_ref(),
            b"TestCase"
        );
        assert_eq!(
            apply_transformations(
                b"a\x0b\n\r\x0cb\xc2\xa0c",
                &[Transformation::RemoveWhitespace]
            )
            .as_ref(),
            b"abc"
        );
        assert_eq!(
            apply_transformations(
                b"%20A",
                &[Transformation::UrlDecode, Transformation::RemoveWhitespace]
            )
            .as_ref(),
            b"A"
        );
        assert_eq!(
            apply_transformations(
                b"%20A",
                &[Transformation::RemoveWhitespace, Transformation::UrlDecode]
            )
            .as_ref(),
            b" A"
        );
    }

    #[test]
    fn sha1_matches_standard_vectors_and_returns_raw_bytes() {
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::Sha1]).as_ref(),
            &[
                0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50,
                0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d
            ]
        );
        assert_eq!(
            apply_transformations(b"", &[Transformation::Sha1]).as_ref(),
            &[
                0xda, 0x39, 0xa3, 0xee, 0x5e, 0x6b, 0x4b, 0x0d, 0x32, 0x55, 0xbf, 0xef, 0x95, 0x60,
                0x18, 0x90, 0xaf, 0xd8, 0x07, 0x09
            ]
        );
        assert_eq!(
            apply_transformations(&[0, 0xff], &[Transformation::Sha1]).len(),
            20
        );
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::Sha1, Transformation::HexEncode])
                .as_ref(),
            b"a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::HexEncode, Transformation::Sha1]).len(),
            20
        );
    }

    #[test]
    fn md5_matches_standard_vectors_as_raw_bytes() {
        assert_eq!(
            apply_transformations(b"abc", &[Transformation::Md5]).as_ref(),
            &[
                0x90, 0x01, 0x50, 0x98, 0x3c, 0xd2, 0x4f, 0xb0, 0xd6, 0x96, 0x3f, 0x7d, 0x28, 0xe1,
                0x7f, 0x72
            ]
        );
        assert_eq!(
            apply_transformations(b"", &[Transformation::Md5]).as_ref(),
            &[
                0xd4, 0x1d, 0x8c, 0xd9, 0x8f, 0x00, 0xb2, 0x04, 0xe9, 0x80, 0x09, 0x98, 0xec, 0xf8,
                0x42, 0x7e
            ]
        );
        assert_eq!(
            apply_transformations(&[0, 0xff], &[Transformation::Md5]).len(),
            16
        );
    }

    #[test]
    fn hex_encode_and_unicode_decode_match_reference_vectors_and_compose_in_order() {
        assert_eq!(
            apply_transformations(b"Test\0Case", &[Transformation::HexEncode]).as_ref(),
            b"546573740043617365"
        );
        assert_eq!(
            apply_transformations(&[0, 0x80, 0xff], &[Transformation::HexEncode]).as_ref(),
            b"0080ff"
        );
        assert_eq!(
            apply_transformations(
                b"+%u0000%u00ff%uff21%uff5e%uff00%u1100%Q1%",
                &[Transformation::UrlDecodeUni]
            )
            .as_ref(),
            b" \0\xffA~\0\0%Q1%"
        );
        assert_eq!(
            apply_transformations(
                b"%uff21",
                &[Transformation::UrlDecodeUni, Transformation::Lowercase]
            )
            .as_ref(),
            b"a"
        );
        assert_eq!(
            apply_transformations(
                b"%uff21",
                &[Transformation::Lowercase, Transformation::UrlDecodeUni]
            )
            .as_ref(),
            b"A"
        );
        assert_eq!(
            apply_transformations(b"%2521", &[Transformation::UrlDecodeUni]).as_ref(),
            b"%21"
        );
    }

    #[test]
    fn url_decode_uni_narrows_unicode_scalars_to_the_low_byte() {
        assert_eq!(
            apply_transformations(
                b"+%u1100%u11ff%uff00%uff7f%uff80%uffff%uff01%uff5e%u2021%u00e9",
                &[Transformation::UrlDecodeUni]
            )
            .as_ref(),
            b" \0\xff\0\x7f\x80\xff!~!\xe9"
        );
        assert_eq!(
            apply_transformations(b"%u", &[Transformation::UrlDecodeUni]).as_ref(),
            b"%u"
        );
        assert_eq!(
            apply_transformations(b"%u12xz", &[Transformation::UrlDecodeUni]).as_ref(),
            b"%u12xz"
        );
    }

    #[test]
    fn css_decode_handles_escapes_bytes_and_borrowing() {
        assert_eq!(
            apply_transformations(b"pear", &[Transformation::CssDecode]).as_ref(),
            b"pear"
        );
        assert!(matches!(
            apply_transformations(b"pear", &[Transformation::CssDecode]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            apply_transformations(br#"\a\b\f\n\r\t\v\?\'\""#, &[Transformation::CssDecode])
                .as_ref(),
            &[b'\n', 0x0b, 0x0f, b'n', b'r', b't', b'v', b'?', b'\'', b'"']
        );
        assert_eq!(
            apply_transformations(
                br"\1A\1 A\1234567\123456 7\1x\1 x",
                &[Transformation::CssDecode]
            )
            .as_ref(),
            b"\x1a\x01AV7V7\x01x\x01x"
        );
        assert_eq!(
            apply_transformations(b"\\", &[Transformation::CssDecode]).as_ref(),
            b""
        );
        assert_eq!(
            apply_transformations(
                &[b'\\', b'0', b'0', b'f', b'f', b'2', b'1', 0xff],
                &[Transformation::CssDecode]
            )
            .as_ref(),
            &[b'A', 0xff]
        );
        assert_eq!(
            apply_transformations(
                br"\41 Pear",
                &[Transformation::CssDecode, Transformation::Lowercase]
            )
            .as_ref(),
            b"apear"
        );
        assert_eq!(
            apply_transformations(
                br"\41 Pear",
                &[Transformation::CssDecode, Transformation::None]
            )
            .as_ref(),
            br"\41 Pear"
        );
    }

    #[test]
    fn html_entity_and_js_decode_support_common_vectors_and_preserve_invalid_input() {
        assert_eq!(
            apply_transformations(
                b"&amp;&#65;&#x42;&lt;&quot;",
                &[Transformation::HtmlEntityDecode]
            )
            .as_ref(),
            b"&AB<\""
        );
        assert_eq!(
            apply_transformations(b"&unknown;&#xZZ;", &[Transformation::HtmlEntityDecode]).as_ref(),
            b"&unknown;&#xZZ;"
        );
        assert_eq!(
            apply_transformations(br"a\\n\x41\q", &[Transformation::JsDecode]).as_ref(),
            b"a\\nAq"
        );
        assert_eq!(
            apply_transformations(
                br"\u0061\u0070\u0070\u006c\u0065",
                &[Transformation::JsDecode]
            )
            .as_ref(),
            b"apple"
        );
        assert_eq!(
            apply_transformations(br"\141\160\160\154\145", &[Transformation::JsDecode]).as_ref(),
            b"apple"
        );
        assert_eq!(
            apply_transformations(br"\p\p\l\e", &[Transformation::JsDecode]).as_ref(),
            b"pple"
        );
        assert_eq!(
            apply_transformations(br"\x61\x70\x70\x6c\x65", &[Transformation::JsDecode]).as_ref(),
            b"apple"
        );
        assert_eq!(
            apply_transformations(br"\400\777\08", &[Transformation::JsDecode]).as_ref(),
            &[32, b'0', 63, 55, 0, b'8']
        );
        assert_eq!(
            apply_transformations(br"\uZZZZ\xZZ\u", &[Transformation::JsDecode]).as_ref(),
            b"uZZZZxZZu"
        );
        assert_eq!(
            apply_transformations(b"plain", &[Transformation::JsDecode]),
            Cow::Borrowed(&b"plain"[..])
        );
        assert_eq!(
            apply_transformations(
                br"\x26amp;",
                &[Transformation::JsDecode, Transformation::HtmlEntityDecode]
            )
            .as_ref(),
            b"&"
        );
        assert_eq!(
            apply_transformations(
                br"\x26amp;",
                &[Transformation::HtmlEntityDecode, Transformation::JsDecode]
            )
            .as_ref(),
            b"&amp;"
        );
    }

    #[test]
    fn escape_seq_decode_covers_escapes_malformed_bytes_and_borrowing() {
        assert_eq!(
            apply_transformations(
                br##"\a\b\f\n\r\t\v\?\'\"\\\x41\101"##,
                &[Transformation::EscapeSeqDecode]
            )
            .as_ref(),
            &[
                7, 8, 12, 10, 13, 9, 11, b'?', b'\'', b'"', b'\\', b'A', b'A'
            ]
        );
        assert_eq!(
            apply_transformations(
                br##"label-\8-\x-\xg-\q\"##,
                &[Transformation::EscapeSeqDecode]
            )
            .as_ref(),
            br##"label-8-x-xg-q\"##
        );
        assert_eq!(
            apply_transformations(
                &[b'\\', b'x', b'F', b'F', 0xff],
                &[Transformation::EscapeSeqDecode]
            )
            .as_ref(),
            &[0xff, 0xff]
        );
        assert!(matches!(
            apply_transformations(b"ordinary label text", &[Transformation::EscapeSeqDecode]),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            apply_transformations(
                br"\x41",
                &[
                    Transformation::EscapeSeqDecode,
                    Transformation::HexEncode,
                    Transformation::None
                ]
            )
            .as_ref(),
            br"\x41"
        );
        assert_eq!(
            apply_transformations(
                br"\x41",
                &[Transformation::EscapeSeqDecode, Transformation::HexEncode]
            )
            .as_ref(),
            b"41"
        );
        assert_eq!(
            apply_transformations(
                br"\x41",
                &[Transformation::HexEncode, Transformation::EscapeSeqDecode]
            )
            .as_ref(),
            b"5c783431"
        );
    }
}

#[cfg(test)]
mod unicode_map_loader_tests {
    use super::*;

    #[test]
    fn parses_selected_code_page_and_rejects_bad_inputs() {
        let map = UnicodeMap::parse("1252\n00e9:65\n20127\n00e9:3f\n", 1252).unwrap();
        assert_eq!(map.code_page(), 1252);
        assert_eq!(map.table().0[0x00e9], b'e');
        assert!(matches!(
            UnicodeMap::parse("1252\n00e9:xyz", 1252),
            Err(UnicodeMapError::Malformed(_))
        ));
        assert!(matches!(
            UnicodeMap::parse("1252\n00e9:65", 65001),
            Err(UnicodeMapError::CodePageNotFound(65001))
        ));
    }

    #[test]
    fn loads_supplied_reference_map() {
        let map = UnicodeMap::load("/opt/modsecurity-3.0.17/unicode.mapping", 20127).unwrap();
        assert_eq!(map.table().0[0xff45], b'e');
    }

    #[test]
    fn configured_decode_ordinary_unmapped_scalars_use_default_fallback() {
        let map = UnicodeMap::parse("1252\n1242:51 ff34:5a\n", 1252).unwrap();
        let cases: &[(&[u8], &[u8], &[u8])] = &[
            (b"%u2363", b"c", b"c"),
            (b"%u1242+%uFF34+%u2363", b"Q Z c", b"B T c"),
            (b"%uFF41%uFF5A%uFF42%uFF59", b"azby", b"azby"),
            (b"%u2363%u1242%u2363", b"cQc", b"cBc"),
            (b"%u0041%U0062", b"Ab", b"Ab"),
            (b"Letters", b"Letters", b"Letters"),
            (b"", b"", b""),
            (b"%u006", b"%u006", b"%u006"),
            (b"%u00G1", b"%u00G1", b"%u00G1"),
        ];
        for &(input, mapped, default) in cases {
            assert_eq!(
                apply_transformations_with_map(input, &[Transformation::UrlDecodeUni], &map)
                    .as_ref(),
                mapped,
                "configured input {input:?}"
            );
            assert_eq!(
                apply_transformations(input, &[Transformation::UrlDecodeUni]).as_ref(),
                default,
                "default input {input:?}"
            );
        }
    }

    #[test]
    fn configured_decode_distinguishes_unmapped_nul_and_punctuation() {
        let map = UnicodeMap::parse("1252\n0000:00\n00e9:2e\n", 1252).unwrap();
        let decoded = apply_transformations_with_map(
            b"%u0000%u00e9%u1234",
            &[Transformation::UrlDecodeUni],
            &map,
        );
        // The old literal-retention expectation conflicted with v3.0.17:
        // missing map entries use the low byte, while mapped NUL is retained.
        assert_eq!(decoded.as_ref(), b"\0.4");
    }

    #[test]
    fn loads_mapping_relative_to_source_directory() {
        let root = std::env::temp_dir().join(format!("modsec-unicode-map-{}", std::process::id()));
        let nested = root.join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(root.join("map.txt"), "1252\n00e9:65\n").unwrap();
        let map =
            UnicodeMap::load_relative_to("../map.txt", nested.join("rules.conf"), 1252).unwrap();
        assert_eq!(map.table().0[0x00e9], b'e');
        assert!(matches!(
            UnicodeMap::load_relative_to("absent.txt", nested.join("rules.conf"), 1252),
            Err(UnicodeMapError::Io(_))
        ));
        std::fs::remove_dir_all(root).unwrap();
    }
}
