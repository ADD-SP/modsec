# Ordinary JSON audit sections — T-2883

## Design and scope

Discovery/base: `960803a7f41c46230d80b8ed88a07e58c821bc21`, containing
#1377/#1387. No competing implementation was read. Rapid iteration; §2.2 is not met.

The JSON admission list rejected B/F before consulting host facts. Render those
members using the existing safe native collection-order policy, not a new header
map: JSON can contain repeated keys, and collapsing them would lose occurrences.
Request headers use native's printable-ASCII/visible-hex projection; response
headers retain UTF-8 strings with JSON escaping. Missing F facts and malformed
response UTF-8 remain typed failures. An explicit empty response-header slice is
distinct from absent facts. This does not widen authorization or suppress errors.

Public native JSON selects no fields for D/G/I/J/K. Accept these as inert JSON
selections (not framed placeholders). C precedes B in request; E precedes http_code
and F in response; H follows response. This also corrects existing E member order.

A configured-default comparison then exposed a second root cause: Rust used
ABFHZ while native's omitted directive selects **ABCFHZ**. Correct the shared
default, including Native selection; explicit recommended ABIJDEFHZ remains
unchanged. Intermediate missing-body observations are permanently retained here.
No production input/ID/configuration is special-cased.

## Reproduction and evidence

`bash verification/audit-json-sections/run.sh /tmp/private-json-audit-results`

Run from a disposable clean checkout. It builds temporary examples with locked
offline dependencies and removes the temporary source on exit. C++ programs call
the installed pristine v3.0.17 public API; no oracle patches/instrumentation,
network, external targets or official test modifications are used.
The direct native probe calls `Transaction::toJSON`; the configured probe uses
`processLogging` with fresh exclusively owned temporary directories. Rust uses
public transaction/authorization APIs. Inputs and commands are in client.rs,
reference.cc, configured.py and run.sh; configured counterpart programs are
`verification/audit-configured-writers/reference.cc` and
`crates/modsec/examples/configured_writers_garden.rs`.

15 direct pairs: AZ, B, F, both, all parts, recommended, reversed directives,
individual D/G/I/J/K, implicit-default-equivalent ABCFHZ, plus ordinary accented
header text and tab. Duplicates, case variants, quotes/backslashes, request/response
association and exact JSON member order are retained using object-pair parsing.
Six configured pairs: Serial/Concurrent × omitted parts/recommended/ABFZ, two
distinct transactions each; phase returns, identity association and Concurrent
index record lengths/digests are checked before redaction.

Only timestamp, deployment server_id and producer engine-version labels are
normalized. No body, header, identity, ordering or message contents are normalized.
Native machine-derived server_id is redacted before raw receipts are exported;
no machine fingerprint is published. Its within-invocation stability is checked.
Checker known-answer and mutation controls reject changed body/header values,
identity, duplicate loss, order/case changes and malformed JSON. The configured
checker actually rejected the missing-default-C intermediate revision; that
failure was fixed, not normalized away.

Original B admission failure is in baseline.txt. The second original observation
is in default-{native,intermediate-rust}.records (deployment label redacted).
These distinguish historical partial implementation from the final behavior.

## Author verification

Source revision: `4ad5cafaf16aac581306e1db61a98595cd4b0e76`.
Commands inherit the image's Cargo flags and use CARGO_NET_OFFLINE=true.
Documentation-only followups do not change production/test semantics.

| Check | Configuration / scope | Outcome |
| --- | --- | --- |
| Clean build | cargo build -p modsec --locked; clean=true scratch checkout, no preheat/sccache; local registry cache restored after initial offline cache miss | PASS; artifact b616dc3c-7492-4cb6-981b-0c84e836df1f |
| Affected tests | cargo test -p modsec --test audit_harness --locked | 84 passed |
| Library tests | cargo test -p modsec --lib --locked | 339 passed |
| Clippy | cargo clippy --workspace --all-targets --locked -- -D warnings | PASS after correcting single-element test loop |
| Formatting | cargo +nightly fmt --all -- --check; standalone client uses nightly rustfmt edition 2024 | PASS |
| Coverage | cargo llvm-cov -p modsec --test audit_harness --locked --summary-only | PASS, 84 tests; selected-suite engine line coverage 30.20%, not whole-workspace/final acceptance coverage |
| Paired public APIs | run.sh; C locale, UTC; v3.0.17, pinned archive SHA f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 | 15 direct + 6 configured pairs passed locally |
| Broad regression / §2.1 | background job job-0000000000005005, same source revision | PASS (job succeeded; workspace transcript artifact 994c1536-91c6-4336-bccf-f961f823ce6a; §2.1 artifact 624bf5e7-e0ca-460c-bae1-245d85c65d77) |

Earlier source ad65a039c1705774c1f7df81c9f5e846aca4fe87 passed workspace tests
and §2.1 in job-0000000000004998, then Clippy failed on a single-element loop;
formatting was not reached. That failure is fixed in the current source.
The later implicit-default change requires the current broad rerun; earlier
success is not presented as evidence for that changed default.

Final paired receipts (deployment labels redacted), metadata and configurations:
artifact `32198a35-f6f6-4bc1-a76d-b26f0dfa1661`.
Current Clippy: `7680534f-8123-4c0e-a69a-59703fd190bc`;
nightly formatting: `d782e91e-bd3c-4687-8f06-7491d6b1e906`;
selected-suite coverage: `fb2ac107-5e40-4554-a050-c51dfa56ea5a`.
Final followup formats only the standalone probe and updates documents/Gap records;
the production/test tree is identical to this checked source.

## §6 scope and limits

No dependency additions/upgrades, Cargo.lock changes, new FFI, unsafe functions,
unsafe blocks or unsafe impls. §6.2 new-version age inventory is empty, including
transitive dependencies. New production paths are safe String/UTF-8 formatting,
existing safe header ordering and changed default selection. No FFI contract,
lifetime or Send/Sync invariant is changed. Existing optional request-body
processing and H formatting are reused; independent Safety review must determine
whether any indirect §6.4 objects require additional evidence, without treating
these author checks as an unsafe safety proof.

Interrupted/failed inspection remains excluded. Missing connection/hostname/
protocol/status facts still error; absent F facts still error rather than invent
headers. Binary response-header JSON, unsupported collection-order platforms,
native machine identity persistence/default-hostname behavior, multiple process
writers, replay, durability/recovery and all other parent Gap exclusions are not
claimed solved. No random or final acceptance threshold is claimed. Gap records
remain Open pending independent verification.
