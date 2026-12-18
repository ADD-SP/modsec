# Automake `unit/` evidence delta (T-3037)

This focused report carries forward the measured evidence from predecessor PR [#1464](https://github.com/ADD-SP/modsec/pull/1464), head `ad07fd821162438d147db6a1ae3864e777715bf2`. The predecessor PR body is immutable; this report supplies the corrected denominator and does not alter its public history. The report was taken from that exact checkout; no tests were rerun for this carry-forward.

## Source and identity

Source: pristine `/opt/modsecurity-3.0.17`, official archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. No fixture was edited. These are three `TESTS+=` registrations under `test/test-cases/unit/`, not three new operator/transform fixture families. `test/unit/unit.cc` uses `secrules-language-tests/operators` by default, appending transformations only for that default target; explicit fixture invocation is supported (`./unit /path/to/file`).

| Automake fixture identity | SHA-256 | native entries/assertions | native outcome |
|---|---|---:|---|
| `unit/operator-libinjection-error.json` | `53aababefb65107cec12b9c086e07db59e972ab81a6d20e9bb1189d8aa398cb2` | 4 (2 `detectSQLi`, 2 `detectXSS`) | 4/4 pass |
| `unit/transformation-hash-base64.json` | `009760e803b3bdf37476af3161482cc27cf82cef75adfc438066791a9fbdd42d` | 5 (`base64Decode` ×2, `base64Encode`, `md5`, `sha1`) | 5/5 pass |
| `unit/transformation-html-entity-decode.json` | `4187ebd17cd8514075d4df6708b4037d4b7f617418c656f96d7179efa82b53da` | 14 (`htmlEntityDecode`) | 14/14 pass |

Native commands already executed against that source:

```sh
cd /opt/modsecurity-3.0.17
./test/unit_tests test/test-cases/unit/operator-libinjection-error.json
./test/unit_tests test/test-cases/unit/transformation-hash-base64.json
./test/unit_tests test/test-cases/unit/transformation-html-entity-decode.json
```

Actual summaries: respectively `Ran a total of: 4 unit tests - All tests passed`, `5 ... All tests passed`, and `14 ... All tests passed`; the executable printed four, five, and fourteen `0 tests failed` lines. Its `--help` output (“options are not available -- missing GetOpt”) is not a test failure. This is native harness output, not an inference from registration.

## Denominators and uncovered scope

The previously reported 4,336 are replay **occurrences** (3,955 operator + 381 transformation occurrences), not a count of fixture identities or a Rust test count. Adding the three native fixture aggregates gives 4,359 occurrences/assertions in the reported scopes. The three distinct `unit/` identities contribute 23 aggregate native assertions (4 + 5 + 14), **not 21**. They are outside the previously replayed directories; this does not establish 23 new unique operator/transform registrations or an occurrence-level crosswalk beyond those fixture paths. Registration/path count (three), native assertion count (23), and Rust test count (25) are separate quantities.

On Rust revision `ff5ce293dbb1a918f463fe5f61112e5e5c0f0aa1`, `cargo test --locked -p modsec-unit-replay --bin modsec-unit-replay` passed 25/25 adapter/component tests. This did not replay the three fixtures. Existing operator replay covers 3,955 occurrences; transformation replay covers 35 files/381 entries from `secrules-language-tests/transformations`, not these `unit/` paths. Rust public-path outcomes for all 23 fixture assertions therefore remain **uncovered**, not passed or equivalent. The earlier 4,336 run is not repeated here.

The native harness checks `ret` and optional `output`/capture (`unit/unit.cc::check`). Its aggregate summaries do not preserve raw actual/expected values per fixture entry; per-entry native actual/expected pairs are also **uncovered**. Thus this evidence establishes fixture identity and aggregate native pass counts only, not complete §5.2 per-case preservation. No Rust/native duplicate mapping is claimed.

## Public finding response

Reviewer finding on #1464 identified the inconsistent “21” denominator against 4+5+14. Corrected here to 23; there is no other 21-entry basis. The predecessor erratum and subsequent review on #1464 already document that correction and the remaining limitations. This report preserves those limits and does not claim full §5.2 completion. The PR #1464 Rust 25/25 figure is expressly labeled adapter/component tests, not fixture replay.
