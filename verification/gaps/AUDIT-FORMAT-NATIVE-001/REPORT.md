# Explicit Native audit format admission and bounded A/Z evidence

- **Category:** feature/compatibility difference
- **Status:** Native directive admission and ordinary Serial A/Z behavior addressed in PR #1041; full audit-format compatibility remains open.
- **Public counterexample:** PR #1032 comment #7793323449, full body preserved in `paired-evidence/public-1032-7793323449.txt`.
- **Original evidence:** participating Designer bundle `4b1f820f-461b-4e47-896b-862d9858e658`.
- **Paired report/raw evidence:** `paired-evidence/AFTER-b082.md`, `paired-evidence/after-b082/`, and companion BEFORE records. This source-only bundle was measured on task base `566fdab901746cb2ff8de91ad4d753f0191ac9a6` and AFTER checkpoint `b082b6a19c1801cd214229895ea14367a5c281d5`. Full artifact SHA-256: `eed05e1d49dea0f2376cf6858a57d07d9ee7f72fa3abc24cbc26c0e8d157911b`.
- **Subsequent paired report:** Designer reports a further exact BEFORE/AFTER at `4cc8d257fc47f93827fa5d201b800894eefa958e`, including an all-uppercase `SECAUDITLOGFORMAT Native` control. Its bundle ID `7a3bd8d3-a31c-4c0b-95ed-e3340c7aaedf`, SHA-256 `5ab869fed8c199cec55ef9ebe3e1f4c54a9daea583c23cf25393eaa9a03a6613`, was not retrievable in this turn; Driver was asked to restore/access it. The measured 4cc8 production behavior is equivalent to the current production code; later current-head changes only add tests.

## Confirmed scope

The full public #1032 report records explicit `SecAuditLogFormat Native` accepted by installed unmodified v3.0.17 and rejected by Rust. The paired synthetic fruit-only fixture isolates a lowercase directive name (`secauditlogformat Native`) and confirms that the reference accepts it while the pre-fix Rust checkpoint rejects it. After the parser change, paired Designer reports acceptance on both engines and two Native A/Z records with equal results under the declared normalization, with ordered phase message IDs agreeing. The later paired report adds all-uppercase directive spelling and likewise reports reference acceptance/emission and Rust BEFORE rejection versus AFTER acceptance/emission of two normalized-equal A/Z records.

These are author/participating-Designer measurements, not independent review or acceptance. They cover only the declared offline synthetic Serial A/Z cases. Rust returns caller-owned serialization bytes and does not create the native configured sink. No automatic delivery parity is claimed.

## Retained controls and exclusions

The permanent typed regression exercises directive and value capitalization; compiled effective format with/without a destination and with auditing disabled; duplicate Native; missing, unknown and malformed values; and distinguishes recognized JSON/HTTP/XML as `Unsupported` from invalid syntax. Other output formats are not implemented and never degrade silently to Native. Designer evidence explicitly retains JSON-related native-accepted/Rust-rejected variants as unsupported capability gaps. Native serialization beyond the measured A/Z subset, automatic sinks, identity generation and repeated logging are not closed by this entry.

## Reproduction

The source-only paired bundle preserves clients, shared physical rule files, input TSV, raw ordered client outputs, native physical sinks, Rust serialization, normalization, hashes, selected versions, commands and per-case results. From the original evidence environment, restore it under `/tmp/t2125-evidence`, then use the commands documented in `paired-evidence/AFTER-b082.md`; the retained manifest is `paired-evidence/fixture-manifest.sha256`. The run script requires a disposable checkout at the stated SHA and freshly compiles both source clients; archived executables are not included. The 4cc8 supplementary raw bundle remains pending restoration as noted above.
