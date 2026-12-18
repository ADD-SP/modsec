# T-3135 post-merge continuation check

This follow-up was run on integrated revision `fdfc43c8263ebc4b58d2312cc1139f7cd8837592` after PR #1512. It records a fresh bounded KAT, not a rerun of the official error-injection cases or a claim of full UNIT coverage.

## Fresh focused KAT

Command:

```sh
bash verification/unit-replay/reproduce_transformations.sh /tmp/t3135-kat
```

The script built the Rust replay bridge with inherited Cargo settings, compiled the local reference client, and ran synthetic known-answer cases through both actual clients. Its transformation execution pass observed 381 rows from the separate `secrules-language-tests/transformations` inventory: 380 executed and compatible, one retained as held, zero incompatible. Inventory SHA-256: `595873d91d7419fa09f2ba1c8f7e5366ae0a389e1ab864d635234796319962db`; result SHA-256: `a61942303b6359228e6599da4606d13bad61774edd8508760c8f728beda8928f`. The transformation execution Python suite passed 11 tests, including the actual-client synthetic KAT (no skip). These are adjacent tool KATs, not executions of the three Automake occurrences described below.

Additional fresh checks passed: `python3 -m unittest discover -s verification/official-unit-replay -v` (1 test), `python3 -m unittest discover -s verification/unit-replay -p 'test_automake_registration.py' -v` (5 tests), and `python3 -m unittest discover -s verification/unit-replay -p 'test_transformation_execution.py' -v` (11 tests, 1 actual-client test skipped because clients were not set in that standalone invocation; the documented reproduction above ran it without skip).

## Occurrence results and remaining bounds

The untouched native Automake run and per-occurrence Rust transformation observations remain exactly as recorded in `T-3135-AUTOMAKE-UNIT.md` and `automake-transformations.jsonl`: native aggregate 4/4 + 5/5 + 14/14 assertions (23); Rust output assertions 19/19 (5 hash/base64, 14 HTML entity decode). Those records include original source identities, source checksums, expected and observed outputs per occurrence. Native harness output is aggregate-only, so it does not supply per-entry actual/expected values; Rust transformation API does not expose the native `ret` assertion.

The four `detectSQLi`/`detectXSS` occurrences were not run through the Rust bridge. Their native test condition uses `libinjection_override="error"`, a test-harness fault injection not offered through the documented public engine/operator API. Recasting these as ordinary engine rules would change the original condition, and running the original payload entries is outside the synthetic-benign-only fixture constraint. Accordingly, no actual/expected pair or assertion result is claimed for these four rows. Existing native aggregate results are not substituted for Rust results. No safe public-path adapter was identified.

The `escapeSeqDecode#5` conversion remains held because its source conversion is indeterminate. The existing one conversion omission is unchanged. No original inputs, expected values, registrations, or assertions were modified. This report does not claim complete UNIT execution or compatibility.
