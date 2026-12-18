# T2812: public REG observation and original predicate scoring

Author evidence, not independent verification or suite completion. Engine/client
revision measured: `ecbd8b44d26566776b55888f0f7502838fcf9522` (base
`44ccd12406e7d321eedbd58e27714ca4a108b81d`). Later `549ce19d05e6b8d6446f4a45976e525c8e29ec00`
adds only a permanent actual-pair control; production sources are unchanged.

## Design / upstream contract

Read pristine `test/regression/regression.cc`, `common/custom_debug_log.*`,
`src/rule_message.cc`, `src/transaction.cc` and public headers. Upstream checks
original debug PCRE, status, server-log PCRE, then nonempty audit PCRE; parser
rejection has a separate branch. Preserve each assertion independently rather
than short-circuiting away subsequent actuals. Empty audit is a no-op.

The Rust public debug stream is real but bounded. Score unchanged original
predicates against its **actual bytes**, retaining expected, subject, verdict and
`subject_contract=public_bounded_debug`, `compatibility_claim=false`. Previously
executed nonempty predicates were evaluated but their verdicts hidden behind HELD.
A missing original diagnostic is now a failed predicate, not an invented native
message, not automatic proof of an internal-only defect, and not a full logging
compatibility verdict. No production formatting is synthesized from expectations.

Native debug uses existing public CustomDebugLog methods; server/error capture
uses the existing callback and intervention messages, with raw association kept
inside each case. Native audit is explicitly empty only after verifying the
actual audit path is empty: pristine `getAuditLogContent("")` returns empty.
Audit destinations remain excluded; no files are read or written by this new
observation. Rust has no equivalent full server-rendered/audit-byte stream here;
nonempty assertions on these missing channels remain HELD, not false passes.

New opt-in `--regression-observation-contract` adds one classification per
retained message. Associate **full public RuleMessage plus phase** with public
legacy message contexts and actual ordinary log deliveries. Never zip contexts
with retained_messages (they parallel messages), infer from rule syntax, or use
ID alone. Identical consistent decisions classify ordinary/disruptive; absent or
conflicting evidence is `?` and holds comparison. Compare the ordinary subset and
all classified records separately, preserving order, phase, ID, message, logdata
and tags. Severity/version/revision and full log rendering remain unmeasured.
Legacy CLI modes and record shapes are unchanged.

## Actual original results / limitations

`manifest.json` contains versions, commands, allowlisted environment, source and
binary hashes, linkage and the pristine archive hash
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Native runtime identifies v3.0.17. No instrumentation, changed upstream source,
expectations, external traffic, hooks, secrets or file-effect admission.

- All **780 records / 198 files** preserve order, IDs, inputs, metadata,
  expectations, number tokens and source hashes versus T2791 (`preservation.json`).
- Same 79-file selection; **243 actual original pairs**, no tool faults.
  Native original assertions: **243 passed**. Rust: **23 passed, 179 failed,
  41 HELD**. Exit **1** is expected scored failure, not tool failure.
- Explicit predicates: native 439 passed / 8 not reached; Rust 193 passed /
  152 failed / 44 HELD / 58 not reached. Upstream defaults remain separate:
  Rust 606 passed / 27 failed / 53 HELD / 82 not reached.
- Of the earlier 178 explicit HELD predicates, **141 debug predicates now fail
  on real available subjects**, 27 error predicates remain HELD, and ten status
  predicates remain HELD for incomplete host execution. Not all 178 were debug.
  Current debug failures total 143; case-index.json identifies each.
- 194 pairs complete both phase sequences: ordinary messages 188 equal / six
  different; all classified messages 187 equal / seven different. No ambiguous
  classifications in these complete pairs. HTTP/phase outcomes differ in one.
- Eight pairs reject on both sides, 27 native-accepted pairs are Rust-rejected,
  14 encounter incomplete Rust public host execution. Changes versus T2791
  also include intervening engine merges; do not attribute those to this tool.
- **537 originals remain unexecuted HELD**: 455 unselected, 45 multipart/file
  effects, 24 action restrictions, ten rule restrictions, three resource conditions.

This does not meet §2.2 or complete the official suite. Full Rust server/error
rendering, audit bytes, original diagnostic coverage, metadata and unexposed
captures/collections remain missing observables. Missing diagnostic wording is
kept separate from observed host/message differences; no assertion is silently
waived or classified internal-only. Gaps remain open for independent assessment;
no self-closure. Existing original inputs/results permanently preserve each
counterexample. `REG-PUBLIC-OBSERVATION-003.json` indexes the new observations;
previous engine roots remain in `REG-ORIGINAL-SLICE-002.json`.

## Evidence and reproduction

`paired-evidence.tar.gz` SHA-256:
`80fe6585c2cda54081e1c0d8867a1bba0961e6adaa98b72fb48f61d6963cfd62`.
Contains exact 780 records with both sides, raw bytes/frames, original source
files, clients, subjects and verdicts; compiled executables omitted. Raw native
transaction IDs/times are retained, not coalesced. No full debug text equality or
full log normalization is claimed. The run is one isolated process/transaction
per case. `controls.tar.gz` separately retains synthetic phase-four deny and
wrong-status known answers, not counted as originals. Tests retain malformed
frame/cardinality, unavailable process, invalid predicate and ambiguous-association
controls. A first added phase-four test omitted response-body access and correctly
failed to observe a rule that did not execute; corrected fixture enables body
access and supplies text/plain. This was a fixture error, not an engine fix.

```sh
git checkout ecbd8b44d26566776b55888f0f7502838fcf9522
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection verification/modsecurity-regression/local-functional-files.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-rerun
# Exit 1; inspect scored results. Use a new output directory.
```

For controls, extract controls.tar.gz and use its inputs directory as root with
`--execute-file controls.json`. Expected exit 1; 409 succeeds and 418 fails on
both sides. Rebuild clients; do not reuse archived binaries.

## Checks and complete engineering inventory

Job `job-0000000000004843` pins ecbd8b44 and saves original pairs plus checks.
Clean scratch `f64a6dbf-8ba1-4e28-b752-f4a5bff6a444`, clean=true,
preheated_from=null, checked out exact ecbd8b44. Inherited Cargo settings retained.

| Separate check | Result |
|---|---|
| clean `cargo build -p modsec-reference-regression-replay --locked` | passed |
| `cargo test -p modsec-reference-regression-replay --locked` | 8 passed, also clean scratch |
| Python REG `unittest discover ... -p 'test_*.py'` | 44 passed at 549ce19d; 43 at measured run |
| legacy reference `test_rust_batch.py` | 57 passed, clean scratch |
| §2.1 `cargo run -p modsec --example three_transactions --locked` | GET Continue / POST 403 / GET Continue, clean scratch |
| `cargo +nightly fmt --all -- --check` | passed |
| `cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | passed |
| new native binary `g++ -std=c++17 -Wall -Wextra -Werror ...` | passed in actual pairs and controls |

Logs are in checks/. Final additions are Python controls and evidence/docs only;
Rust/native implementation bytes match measured revision. No duplicated workspace
run, random quota claim, coverage claim or final-acceptance claim.

§6.2 direct/indirect inventory: no added/upgraded Rust direct, transitive, build
or dev dependencies; Cargo manifests/lockfile unchanged. Existing installed
libmodsecurity v3.0.17 remains verification-only. No runtime dependency admission.

§6.4 direct/indirect inventory: added/modified Rust unsafe fn/method: none;
safe-internal-unsafe function/method: none; unsafe impl including Send/Sync: none.
Changed Rust verifier uses existing safe Engine/Transaction/Observer/debug/message
APIs only, no changed production FFI wrapper, safety contract, resource lifecycle,
threading or dependency invariant. Native verifier adds public C++ audit-path
observation; no Rust FFI boundary or wrapper is added/changed. Existing production
PCRE2/libinjection/XML FFI paths are exercised but their code/contracts/invariants
are unchanged, not indirectly modified. No affected project-authored unsafe
object identified; independent review must confirm this scope.

## Redirect metadata follow-up (RegExecution coordination)

For newly selected actions.json#2/#3 in RegExecution's separate extension,
pristine v3.0.17 **parses but never asserts** expected.redirect_url:
regression_test.cc:213/437 parse/serialize it; regression.cc:103 appends actual
intervention URLs to r.location, but its verdict branch does not check location.
The adapter now records `outcome=not_asserted` for this known metadata, retaining
actual concatenated intervention URLs and a separately labeled supplemental exact
comparison. Wrong expected metadata is never reported as a passed assertion.
Both real and wrong supplementary comparisons are permanently tested. Existing
phase-intervention compatibility comparison still requires actual URLs to agree.
Its Rust URL projection now recognizes the actual legacy parser's
`path_utf8_hex` field (with `path_hex` supported for other explicit frames).

`redirect-control.json` retains a real local `/fruit/pear` phase-four redirect,
input, both commands/frames/raw results, and supplemental positive/wrong metadata
results; it is not an official-original count. The existing legacy parser only
supports `/fruit/` redirects; this PR does **not** broaden that parser/admission
or claim arbitrary URL support. RegExecution owns any such extension. Initial
control errors from missing prepared defaults and an unsupported relative path
were corrected to use the existing prepared-case and supported local path; no
production or upstream fix. No traffic follows any redirect.

Final Python suite: **46 passed** including actual URL-corruption detection;
checks/redirect-tests.log. Previous 243-pair archive remains exactly as measured:
its selected originals have no redirect_url expectations or admitted redirects,
so this follow-up does not change their scoring or compatibility projections.
Rust/native production, dependency and unsafe inventories above are unchanged.
