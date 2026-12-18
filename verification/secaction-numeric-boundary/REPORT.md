# SecAction physical numeric operand boundaries (T-2683)

## Scope, reproduction and reference

This is a bounded follow-up to #1277 and T2531-001, not a full scanner or
compatibility claim. Original `mixed-150` through `mixed-155` and sixteen fresh
ordinary fruit-label controls exercise accuracy/maturity, unconditional and
conditional declarations, same-list apostrophes, later quoted declarations,
comments and following apostrophe-free statements. One existing combined numeric
metadata fixture is also retained unchanged. All 23 complete inputs are in
`evidence/cases/`; results are in `before/`, `native/` and `after/`.

```sh
bash verification/secaction-numeric-boundary/reproduce.sh /tmp/t2683
cargo test -p modsec --test message_logging secaction_numeric_boundary --locked
```

The temporary programs call public APIs only. Native uses an unmodified
`/usr/local` libmodsecurity; pkg-config and runtime both report v3.0.17. Appendix A
release tarball SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Compiler, Rust and linked-library details are retained in `evidence/reference.txt`.
No instrumentation, hooks, external transactions, environment dumps or detector
inputs are used. Builds inherit Cargo configuration and locked dependencies.

Before results were reproduced on authorized T-2678 baseline
`194a6a9220123d562d50b0b95897dc3f5bf896ce` (checkout SHA verified).
After results are at `c4653ca80326dad25a48e3dcc31ffb993beec55f`;
production code is unchanged since `d4884d7c9e755879fc7f596f1639e768ced50d53`.
Native evidence for the first 22 controls was captured before the fix and
repeated afterwards; the additional combined fixture was confirmed separately.
Independent confirmation is pending.

## Observations and general cause

A bare numeric accuracy/maturity token is physical free text: it can include
commas, double quotes, newlines and action-looking text. A subsequent apostrophe
can invalidate the entire load; without one, following statements are owned by
the numeric operand rather than executed. Conditional-rule lowering already
resolved these boundaries against physical source. SecAction only truncated its
local list, so it could admit apostrophe-boundary sources and could independently
parse following bare statements (sometimes spuriously rejecting them).

The fix adds `statement::SecAction::actions_span` to the public parsed AST
(the same range form as SecRule's action span) and shares the existing
physical source-boundary resolution between both declaration forms. Terminal
numeric ownership stops statement lowering at physical EOF. Existing numeric
prefix validation and metadata projection remain unchanged. There is no
fixture/ID/message matching, new dependency, FFI or unsafe code.

| Controls | Native | Before SecAction | After |
|---|---|---|---|
| mixed-150..155 | reject all six | incorrectly accepts all six | reject all six |
| same-list/later quoted label, both fields | reject | incorrectly accepts | reject |
| following apostrophe-free bare statement | one declaration retained | rejects suffix action | one declaration retained |
| following comment without apostrophe | one declaration retained | already agrees | unchanged |
| adjacent conditional versions | corresponding reject/accept | already agrees | unchanged |
| original combined metadata fixture | reject | incorrectly accepts | reject |

All 23 native/Rust load decisions agree after the fix. Rust client `load` is
the retained known-ID count (nonnegative means accepted), not a native return
code; its original-metadata baseline has IDs outside that count. Accepted fixtures reuse
one ruleset for HEAD/GET/HEAD. Native headers return 1 without intervention or
status (0); Rust returns Continue. Both retain only apple, accuracy 9/maturity 0
or accuracy 0/maturity -2 and TX:fruit=apple on matching transactions. Conditional
GET has no message or TX value; unconditional GET retains apple. No pear message,
status 418 or pear TX update from the following swallowed declaration occurs.
Raw native logs and Rust retained messages are preserved. Compare semantic rule
IDs, ordered messages, numeric metadata and TX values, not log wording, file-line
format or generated transaction IDs; transaction order is retained. No audit
sink is enabled. This is not evidence for unrelated phases or persistent state.

Permanent tests additionally cover signed numeric limits, CRLF/LF, quoted numeric
controls that preserve the next statement, apostrophes in comments, labels,
absence of the swallowed rule, and fresh transaction state. The original combined
metadata test was not deleted: its full source now asserts native rejection and
each original declaration independently retains its original numeric/tag/severity
assertions across POST/GET/POST. Its previous acceptance expectation conflicted
with native physical token ownership.

## Separate check receipts

At `c4653ca80326dad25a48e3dcc31ffb993beec55f`:

- Clean locked production build: `cargo build -p modsec --locked`, passed in
  clean=true scratch container (no preheat/shared sccache), exact checkpoint
  imported by Git bundle and SHA verified. Inherited production `-D warnings`.
  Log artifact `67dea812-23c7-48d1-ad97-a9874cae317f`.
- Affected tests: `cargo test -p modsec --lib --test message_logging --test
  default_action_groups --test rule_origin --test phase1 --locked`: lib 318,
  message_logging 267, default_action_groups 56 (+2 existing ignored) passed.
  The command stopped at phase1: 112 passed, one pre-existing failure
  `regex_runtime_errors_are_typed_and_sticky`. Separate rule_origin run: 138 passed.
- The same phase1 failure occurs before this delta at
  `8f97f17f48b7fef4e458e2c63132c2963494ced9`, in the same initially clean
  container. Log artifact `bc94dc6e-9ff3-4900-b6de-84cd0de025de`.
  Earlier T-2678 baseline passes all 113. The intervening change is #1281;
  reported to Driver for owner assessment. No regex change/test weakening here.
  The successful 112 include established §2.1 method/403 transaction coverage.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.
- Public-API bounded reproduction: completed all 23 fixtures, matching decisions
  and the accepted transaction effects described above.

Earlier job `job-0000000000004723` at `13f26aca3` passed fmt, Clippy and its
22-fixture reproduction; tests found the stale combined metadata expectation.
That input and assertions have been preserved/corrected as explained above and
message_logging now passes. No workspace-wide acceptance run is claimed.

## Unsafe scope inventory (author assessment, not safety clearance)

Changed production is safe `Engine::load` framing and the safe parsed SecAction
span. Existing detector foreign declarations `detector::modsec_detect_sqli` and
`detector::modsec_detect_xss`, and safe unsafe-containing wrappers
`detector::detect_sqli`/`detect_xss` are unchanged. Parsing/lowering has no call to
these wrappers; no pointer, lifetime, concurrency, generic bound or foreign
contract changes. There are no new, modified or indirectly affected unsafe
objects identified. Independent exact-head scope assessment remains required.

## Integration follow-up (2026-12-18)

Merged main `7dc9c0ff8` at `cfa8ecd9db6e71bcd8521133d0c823ea92caabaf`,
retaining all additive message_logging modules. Job `job-0000000000004745`
at that exact checkpoint attempted these checks separately:

- `cargo test -p modsec --test phase1 regex_ --locked`: compile failure; no tests ran.
- `cargo test -p modsec --lib --test message_logging --test default_action_groups --test rule_origin --test phase1 --locked`: compile failure; no tests ran.
- `cargo build -p modsec --locked`: compile failure.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: compile failure.
- `cargo +nightly fmt --all -- --check`: module ordering difference after merge;
  corrected and rerun successfully at `87bedba8751b6a7cddba05485862bd38cd748571`.
- `bash verification/secaction-numeric-boundary/reproduce.sh /tmp/t2683`:
  Rust client compilation failed; no new comparison conclusion.

The compilation failures are E0308 at lib.rs:8061/8065: the disabled-inspection
multipart path matches Result, while `multipart::parse_with_headers` now returns
`MultipartParse`. Both incompatible pieces are already present together in
main `7dc9c0ff8`; this numeric-boundary delta does not modify that path. The
integration regression was reported to Driver for the multipart owner, rather
than making an unrelated body-processing change here. Compile log artifact:
`bb10b331-69f3-488b-bafc-69ef0feb9b1d`; all separate outcomes are retained by
that job. Earlier successful checks remain historical, not green evidence for
the integrated revision. Merge remains blocked pending baseline correction and
affected reruns. No new clean-build success is claimed for this integration.

## Repaired integration receipts (2026-12-18)

Integrated main `3e669376db4b040c38b95ff487cce227ea5f2b3b` at
`494bdf1f8ed6e1e4cd2d1303c42bb8932e0cd40a`. The inherited multipart
compile error and regex phase1 failure are now resolved. Separate checks:

- Clean locked production build: `cargo build -p modsec --locked` passed
  in clean=true container `0bf8ae57-ce76-4105-867e-087de03329aa`, without
  preheat/shared sccache, after importing and verifying the exact checkpoint.
  Inherited production warning flags; log `6ae60e27-00d3-444d-97c5-74bd96ce15ca`.
- Job `job-0000000000004753`: `cargo test -p modsec --lib --test
  message_logging --test default_action_groups --test rule_origin --test phase1
  --locked` passed: lib 321, message_logging 278, default_action_groups 56
  (+2 existing ignored), rule_origin 138, phase1 114, including §2.1 and the
  repaired regex regression. Log `d9d7aa67-e1b3-4d05-9ec6-a7626be45e54`.
- Same job: `cargo +nightly fmt --all -- --check` passed (empty log
  `fbce7d67-5c8d-439f-bd5a-17dc1ecceaa4`).
- Same job: `cargo clippy -p modsec --all-targets --locked -- -D warnings`
  passed; log `b97fbeac-363b-441f-bfe9-515eba2de059`.
- Same job and a local evidence-retaining rerun: `bash
  verification/secaction-numeric-boundary/reproduce.sh /tmp/t2683-final`
  completed all 23 fixtures. Rust raw results are byte-identical to retained
  `evidence/after`; native raw results are identical to `evidence/native` after
  normalizing only generated unique_id strings. Thus the bounded load and
  transaction comparison above remains valid on the repaired integration.
  Raw results/reference receipt archive:
  `f2ffdec2-09ed-43ad-95c2-80e685248072`.

No workspace-wide acceptance claim. This follow-up changes documentation only;
independent exact-head review remains pending. Relative to repaired main the
production delta still affects only safe statement parsing and load-time numeric
framing; no new, changed or indirectly affected unsafe/FFI object identified by
the author. This inventory is not safety clearance.
