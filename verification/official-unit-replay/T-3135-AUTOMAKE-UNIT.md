# Automake UNIT occurrence replay (T-3135)

This addendum extends the denominator correction in `T-3037-AUTOMAKE-UNIT.md`; it does not replace earlier inventory or replay evidence. Original fixtures were read in place from `/opt/modsecurity-3.0.17/test/test-cases/unit` and were not changed. Source archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

## Native results and Rust observations

Re-ran the three official executable occurrences:

```sh
cd /opt/modsecurity-3.0.17
./test/unit_tests test/test-cases/unit/operator-libinjection-error.json
./test/unit_tests test/test-cases/unit/transformation-hash-base64.json
./test/unit_tests test/test-cases/unit/transformation-html-entity-decode.json
```

Native aggregates were 4/4, 5/5, and 14/14 assertions passing (23 total). The native client exposes only aggregate per-file output, not per-entry actual/expected values. Its `missing GetOpt` informational line was emitted on each invocation.

Rust replay was conducted only for the two transformation fixtures, through `apply_transformations` in the public Rust API and the `modsec-unit-replay` bridge. `automake-transformations.jsonl` records every original source case, source SHA, ordinal, original expected output and observed actual output. Fresh result: **19/19 output assertions pass** (5 hash/base64 and 14 HTML entity decode). The bridge reports output bytes, not the native unit harness's `ret` assertion; each row therefore records `ret_assertion=not_representable`, not a fabricated pass. No original input or expectation is rewritten.

The operator fixture's four `detectSQLi`/`detectXSS` occurrences remain unexecuted in the Rust bridge. The public rule engine recognizes both operators, but this source fixture specifically requests `libinjection_override="error"`, a native test-harness fault-injection control, not an exposed documented public setting. Recasting these originals as ordinary benign rules would not preserve their test condition or original assertion. This report does not execute those security payload inputs. The operator actual/expected pairs therefore remain uncovered; native aggregate 4/4 is not substituted for Rust execution.

`md5` is now dispatched through the existing public `Transformation::Md5` variant. `base64Encode` dispatch is likewise enabled. No production engine files changed. The existing held `escapeSeqDecode#5` occurrence and the prior indeterminate conversion omission are unchanged.

## Limits

This is a partial official occurrence replay, not completion of the full official UNIT suite or §5.2. Counts are distinct: 3 Automake fixture identities, 23 native assertions, 19 Rust transformation output assertions executed and passed, 4 operator occurrences held. Per-entry native actual values are unavailable from the official aggregate harness. Rust `ret` values are not exposed by the transformation API. No claim of overall native/Rust parity is made for the held operator rows.
