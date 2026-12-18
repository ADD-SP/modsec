# T-3037 Automake-only `unit/` fixture evidence

Source: `/opt/modsecurity-3.0.17` (official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`), local pristine v3.0.17. No fixture was edited. These are three JSON `TESTS+=` registrations under `test/test-cases/unit/`, not three new operator/transform fixture families: `test/unit/unit.cc`'s default target is `secrules-language-tests/operators`; only when target equals that default does it append `secrules-language-tests/transformations`. Explicit target invocation is supported by the usage text `./unit /path/to/file`.

| Automake identity | SHA-256 | entries in native output | native effective assertion | disposition |
|---|---|---:|---|---|
| `unit/operator-libinjection-error.json` | `53aababefb65107cec12b9c086e07db59e972ab81a6d20e9bb1189d8aa398cb2` | 2 `detectSQLi`, 2 `detectXSS` | native reports 4/4 pass | genuinely additional path; not in default operator/transform directories |
| `unit/transformation-hash-base64.json` | `009760e803b3bdf37476af3161482cc27cf82cef75adfc438066791a9fbdd42d` | 2 `base64Decode`, 1 `base64Encode`, 1 `md5`, 1 `sha1` | 5/5 pass | genuinely additional path; shares operation names with transform corpus but not fixture identity |
| `unit/transformation-html-entity-decode.json` | `4187ebd17cd8514075d4df6708b4037d4b7f617418c656f96d7179efa82b53da` | 14 `htmlEntityDecode` | 14/14 pass | genuinely additional path; same operation name as transform corpus, distinct fixture identity |

Reproduction (already-built native executable):

```sh
cd /opt/modsecurity-3.0.17
./test/unit_tests test/test-cases/unit/operator-libinjection-error.json
./test/unit_tests test/test-cases/unit/transformation-hash-base64.json
./test/unit_tests test/test-cases/unit/transformation-html-entity-decode.json
```

Actual summaries respectively: `Ran a total of: 4 unit tests - All tests passed`; `5 ... All tests passed`; `14 ... All tests passed`. The executable printed four/five/fourteen `0 tests failed` result lines. No `--help` option exists (it prints “options are not available -- missing GetOpt”); that text is not a test failure. These are actual native reports, not inferred from registration.

Denominator reconciliation: the existing official replay reports 4,336 occurrences (3,955 operators + 381 transformations; see `verification/unit-replay/CURRENT-UNIT.md`). These three Automake-only fixture identities contribute **23 assertions** (4 + 5 + 14), not 21. Thus the reconciled scope is **4,359 source occurrences/assertions counted on the reported units**, subject to the existing report's distinction between occurrences, assertions, and identity. This is not evidence of 23 more unique operator/transform registrations: the three are distinct `unit/` fixture identities, outside the previously replayed directories. No occurrence-level crosswalk asserting disjointness beyond those fixture paths is claimed.

Rust public-path evidence: `cargo test --locked -p modsec-unit-replay --bin modsec-unit-replay` on repository revision `ff5ce293dbb1a918f463fe5f61112e5e5c0f0aa1` passed 25/25 *adapter/component tests*. It did not replay these three JSON files; specifically no libinjection forced-error shim equivalent and no official hash-base64/html-entity fixture assertions were executed via Rust. Existing `verification/unit-replay` operator replay covers 3,955 operator occurrences; transformation replay covers its registered `secrules-language-tests/transformations` inventory (35 files/381 entries), not these `unit/` identities. Therefore Rust outcomes for all 23 assertions remain uncovered, not passed or equivalent. No Rust/native duplicate mapping is claimed. The earlier 4,336 run is not repeated here.

Assertion detail limitation: native harness applies `ret` and optional `output`/capture comparisons (`unit/unit.cc::check`); summary gives effective aggregate assertion counts, while the native executable does not emit each fixture's raw actual and expectation as a machine-readable report. Per-entry actual/expected pairs are therefore not retained by this run. This evidence closes only native execution identity and aggregate assertion status; it does not satisfy full §5.2 per-case actual preservation. Rust replay and detailed native per-case result extraction remain uncovered.
