/* Project-owned ABI bridge: expose fixed C int results, not a C enum ABI. */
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
