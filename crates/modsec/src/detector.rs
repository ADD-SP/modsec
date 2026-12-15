//! Small byte-oriented FFI boundary for the independently vendored upstream backend.

use std::ffi::{c_char, c_int};

const RESULT_FALSE: c_int = 0;
const RESULT_TRUE: c_int = 1;
#[cfg(test)]
const RESULT_ERROR: c_int = 2;

unsafe extern "C" {
    /// Calls libinjection's length-delimited SQLi detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes and `fingerprint` to
    /// at least nine writable bytes. Neither pointer is retained.
    fn modsec_detect_sqli(
        input: *const c_char,
        input_len: usize,
        fingerprint: *mut c_char,
    ) -> c_int;

    /// Calls libinjection's length-delimited XSS detector.
    ///
    /// # Safety
    /// `input` must point to `input_len` readable bytes. The pointer is not retained.
    fn modsec_detect_xss(input: *const c_char, input_len: usize) -> c_int;
}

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
    // `fingerprint` is a live nine-byte writable array, as required by the
    // upstream API. The call is synchronous and upstream does not retain either
    // pointer. The backend has no shared mutable state in this call interface.
    let result =
        unsafe { modsec_detect_sqli(bytes.as_ptr().cast(), input.len(), fingerprint.as_mut_ptr()) };
    classify_result(result, "@detectSQLi")
}

/// Evaluate a byte slice using the standalone XSS detector.
pub(crate) fn detect_xss(input: &[u8]) -> Result<bool, crate::TransactionError> {
    let empty = [0u8];
    let bytes = if input.is_empty() { &empty[..] } else { input };
    // SAFETY: `bytes` points to initialized readable storage for the advertised
    // length (including a live byte for the zero-length case). The API is
    // synchronous, length-delimited and does not retain the subject pointer.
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
