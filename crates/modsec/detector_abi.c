/*
 * Project-owned synchronous borrow boundary for the pinned v4.0.3 sources in
 * vendor/libinjection/ORIGIN.md. Rust owns each input and lends its exact
 * extent only for this call. These adapters keep no pointer and return no
 * handle. The SQLi scratch output is bridge-local, so Rust has no foreign
 * writable output obligation. The bridge is deliberately synchronous; its
 * contract relies on maintaining the pinned entry paths' call-local parser
 * state and no post-return pointer use. That is a project maintenance
 * obligation, not a blanket upstream warranty. See build.rs for tracked
 * source identity and effective compiler/link trace emitted by cc.
 */
#include "vendor/libinjection/src/libinjection.h"

int modsec_detect_sqli(const char *input, size_t input_len, char fingerprint[9]) {
    /* Pinned SQLi writes an eight-byte fingerprint plus NUL. This private
     * nine-byte array is initialized, live through the synchronous call, and
     * discarded on return; it is never returned or retained by this bridge. */
    for (size_t i = 0; i < 9; ++i) fingerprint[i] = '\0';
    injection_result_t result = libinjection_sqli(input, input_len, fingerprint);
    if (result == LIBINJECTION_RESULT_FALSE) return 0;
    if (result == LIBINJECTION_RESULT_TRUE) return 1;
    return 2;
}

int modsec_detect_xss(const char *input, size_t input_len) {
    injection_result_t result = libinjection_xss(input, input_len);
    if (result == LIBINJECTION_RESULT_FALSE) return 0;
    if (result == LIBINJECTION_RESULT_TRUE) return 1;
    return 2;
}
