# Ordinary capture composition after latest-main integration

The author integrated main e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9
(including #1096 and #1234) with Swarm merge_base, cleanly, preserving both
parents; resulting checkpoint: 0d2916e213786984d45743ead9d31aa78b1af3b9.
No previous tests or artifacts were treated as results for this new union.

`combined.conf` is one ordinary standalone pass/log ruleset: query and form
name pattern captures, request and response header-name captures, #1096-style
mixed named GET/POST plus method selectors, adjacent TX accumulation and
immediate readback, later @contains and @streq, final capture/log metadata.
Six independent transactions reuse the ruleset: interleaved duplicates,
reversal, each singleton, empty input and nonmatching labels. No chain,
multiMatch, detector, policy, external traffic or security-behavior execution.

## New finding, separate ownership and passing control

On the integrated checkpoint, the first row of `first-inputs.tsv` yielded
native form accumulation `>Clover>Dahlia`, Rust `>Dahlia`. Full first failure
is immutable artifact 0a57a18c-6a90-4c73-821e-a35998ed977a, SHA-256
38b13d5da97bbf8770b2dbb772c5a4f17442d41dd1a114a465604fe4ddfc75e3.
The new finding is tracked in FORM-NAME-PATTERN-CAPTURE-REPLAY-001 and
assigned to T-2583 / agent-6155. This is distinct from the original header bug:
form-name patterns have final context selection but lack eligibility and
paired dictionary-order scheduling for repeated capture TX replay. A transient
author implementation at 07ea022dfe02099205390a657461208de9f2123f demonstrated
a bounded repair; it was removed immediately on receiving the separate-ownership
instruction. No form production fix remains in #1239.

The full repeated-form regression and all assertions remain present, explicitly
ignored pending T-2583, and are NOT counted passing. To discriminate #1239's
header change from that pre-existing discrepancy, a separate permanent control
uses `single-form-inputs.tsv`: one form name hit alongside repeated/reversed
query and header names and the same mixed selectors. It has independently
measured native expectations in `single-form.native`. Original header tests
and assertions are unchanged.

## Reproduction and observations

`sh verification/header-capture-union/reproduce.sh /tmp/header-capture-union`
builds the new native public-API client against unmodified installed 3.0.17,
checks fresh ordered native output against `expected.native`, then runs only
the new single-form composition Rust test. The test compares every retained message and
observer delivery and checks all thirteen final TX/readback fields. It prints
raw retained Rust observations. `version.txt` is a fresh nonsecret allowlist;
Cargo uses locked dependencies and inherited build flags. No instrumentation.

The six single-form composition streams agree; the full repeated-form test
remains a known failing pending regression, not an acceptance result. This is participating-author
finite functional evidence, not independent verification, §6.4 evidence, or a
general compatibility claim. Original header regressions and their earlier
provenance remain unchanged. New exact-head build/regression/fmt/Clippy receipts
are recorded separately on #1239.

## Actual project-owned §6.4 inventory

The changed evaluator and the ordinary @streq/@contains routes contain no
internal unsafe/FFI and introduce no unsafe impl. They are not themselves
§6.4 objects. Regex goes through the safe project `modsec::regex::Regex` facade
to the third-party PCRE2 crate; that facade contains no project-owned unsafe.
The only Rust source with project-owned unsafe is `crates/modsec/src/detector.rs`.
Changed accumulated TX values can indirectly feed later operator rules:
`Transaction::process_request_headers` / `process_request_body` /
`process_response_headers` -> `evaluate::request_headers` -> later TX selector ->
`MethodOperator::DetectSqli` / `DetectXss` -> safe wrapper -> FFI declaration ->
project C bridge `crates/modsec/detector_abi.c` -> pinned native implementation.
The four individually affected Rust objects are:
- `modsec::detector::detect_sqli(&[u8])`
- `modsec::detector::detect_xss(&[u8])`
- `modsec::detector::modsec_detect_sqli(*const c_char, usize) -> c_int`
- `modsec::detector::modsec_detect_xss(*const c_char, usize) -> c_int`

The project bridge functions are the corresponding global C
`modsec_detect_sqli` and `modsec_detect_xss` in that full source path. There
are no additional unsafe impls here. The implementation and contracts of these
objects are unchanged, but the producer/readback stream has changed. Driver
must arrange independent current-head assessment; no detector execution is
performed by this author QA and older Safety receipts are not claimed for it.
