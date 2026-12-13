#![forbid(unsafe_code)]

//! Lossless primitives for adapting official ModSecurity fixtures.

/// A byte-preserving HTTP transaction suitable for the case-v1 interchange format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transaction {
    /// Client address bytes.
    pub client_ip: Vec<u8>,
    /// Client port.
    pub client_port: u16,
    /// Server address bytes.
    pub server_ip: Vec<u8>,
    /// Server port.
    pub server_port: u16,
    /// HTTP method bytes.
    pub method: Vec<u8>,
    /// Request URI bytes.
    pub uri: Vec<u8>,
    /// Request HTTP version bytes, without the `HTTP/` prefix.
    pub http_version: Vec<u8>,
    /// Request headers in original order; duplicate names are retained.
    pub request_headers: Vec<(Vec<u8>, Vec<u8>)>,
    /// Request body bytes.
    pub request_body: Vec<u8>,
    /// Expected/actual status code.
    pub status: u16,
    /// Response protocol bytes.
    pub response_protocol: Vec<u8>,
    /// Response headers in original order; duplicate names are retained.
    pub response_headers: Vec<(Vec<u8>, Vec<u8>)>,
    /// Response body bytes.
    pub response_body: Vec<u8>,
}

/// Encode bytes as lowercase hexadecimal, using `-` for empty values.
pub fn hex_field(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_owned();
    }
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}

/// Serialize one complete case-v1 line. Rule bytes are preserved exactly.
pub fn case_v1(rules: &[u8], transactions: &[Transaction]) -> Result<String, &'static str> {
    if transactions.is_empty() {
        return Err("accepted cases require at least one transaction");
    }
    let mut fields = vec![
        "v1".to_owned(),
        hex_field(rules),
        transactions.len().to_string(),
    ];
    for t in transactions {
        fields.extend([
            hex_field(&t.client_ip),
            t.client_port.to_string(),
            hex_field(&t.server_ip),
            t.server_port.to_string(),
            hex_field(&t.method),
            hex_field(&t.uri),
            hex_field(&t.http_version),
            t.request_headers.len().to_string(),
        ]);
        for (name, value) in &t.request_headers {
            fields.push(hex_field(name));
            fields.push(hex_field(value));
        }
        fields.push(hex_field(&t.request_body));
        fields.extend([
            t.status.to_string(),
            hex_field(&t.response_protocol),
            t.response_headers.len().to_string(),
        ]);
        for (name, value) in &t.response_headers {
            fields.push(hex_field(name));
            fields.push(hex_field(value));
        }
        fields.push(hex_field(&t.response_body));
    }
    Ok(fields.join("\t"))
}

/// Result of evaluating an original assertion; unassessable is not a pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssertionResult {
    /// Assertion evaluated and passed.
    Passed,
    /// Assertion evaluated and failed.
    Failed { detail: String },
    /// Assertion cannot be assessed by an external observable adapter.
    Unassessable { reason: String },
}

/// Paired reference and candidate observations, with explicit assertion outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PairedResult<T> {
    /// Observation from the unmodified reference implementation.
    pub reference: Option<T>,
    /// Observation from the implementation under test.
    pub candidate: Option<T>,
    /// Original test assertion outcome, independent of cross-engine comparison.
    pub assertion: AssertionResult,
}

/// Join reference and candidate observations to the same stable source key.
/// Missing sides remain absent and can never be mistaken for a successful assertion.
pub fn join_observations<K: Ord + Clone, V>(
    reference: impl IntoIterator<Item = (K, V)>,
    candidate: impl IntoIterator<Item = (K, V)>,
) -> std::collections::BTreeMap<K, (Option<V>, Option<V>)> {
    let mut joined = std::collections::BTreeMap::new();
    for (key, value) in reference {
        joined.entry(key).or_insert((None, None)).0 = Some(value);
    }
    for (key, value) in candidate {
        joined.entry(key).or_insert((None, None)).1 = Some(value);
    }
    joined
}

/// Identity and verbatim source material kept outside case-v1 input records.
///
/// The official harness parses JSON before constructing tests. Store the source
/// bytes here so a report can retain the exact fixture and its unmodified
/// expectation even when a field cannot be represented by case-v1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceCase {
    /// Stable suite-relative fixture path.
    pub fixture: String,
    /// Original test identifier/name as supplied by the suite.
    pub id: String,
    /// Original JSON object bytes, without normalization.
    pub raw_input: Vec<u8>,
    /// Original expected/assertion object bytes, without normalization.
    pub raw_expectation: Vec<u8>,
}

/// Compare an available observation with an original expected value.
///
/// This only evaluates the stated assertion; it does not compare engines.
pub fn check_assertion<T: Eq + std::fmt::Debug>(
    expected: Option<&T>,
    actual: Option<&T>,
    unavailable_reason: &str,
) -> AssertionResult {
    match (expected, actual) {
        (Some(expected), Some(actual)) if expected == actual => AssertionResult::Passed,
        (Some(expected), Some(actual)) => AssertionResult::Failed {
            detail: format!("expected {expected:?}, got {actual:?}"),
        },
        _ => AssertionResult::Unassessable {
            reason: unavailable_reason.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx() -> Transaction {
        Transaction {
            client_ip: b"127.0.0.1".to_vec(),
            client_port: 1,
            server_ip: b"127.0.0.1".to_vec(),
            server_port: 80,
            method: b"GET".to_vec(),
            uri: b"/".to_vec(),
            http_version: b"1.1".to_vec(),
            request_headers: vec![
                (b"X".to_vec(), b"a".to_vec()),
                (b"X".to_vec(), b"b".to_vec()),
            ],
            request_body: vec![],
            status: 200,
            response_protocol: b"HTTP/1.1".to_vec(),
            response_headers: vec![],
            response_body: vec![],
        }
    }
    #[test]
    fn hexadecimal_is_byte_exact_and_canonical() {
        assert_eq!(hex_field(&[0, 10, 255]), "000aff");
        assert_eq!(hex_field(&[]), "-");
    }
    #[test]
    fn serializes_duplicate_headers_in_input_order() {
        let line = case_v1(b"SecRule x", &[tx()]).expect("transaction present");
        assert!(line.ends_with("\t2\t58\t61\t58\t62\t-\t200\t485454502f312e31\t0\t-"));
        assert!(!line.contains('\n'));
    }
    #[test]
    fn empty_accepted_batch_is_rejected() {
        assert_eq!(
            case_v1(b"", &[]),
            Err("accepted cases require at least one transaction")
        );
    }
    #[test]
    fn unassessable_is_not_success() {
        let result: PairedResult<()> = PairedResult {
            reference: None,
            candidate: None,
            assertion: AssertionResult::Unassessable {
                reason: "internal state".into(),
            },
        };
        assert!(matches!(
            result.assertion,
            AssertionResult::Unassessable { .. }
        ));
    }

    #[test]
    fn assertion_checker_preserves_pass_failure_and_unavailable() {
        assert_eq!(
            check_assertion(Some(&7), Some(&7), "missing"),
            AssertionResult::Passed
        );
        assert!(matches!(
            check_assertion(Some(&7), Some(&8), "missing"),
            AssertionResult::Failed { .. }
        ));
        assert_eq!(
            check_assertion::<u8>(Some(&7), None, "internal assertion"),
            AssertionResult::Unassessable {
                reason: "internal assertion".into()
            }
        );
        assert!(matches!(
            check_assertion::<u8>(None, Some(&7), "expectation absent"),
            AssertionResult::Unassessable { .. }
        ));
    }

    #[test]
    fn source_case_keeps_raw_fixture_and_expectation() {
        let source = SourceCase {
            fixture: "unit/x.json".into(),
            id: "case-1".into(),
            raw_input: br#"{"input":"x"}"#.to_vec(),
            raw_expectation: br#"{"ret":1}"#.to_vec(),
        };
        assert_eq!(source.raw_input, br#"{"input":"x"}"#);
        assert_eq!(source.raw_expectation, br#"{"ret":1}"#);
        assert_eq!(source.id, "case-1");
    }

    #[test]
    fn joins_both_sides_by_source_key_without_losing_missing_rows() {
        let joined = join_observations([("a", 1), ("b", 2)], [("a", 3), ("c", 4)]);
        assert_eq!(joined.get("a"), Some(&(Some(1), Some(3))));
        assert_eq!(joined.get("b"), Some(&(Some(2), None)));
        assert_eq!(joined.get("c"), Some(&(None, Some(4))));
    }
}
