/*
 * Project-owned synchronous ABI bridge. Each function forwards its borrowed
 * pointer/length arguments during this call and returns only a fixed C int;
 * this layer stores no pointer, creates no handle, and allocates no output.
 * Those source-level facts do not add a non-retention or concurrency
 * guarantee to the pinned callee's public contract.
 */
#include "vendor/libinjection/src/libinjection.h"

int modsec_detect_sqli(const char *input, size_t input_len, char *fingerprint) {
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
