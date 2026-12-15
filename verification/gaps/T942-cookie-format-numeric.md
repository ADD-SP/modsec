# T942 — SecCookieFormat numeric load subset

- **Category/status:** compatibility behavior; implementation and paired local regression recorded.
- **Scope:** directive loading only for the exact values below, plus the existing ordinary synthetic-cookie outcome test for formats 0 and 2. No broader cookie-parser conclusion for 3 or 00.
- **Native reference:** unmodified installed ModSecurity v3.0.17 (`pkg-config --modversion modsecurity`); public C++ `RulesSet::loadFromUri`.
- **Reproduction:** `g++ -std=c++17 -Wall -Wextra -pedantic verification/gaps/T942-cookie-format-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t942-native && /tmp/t942-native`
- **Input:** probe writes `SecCookieFormat <value>` (or no argument), followed by `SecRuleEngine On`; no request or cookie is sent.
- **Observed native results:** `0`, `2`, `3`, `00` load (return 0); `1`, missing, and `fruit` fail (return -1).
- **Rust regression:** `crates/modsec/tests/cookie_format.rs`, `numeric_cookie_format_subset_and_leading_zero_are_retained` and `malformed_and_unsupported_values_are_load_errors`; metadata getter is asserted to preserve 0/2/3 (`00` parses to 0). The implementation accepts exactly these numeric values, not all numbers.
- **Ordinary behavior evidence:** Existing integration case `accepted_formats_resolve_the_same_borrowed_cookie_collection` compares 0/2 on a synthetic `color=green; fruit=pear; color=blue; empty=` header. This task makes no claim for format 3/00 execution.
- **Boundary:** synthetic inputs only; no live traffic, credentials, sessions, or secrets. Loading outcomes do not establish the semantics of native formats beyond the tested result.
