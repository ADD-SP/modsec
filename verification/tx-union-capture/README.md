# Ordinary positive TX union captures

Task T-2599; baseline `6e371ff253010e67ac61b2b23f8cb6279dc41599`.
Public starting receipt: PR #1241 comment 7823159030, integrated
`d2d5e8b7f6d48d39554e160c28b7046f833666dc`. It already confirms admission
and the distinct-valued stale-capture discrepancy; earlier admission checks
were not repeated as a separate step. Only public discussion was read for T-2581.

## Finding and repair

`public-minimal.conf` preserves the public three-line example. Unmodified
v3.0.17 logs `quince|quince`; the public baseline logs `quince|apricot`.
Fresh affected baseline regression `before.out` also fails on derived `TX.keep`:
`quince|apricot` instead of `quince|quince`. `minimal.conf` adds ordinary
assignments and transaction gating to observe downstream effects.

The evaluator saved only the first successful capture subject, but replayed
assignments for every successful projection. Capture bytes now accompany each
successful ordinary same-family TX-union candidate. Before retained logging,
the final successful candidate is published even without assignments; before
an existing assignment replay, the corresponding candidate capture is published.
Selection, ordering, action-major replay and duplicate handling are unchanged.
The opt-in excludes chains, multiMatch, negation and mixed query/TX projections.
Singleton and duplicate controls remain permanent regressions.

## Evidence and reproduction

Run `bash verification/tx-union-capture/reproduce.sh` from a clean checkout with
installed unmodified 3.0.17. Native client uses only public rule loading and
transaction methods, standard in-memory requests and retained/callback messages.
The native client is reused from the existing ordinary positive-union fixture;
all inputs are new inert fruit cases. No instrumentation or native patch.
`native-version.txt` and runtime lines confirm 3.0.17; `rust-version.txt` records
Rust. Cargo.lock is unchanged; builds inherit image Cargo configuration.

`*.native.out` retain raw load/phase/intervention/callback/retained observations.
`before.out` is the expected failing baseline regression (one test).
`after.out` selects only the two new ordinary tests. The matrix uses 12
configurations and POST/GET/POST transaction isolation, including literal,
pattern, mixed literal/pattern, reversal, duplicate, singleton, absent and distinct
nonmatch controls. Independent singleton `papaya` capture checks that the prior
union does not contaminate later captures. Phase 2/5 readback checks saved
`keep`/`trail` retention. `comparison.txt` compares all 88 printed retained data
records in order with native results; no timestamp/ID normalization. A separate
exact public-minimal test verifies final capture without any assignment replay.
Raw native callback records agree with their retained content; Rust callback
timing is not compared.

This is finite ordinary functional QA only. No broad suites, detector execution,
security checks, external traffic, instrumentation, chain/multiMatch/negation,
metadata composition, audit serialization or full compatibility claim. Build,
scoped tests including §2.1 and invalid-selector control, nightly formatting,
and compile-only all-target Clippy are tracked separately in PR receipts.

## §6.4 inventory

No unsafe declarations, blocks, impls, bridge code or dependencies change.
The changed safe caller path is `modsec::evaluate::request_headers` TX projection
capture publication/replay. Operator dispatch can indirectly reach existing
`modsec::detector::detect_sqli`, `detect_xss`, `modsec_detect_sqli` and
`modsec_detect_xss`. Driver was alerted for independent current-head assessment;
ordinary regression results do not substitute for it. No safety clearance claimed.
