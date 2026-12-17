//! Small byte-oriented FFI boundary for the independently vendored upstream backend.

use std::ffi::{c_char, c_int};

const RESULT_FALSE: c_int = 0;
const RESULT_TRUE: c_int = 1;
// The ABI bridge maps native ERROR (-1) and any other unexpected value here.
#[cfg(test)]
const RESULT_ERROR: c_int = 2;

unsafe extern "C" {
    /// Calls libinjection's length-delimited SQLi detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes and `fingerprint` to
    /// at least nine writable bytes. The pinned public header documents
    /// length-delimited input (which need not be NUL-terminated) and a
    /// writable fingerprint of "8+ characters". The nine-byte allocation is
    /// this wrapper's conservative storage choice, not a quoted upstream
    /// exact-size requirement.
    ///
    /// The pinned simple entry point uses local SQLi state and returns no
    /// handle. This supports call-duration borrowing, but the public header
    /// does not explicitly promise pointer non-retention on every path.
    ///
    /// Project-owned caller obligations: provide a non-null readable region
    /// of `input_len` bytes (the wrapper substitutes a live one-byte region
    /// when the logical length is zero), a non-null writable nine-byte
    /// fingerprint region, and keep both regions alive for the
    /// duration of this call. The call site below satisfies these conditions
    /// with a borrowed input slice and a stack array. The C ABI bridge invokes
    /// the pinned function synchronously and returns only an integer result;
    /// it creates no handle and has no project-owned storage beyond the call.
    /// This does not establish that the pinned implementation never retains
    /// either pointer, nor any upstream concurrency/reentrancy guarantee.
    fn modsec_detect_sqli(
        input: *const c_char,
        input_len: usize,
        fingerprint: *mut c_char,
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
    /// pinned public contract does not explicitly guarantee non-retention or
    /// concurrency/reentrancy; this declaration does not assert either.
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
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    let mut fingerprint = [0 as c_char; 9];
    // SAFETY: `bytes` is a live initialized slice of the exact advertised
    // length; for empty input it points at the initialized local `empty` byte.
    // `fingerprint` is a separate live nine-byte writable array. Pinned API
    // source declares an eight-byte native fingerprint and copies its
    // terminated C string to the caller buffer; nine bytes is conservative.
    // The simple entry point owns local SQLi state and returns synchronously.
    // These facts support call-duration pointer validity, but upstream does
    // not explicitly guarantee non-retention on every path or document
    // reentrancy/thread-safety. No such broader guarantee is asserted here.
    let result =
        unsafe { modsec_detect_sqli(bytes.as_ptr().cast(), input.len(), fingerprint.as_mut_ptr()) };
    classify_result(result, "@detectSQLi")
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
}
