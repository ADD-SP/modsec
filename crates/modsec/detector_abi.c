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

int modsec_detect_sqli(const char *input, size_t input_len, char *fingerprint,
                       size_t fingerprint_capacity) {
    /* In the pinned source, the fingerprint lives in state.fingerprint[8].
     * Its token vector is bounded by LIBINJECTION_SQLI_MAX_TOKENS (5), so
     * the generated fingerprint including NUL fits that eight-byte array.
     * Require that full extent before calling the legacy unbounded-copy API. */
    char native_fingerprint[8] = {0};
    if (fingerprint_capacity < sizeof(native_fingerprint)) return 2;
    for (size_t i = 0; i < fingerprint_capacity; ++i) fingerprint[i] = '\0';
    injection_result_t result = libinjection_sqli(input, input_len, native_fingerprint);
    size_t length = 0;
    while (length < sizeof(native_fingerprint) && native_fingerprint[length] != '\0') ++length;
    if (length == sizeof(native_fingerprint)) return 2;
    for (size_t i = 0; i <= length; ++i) fingerprint[i] = native_fingerprint[i];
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
