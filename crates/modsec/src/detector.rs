//! Small byte-oriented FFI boundary for the independently vendored upstream backend.

use std::ffi::{c_char, c_int};

// The pinned state stores fingerprints in char[8]; the token vector is bounded
// to five entries, so this includes room for the terminator.
const SQLI_FINGERPRINT_CAPACITY: usize = 8;

const RESULT_FALSE: c_int = 0;
const RESULT_TRUE: c_int = 1;
// The ABI bridge maps native ERROR (-1) and any other unexpected value here.
#[cfg(test)]
const RESULT_ERROR: c_int = 2;

unsafe extern "C" {
    /// Calls libinjection's length-delimited SQLi detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes and `fingerprint`
    /// must point to `fingerprint_capacity` writable bytes, and the capacity
    /// must be at least 8. The project bridge uses an eight-byte local buffer
    /// when calling upstream and copies to the caller only after checking the
    /// explicit capacity. The pinned state declares `fingerprint[8]`; its
    /// folding path is bounded by `LIBINJECTION_SQLI_MAX_TOKENS` (5), plus NUL.
    ///
    /// The pinned simple entry point uses local SQLi state and returns no
    /// handle. This supports call-duration borrowing, but the public header
    /// does not explicitly promise pointer non-retention on every path.
    ///
    /// Project-owned caller obligations: provide a non-null readable region
    /// of `input_len` bytes and a non-null writable output region of at least
    /// eight bytes;
    /// keep both alive through this call. The wrapper substitutes a live
    /// one-byte input region when logical length is zero. The project C bridge invokes synchronously,
    /// retains no Rust pointer, creates no handle, and returns only an int.
    /// The inspected pinned entry path uses invocation-local state and returns
    /// synchronously; maintaining that behavior for the pinned sources is a
    /// project obligation, not an upstream blanket warranty. No upstream
    /// concurrency/reentrancy guarantee is claimed.
    // SAFETY: contract documented above.
    fn modsec_detect_sqli(
        input: *const c_char,
        input_len: usize,
        fingerprint: *mut c_char,
        fingerprint_capacity: usize,
    ) -> c_int;

    /// Calls libinjection's length-delimited XSS detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes. The pinned public
    /// header documents length-delimited, non-NUL-terminated input. Its simple
    /// entry point builds local XSS state and returns no handle, supporting
    /// call-duration borrowing; the public header does not explicitly promise
    /// pointer non-retention on every path.
    ///
    /// Project-owned caller obligation: provide a non-null readable region
    /// for the advertised length and keep it alive through the
    /// synchronous call. The Rust caller uses the input slice, or a live
    /// one-byte local for zero length. The C ABI bridge returns only an
    /// integer and has no project-owned output allocation or handle. The
    /// pinned entry path and build are maintained project assumptions, not
    /// upstream blanket guarantees of non-retention or concurrency/reentrancy.
    fn modsec_detect_xss(input: *const c_char, input_len: usize) -> c_int;
}

/// Bridge values 0/1 are native FALSE/TRUE; all other values (including the
/// bridge's encoding of native ERROR=-1) become a structured backend error.
fn classify_result(result: c_int, operator: &'static str) -> Result<bool, crate::TransactionError> {
    match result {
        RESULT_FALSE => Ok(false),
        RESULT_TRUE => Ok(true),
        _ => Err(crate::TransactionError::DetectorBackend(operator)),
    }
}

/// Evaluate a byte slice using the standalone SQLi detector.
pub(crate) fn detect_sqli(input: &[u8]) -> Result<bool, crate::TransactionError> {
    detect_sqli_with_fingerprint(input).map(|(matched, _)| matched)
}

pub(crate) fn detect_sqli_with_fingerprint(
    input: &[u8],
) -> Result<(bool, Vec<u8>), crate::TransactionError> {
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    // SAFETY: `bytes` is a live initialized slice of the exact advertised
    // length; for empty input it points at the initialized local `empty` byte.
    // The bridge owns fingerprint storage locally; Rust lends only the
    // initialized input extent for the synchronous call. The pinned source
    // assumptions and their maintenance boundary are documented above.
    let mut fingerprint = [0i8; SQLI_FINGERPRINT_CAPACITY];
    let result = unsafe {
        modsec_detect_sqli(
            bytes.as_ptr().cast(),
            input.len(),
            fingerprint.as_mut_ptr(),
            fingerprint.len(),
        )
    };
    let matched = classify_result(result, "@detectSQLi")?;
    // SAFETY: the bridge initializes every output byte before calling the
    // pinned library. Search is bounded by the Rust-owned output extent; a
    // missing terminator cannot cause an out-of-bounds read.
    let end = fingerprint
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(fingerprint.len());
    let fingerprint = fingerprint[..end].iter().map(|byte| *byte as u8).collect();
    Ok((matched, fingerprint))
}

/// Evaluate a byte slice using the standalone XSS detector.
pub(crate) fn detect_xss(input: &[u8]) -> Result<bool, crate::TransactionError> {
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    // SAFETY: `bytes` points to initialized readable storage for the advertised
    // length (including a live byte for the zero-length case). The public API
    // is length-delimited; the pinned simple entry point constructs local XSS
    // state and returns synchronously. This supports call-duration borrowing,
    // but the upstream header does not explicitly promise non-retention on
    // every path or state a threading guarantee.
    let result = unsafe { modsec_detect_xss(bytes.as_ptr().cast(), input.len()) };
    classify_result(result, "@detectXSS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_result_category_is_classified_without_calling_foreign_code() {
        assert!(matches!(
            classify_result(RESULT_FALSE, "@detectSQLi"),
            Ok(false)
        ));
        assert!(matches!(
            classify_result(RESULT_TRUE, "@detectXSS"),
            Ok(true)
        ));
        assert!(matches!(
            classify_result(RESULT_ERROR, "@detectSQLi"),
            Err(crate::TransactionError::DetectorBackend("@detectSQLi"))
        ));
        assert!(matches!(
            classify_result(17, "@detectXSS"),
            Err(crate::TransactionError::DetectorBackend("@detectXSS"))
        ));
    }

    #[test]
    fn bridge_rejects_output_capacity_below_upstream_state_extent() {
        let input = b"1 UNION SELECT 1,2,3";
        let mut output = [b'Q' as c_char; 7];
        // SAFETY: the input and output pointers are live for their advertised
        // lengths; this deliberately undersized output must be rejected before
        // the bridge calls the upstream API or writes to it.
        let result = unsafe {
            modsec_detect_sqli(
                input.as_ptr().cast(),
                input.len(),
                output.as_mut_ptr(),
                output.len(),
            )
        };
        assert_eq!(result, RESULT_ERROR);
        assert!(output.iter().all(|byte| *byte == b'Q' as c_char));
    }
}
