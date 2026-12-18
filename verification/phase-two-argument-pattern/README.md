# Phase-two argument value-pattern context (T-2754)

## Design and scope

Baseline is merged main `f54d116d7adcbf54aee3765fcb26077047aaddc9`
(#1314, T-2724), integrated using `merge_base` before implementation.
Repair ordinary positive, non-chain, non-multiMatch value slash selectors in
`ARGS`, `ARGS_GET`, `ARGS_POST`: source availability, rather than phase one or
absence of a form body, governs compiled pattern selection and physical member
identity. Apply the same original-pattern grouping, appended-selector suffix,
per-candidate effects and final retained context in phase two. Do not change
argument storage, decode rules, regex syntax or host readback order. No rule IDs,
input values, filenames or expected outputs appear in production policy.

Root cause: combined ARGS compilation existed, but evaluation disabled its
standalone pattern selection outside phase-one query scope. Separate phase-one
and query-only gates dropped physical identity, original-pattern grouping and
final retained metadata after target append. Removing only the identity gate
would leave selection and unequal-value final-context differences unresolved.

`#1326` owns name-selector grouping, not value selectors. The author was informed
of these boundaries; name-family predicates and grouping helpers are unchanged.
No public API or dependencies change. Bilingual user summary: this file and
`README.zh-CN.md`.

## Reproduction and observations

Only local inert fixtures and supplied v3.0.17, without instrumentation or traffic:

```sh
OUT=/tmp/t2754-replay bash verification/phase-two-argument-pattern/reproduce.sh
python3 verification/phase-two-argument-pattern/compare.py /tmp/t2754-replay
cargo test -p modsec --test target_update --locked phase_two_argument_pattern
```

`inputs/` records exact complete rules and 15 URI-shaped inputs. Query mode sends
GET with that URI. FORM=1 sends POST /f with Content-Type
application/x-www-form-urlencoded and the URI's query bytes as body. Request body
access is On. Three families × no/literal/pattern append × identity/effects ×
query/form = **36 fixture files, 540 paired transactions**, all agreeing in the
measured scope. This is deterministic fixture execution, not formal random count.
Checks include acceptance, phase continuation, no intervention, callback order,
retained messages/logdata, severity/tags, capture TX readback and adjacent count/
walk/last effects. Empty independent requests, misses, decoded keys, case variants,
repeated/interleaved keys, unequal values and successful/absent append are covered.
Native raw reason/reference strings remain in `after/` but are **not compared**;
byte-reference/capture-offset parity is HELD. The clients do not observe audit,
persistent storage or every host API; no broader §5.3 completion claim is made.

Minimal original: ARGS:/^birch_/ at phase 2, body birch_a=bronze, optionally append
ARGS:basket. Native callback/retained data ARGS:birch_a~bronze, TX.last
ARGS:birch_a. Baseline noappend Rust does not select it; appended Rust reports
ARGS:/^birch_/~bronze and TX.last ARGS:/^birch_/. ARGS_POST append similarly drops
physical identity. Phase-two query ARGS also differs. Baseline replay of the
existing combined-args-append matrix has 8 differing fixture files of 30;
phase-one controls remain agreeing. Complete raw baseline and initial repair:
artifact `a31e0efa-a5a3-49ab-86a6-b2cfd6346a70`, SHA256
`5a7012191af7699a23ac1cc49626e6c62a81ed70041265c3bd5fa0070c14ea05`.
Command: `OUT=verification/combined-args-append/phase2-before bash
verification/combined-args-append/reproduce.sh` at baseline. Initial repair raw
results precede only comment/identifier changes and restoration of the existing
GET+TX append identity control; expanded committed outputs use production code
from commit `5a7f6aaf5` (runtime identical to checkpoint `07557d87...`).

The archive also preserves the rejected synthetic draft effects fixtures:
unquoted '=' in a setvar RHS was rejected by both engines, not counted as execution
parity. It was replaced with '~' in these synthetic inputs (no official inputs
or expectations changed). `controls/` separately saves three phase-two missing-
operand update rejection cases on both engines; native leading blank lines are
preserved, rejection wording is not required identical.

`compare.py` compares observation and metadata streams independently because the
clients print retained metadata at different points. It never rewrites names or
values. Built-in known-answer tests detect altered identity/value/severity and
missing TX readback. A copied output with ARGS:birch_a replaced by ARGS:wrong
correctly exits nonzero. Missing fixtures also fail (exactly 36 files required).
This is disclosed fixed-case evidence, not an approved formal random generator.

## Checks and exact revisions

- Baseline: `f54d116d7adcbf54aee3765fcb26077047aaddc9`.
- Production checkpoint: `07557d87bdf6c752067c6bccaba3a4295e40128a`.
- `cargo test -p modsec --test target_update --locked`: 130 passed at that
  checkpoint; new tests executed 2 tests/540 transaction fixtures. Subsequent
  missing-operand regression: 3 selected tests passed, 128 filtered.
- `cargo test -p modsec --test ordinary_macro_setvars --locked`: 118 passed.
- `cargo test -p modsec --test request_body_contracts --locked`: 54 passed.
- An initial target_update run exposed 5 regressions in existing GET+TX append
  physical names after an over-narrow rewrite; restored that provenance branch,
  then all 128 existing tests passed. No assertion or old fixture was weakened.
- Clean locked offline `cargo build -p modsec --locked --offline --config
  'source.crates-io.replace-with="vendored"' --config
  'source.vendored.directory="/tmp/t2754-vendor"'`: passed in fresh
  `create_container(clean=true)`, no preheat/sccache, source archive from production
  checkpoint extracted into empty /tmp/check (scratch original checkout was old,
  so not used as build source). Source archive SHA256
  `5134817e3443cef16b26ab123d1a85e8dfcb590f86b02b60520972e5e09f237e`.
  `cargo vendor --locked --offline /tmp/t2754-vendor` copied only locked local
  dependencies; source replacement did not change lock/manifests. Build log
  artifact `3ae582a0-b1cd-4701-af0f-25cf336b4543`. GNU target flags retained
  `-D warnings` and inherited mold linker options. No Cargo target/cache override.
- Final workspace regression (§2.1 included), affected all-target Clippy
  `-D warnings`, nightly fmt: final-check job recorded separately after publication;
  pending until actual completion, not claimed passed here.

`provenance.txt` records allowlisted tool and package versions, official archive
hash, and build flags only. Native runtime version in every *.native.err is
ModSecurity v3.0.17; no native patches. CRS was not loaded by these focused tests.

## §6.2 and §6.4 inventory

Cargo.lock/manifests unchanged: no new/upgraded direct, transitive, dev or build
dependencies; 14-day admission is not triggered. Existing pinned dependencies
and native build are reused. Production engine remains independent of ModSecurity.
Verification-only native client links supplied libmodsecurity; no production link.

No project unsafe fn/impl/block or C code is added/modified. Changed safe evaluator
paths can indirectly select additional form/query values for operator evaluation,
so the conservative indirectly affected project-owned inventory is:

| Object | Relation / invariant |
|---|---|
| `modsec::detector::detect_sqli(&[u8])` | Safe wrapper with unsafe call; newly selected pattern values can reach it |
| `modsec::detector::detect_xss(&[u8])` | Same |
| `modsec::detector::modsec_detect_sqli(*const c_char, usize)` | Unsafe extern declaration; live input extent borrowed synchronously |
| `modsec::detector::modsec_detect_xss(*const c_char, usize)` | Same |
| C `modsec_detect_sqli` in `crates/modsec/detector_abi.c` | Indirect FFI bridge; invocation-local nine-byte fingerprint, no retained input |
| C `modsec_detect_xss` in the same file | Indirect FFI bridge; no returned handle/retained pointer |

There are no project unsafe impls. Existing third-party pcre2 and transformations
receive the same valid borrowed byte-slice abstraction; no ownership, pointer,
lifetime, callback, concurrency, ABI or unsafe contract is changed. Regex patterns
and operator invocation machinery are unchanged; compiled combined source selection
is now reachable in additional ordinary phases. Reference snapshot and message/TX
projections copy values/keys as before. Driver is asked to route dedicated Safety
and second independent review for this conservative inventory. Ordinary test
success is not Safety evidence, and no independent Safety conclusion is claimed.

## Remaining scope / HELD

Gap is implemented in this slice, not closed pending independent exact-head
revalidation. Name selectors (#1326), chains, multiMatch, negation, mixed query+
form dictionary scheduling, cross-family unions, non-argument/TX target appends,
JSON/XML/upload, locale/general non-ASCII parity, reason/reference offsets, audit,
persistence, full official/CRS suites, formal integrated random verification and
coverage measurement are HELD, not passed or compatible. Existing phase-one GET+TX
append regressions remain protected but do not close later-phase/form TX appends.
No final acceptance or §2.2 stage transition is claimed.

## Current-main integration replay (2026-12-18)

Tested implementation SHA: `7c0201cb9eab341e915ab2661767cca2a9059d96`,
merging main `5074789f3` (including #1329, #1338, #1341). The retained-metadata
conflict preserves main's aggregate argument metadata before updated argument
pattern metadata, then legacy metadata. Main's distinct name-context branch is
also retained. No fixture, expectation, dependency, unsafe contract or FFI change
was introduced by conflict resolution. The documentation-only evidence commit
following this SHA reuses these results without claiming another execution.

Separate measured checks (rustc/Cargo 1.100.1, inherited Cargo settings):

- `cargo test -p modsec --test target_update --locked`: 131 passed.
- `cargo test -p modsec --test ordinary_macro_setvars --test request_body_contracts
  --test chained_rules --locked`: respectively 120, 55, 122 passed; chained_rules
  has one existing ignored test (not passed).
- `cargo test --workspace --locked`: exit 0, including existing §2.1 regression
  and doctests. Raw commands/results: job `job-0000000000004827`, artifact
  `cc1373de-abdf-4e4d-820a-2dd9ca7e08a8`.
- `cargo +nightly fmt --all -- --check`: exit 0; artifact
  `03fe33e6-d6e3-4dfc-9896-4f7b4c213ed3`.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: exit 0;
  artifact `4eb495ef-0f87-46ed-a414-cbdc848281a2`.
- Fresh `create_container(clean=true)` checked out the exact SHA above. Initial
  `cargo build -p modsec --locked --offline` failed before compilation because
  the clean local index lacks json-event-parser (artifact
  `7c4e1dae-3f86-4ce8-abb4-25dfdb5cff8a`). Resolved offline using
  `cargo vendor --locked --offline /tmp/t2754-vendor` from the supplied cache,
  copying that archive into the clean container and rerunning
  `cargo build -p modsec --locked --offline --config
  'source.crates-io.replace-with="vendored"' --config
  'source.vendored.directory="/tmp/t2754-vendor"'`: exit 0. No preheat/sccache,
  target override or flags replacement. Vendor archive SHA256
  `1572fabee287a1bee60788f839b13ff140b8075090d2337e6e3636b89c3f2fc9`;
  clean build raw log `4709cc3a-83bd-49a5-81cf-a87645fc5a8b`.
- `WORK=/tmp/t2754-refresh-client OUT=/tmp/t2754-refresh-pairs bash
  verification/phase-two-argument-pattern/reproduce.sh`, then
  `python3 verification/phase-two-argument-pattern/compare.py
  /tmp/t2754-refresh-pairs`: 36 files / 540 paired transactions agree; three
  error controls rejected on both sides; comparator known-answer and negative
  controls pass. Raw pairs/stderr/build log archive:
  `b134830b-55f9-41f6-80af-b780c640ab32`, SHA256
  `e663c803520cb97177919faf57a265c2d1e23b5cdd7e3996ac0529099a281887`.
  Inputs/clients remain the tracked files above, reference remains unmodified
  local ModSecurity v3.0.17. No network test traffic.

These are implementer results, not independent approval or Safety evidence.
The §6.2/§6.4 inventory and all HELD exclusions above remain applicable. Prior
independent reports bind the prior head; incremental exact-head reviews and
Safety reassessment are requested before merger decision. Gap remains open.
