# T2791: 243 measured original REG pairs

Participating-author evidence, not independent review, Safety, or acceptance.
Measured tool revision: `bf319accd993a3824c3943d7e07d502ef96e8221`.
Engine baseline: `18c88b7a2ca25d455ef21c3a206d0034df72f23b`; no production,
Rust client, native client, dependency, lockfile or expectation changes.

## Design and baseline

Extend #1332/T2774's 117 pairs, not replace their inputs. Preserve original
JSON number lexemes separately from parsed metadata: YAJL_GET_NUMBER passes
that lexical string to processURI. Both clients now receive that same token,
including decimal precision/exponent spelling, rather than a Python float
rendering or the old empty default. No numeric token means HELD, not guessed.
Legacy Rust-only execute.py admission remains unchanged.

Admit additional ordinary in-memory variables, quoted IDs, empty actions,
escaped operator text, TX dot targets, markers, rule removals, bounded body
limits and allowlisted transaction controls. No new operator/transform families,
includes, hooks, resources, persistence, file operators, multipart processing,
audit destinations, or traffic. This remains a conservative opt-in grammar,
not a general sandbox. Unrecognized effects stay HELD.

An exploratory run exposed native debug text containing non-UTF8 decoded query
bytes. The adapter's strict UTF8 decode incorrectly made an executed case a
harness fault. Fix: lossless surrogateescape transport and inverse encoding
before the unchanged byte-oriented PCRE2 matcher. Raw hexadecimal stdout is
preserved; no replacement characters, rewritten expectations or invented logs.
The new byte-subject known-answer control reproduces this adapter regression.

## Measured results

- **198 files / 780 original records preserved**, with unchanged case IDs,
  input, metadata, expected objects and source hashes (preservation.json).
- 79 selected functional files; **243 actual public-API paired attempts**,
  including every previous 117 and **126 additional originals**. Of these,
  13 were previously held for numeric version projection, eight for action
  admission, four for variable admission, and 101 were previously unselected.
- No process, framing or predicate faults in the final clean run.
- Native original case assertions: **243 passed**.
- Rust original case assertions: **20 passed / 45 failed / 178 HELD**.
- Explicit original predicates: native 439 passed / 8 not reached; Rust
  188 passed / 9 failed / 178 HELD / 72 not reached.
- Upstream-default predicates, separately: native 744 passed / 24 not reached;
  Rust 588 passed / 36 failed / 40 HELD / 104 not reached.
- 189 pairs load and complete both phase sequences. Phase interventions and
  final host status agree in 188; one actual status difference is native 200
  versus Rust 403. Ordinary message projections: 178 equal, five different,
  six HELD for disruptive-record classification.
- Eight pairs reject on both sides; 36 native-accepted rules are Rust-rejected.
  Ten native executions encounter Rust public host attachment TooLate errors.
- **537 originals are unexecuted and HELD**, not compatible: 455 unselected,
  45 multipart/file-effect exclusions, 24 action restrictions, ten rule
  restrictions and three resource conditions. Selection does not imply execution.

The original command exits **1** for real scored Rust assertion failures, not
an adapter fault. Both successful and failed native/Rust predicates retain
exact subjects and verdicts. Not-reached branches are not passes. Nonempty Rust
bounded debug/error predicates remain HELD: an incomplete public stream cannot
be made equivalent by removing assertions, synthesizing native text, or counting
a partial regex match as complete logging compatibility. No internal-only
assertion was established or waived. Full execution/compatibility is not claimed.

## Root causes and permanent counterexamples

`verification/gaps/REG-ORIGINAL-SLICE-002.json` indexes every measured engine
load mismatch, status/message difference, host boundary and parser diagnostic
investigation by original case ID; existing allow/block-default Gaps are reused.
Original raw rules/inputs/results are in results.jsonl in the archive.

- SecRule ctl:ruleEngine lacks dispatch (including DetectionOnly); its helper
  also only accepts DetectionOnly, not On/Off. Target-by-ID has no executable
  control branch. Keep these distinct from target-by-tag member filtering.
- Tag target removal compares entire selector text. A bare ARGS collection is
  not ARGS:pwd, so its excluded member still triggers Rust denial. This is the
  single original 200/403 difference, not a log-only assertion discrepancy.
- Five message/tag projections retain an extra terminal `%` in Rust after a
  macro; native consumes it. Ordinary method-macro minimization reproduces this.
  Expansion/parsing remediation remains open; no native instrumentation used.
- AUTH_TYPE, REMOTE_USER, OUTBOUND_DATA_ERROR and URLENCODED_ERROR have distinct
  missing compile capability records. SecAction status/block and the measured
  SecRule multiMatch combination are likewise separately indexed.
- Ten early-intervention transactions cannot perform the original subsequent
  Rust host attachments. Inputs must not be attached early to hide this public
  API/host contract boundary. These remain incomplete, not completed mismatches.
- Eight original parser-error regex failures occur despite equal load rejection;
  semantic rejection-reason equivalence remains individually unadjudicated.

Four ordinary minimized inputs in minimized.json were actually rerun against
both public APIs in the clean container. Their raw frames/results are in
minimized-results.jsonl inside the archive, separate from the 243 original count.
These remain open regressions for independent retest; no self-test Gap closure.

## Reproduction and provenance

`paired-evidence.tar.gz` SHA-256:
`309adabdbb069e6e64196f20a8e72a63804b21e87b394575890f6826cb27e0ef`.
It contains all 780 source-bound results, selected original bytes, exact frames,
raw outputs, predicate subjects, source-only clients, selection, minimized
inputs/results, manifest and checks. Binaries are omitted; rebuild from source.
results.jsonl SHA-256: `a6ed172862b039bf843a94ad3753673e2ce8c28bf6b2a276b96bf1f5cd63aa05`.
The manifest pins compiler/platform, source archive, pristine runtime whoAmI,
native linkage, executable/source hashes, lockfile and allowlisted environment.
No native instrumentation or external traffic. Source archive and original
expectations unchanged. Nondeterministic native transaction IDs are retained raw;
no debug-stream equality or full log normalization is claimed.

```sh
git checkout bf319accd993a3824c3943d7e07d502ef96e8221
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection verification/modsecurity-regression/local-functional-files.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2791-rerun
# Expected exit 1; inspect results, not just the exit code.
```

For minimized cases, copy minimized.json alone to a new temporary directory and
use it as root with `--execute-file minimized.json` instead of `--selection`.
They are synthetic counterexamples, never official-original count or expectations.

## Checks / exclusions / engineering inventory

Clean scratch `1b07eac4-0233-473c-9394-5984a576b177`, clean=true,
preheated_from=null. Exact bf319acc source was transferred, then its Git commit
imported before final execution; initial patch transfer omitted binary history,
failed before build, and was replaced by a full binary patch. Build/test source
bytes were identical to bf319acc. Inherited Cargo flags and target retained.

| Check | Command/configuration | Result |
|---|---|---|
| clean locked build | `cargo build -p modsec-reference-regression-replay --locked` | passed |
| Rust affected regression | `cargo test -p modsec-reference-regression-replay --locked` | 7 passed |
| Python REG normal/boundary/error + known/wrong-answer controls | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | 39 passed |
| Legacy reference adapter | `python3 -m unittest discover -s verification/reference-regression -p test_rust_batch.py` | 57 passed |
| §2.1 | `cargo run -p modsec --example three_transactions --locked` | GET Continue / POST 403 / GET Continue |
| formatting | `cargo +nightly fmt --all -- --check` | passed |
| affected all-target Clippy | `cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | passed |
| native client | manifest's g++ command, `-Wall -Wextra -Werror`, new binary per paired run | passed |
| original REG paired run | command above, exact bf319acc source | 243 attempts; exit 1 from scored differences |

Checks are separate; logs/tool versions are in checks/. Production source was
not changed, so no workspace-wide engine or random-count claim is made. Coverage
percentages are not measured or represented as final acceptance.

§6.2: no new/upgraded direct, transitive, build or dev dependency; lockfile
unchanged. Installed pristine libmodsecurity is verification-only, not production.

§6.4 complete direct/indirect inventory: no Rust or C++ client changes in this
PR. Added/modified unsafe fn/method: none; safe entry point containing unsafe:
none; unsafe impl (including Send/Sync): none; project FFI wrapper/contract,
resource lifecycle or concurrency invariant changed: none. Python staging,
admission, byte transport and test/data changes call the unchanged public clients;
no project-authored unsafe or FFI object's implementation/contract/invariant is
indirectly changed. Existing engine FFI dependencies and wrappers are unchanged.
No affected object requiring a dedicated Safety or second FFI review identified.
