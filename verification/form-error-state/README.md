# General form request-body error projection (T-2766)

Fresh implementation from main `58df8578be9d04e5203055ee8bf0db462bc88a54`.
No earlier task checkout, history, export, cache files or environment/log artifacts
were consulted or imported. Ordinary local fruit inputs only; no network traffic,
hooks, instrumentation or modifications to the reference implementation.

## Design and observations

A successful URL-encoded extraction in unchanged ModSecurity 3.0.17 leaves
REQBODY_ERROR and REQBODY_PROCESSOR_ERROR present-empty, including at and beyond
the combined query/body argument cap. Rust unconditionally published false (`0`)
for the general error before and after processing. Preserve its unassigned state
for forms, but publish explicit true on genuine policy/parser failure. The public
boolean getter remains false for an unassigned status; direct variables, retained
macros, messages and TX assignments now agree on the empty value.

Both diagnostic scalars are present-empty when no diagnostic was assigned. Rust
previously omitted the processor diagnostic value, preventing a matching rule
(and its TX action) from running. Make that resolver projection consistent with
native, and admit counts for both diagnostic scalars through the existing generic
count path. No processor-copy macro resolution changes are included.

Nine exact fixture bodies share URI `/fruit?apple=query` and SecArgumentsLimit 3:
ordinary/exact/overflow/empty form, exact/overflow no-files size (9 bytes), explicit
JSON exact/overflow, and text/plain. All five phases compare direct scalar values,
counts, matching-rule messages, TX actions (copied via MATCHED_VAR), general error
macro, argument counts and host outcomes. Rulesets are reused across Rust
transactions. Native callback and retained messages are checked for equality.
Native host phase calls return 1 without intervention; Rust returns Continue.
Each case produces 50 messages. The normal form error and processor error remain
empty; no-files overflow publishes general error 1 and the measured size diagnostic
without fabricating processor error. JSON exact and plain publish both zeros.
JSON argument overflow publishes both ones.

**Held, not passed:** JSON overflow diagnostics and resulting diagnostic TX
message values (12 messages) remain different and are printed individually by the
comparison. Statuses, counts and argument bounds in that control were executed.
Processor-specific macro copies are excluded for a separate task (not executed or
claimed compatible). Malformed JSON, XML, multipart, malformed form, large form
resource guards, official full suites and random campaigns are not covered here.
The phase transition in §2.2 has not been met; these are rapid-iteration self-tests,
not an independent compatibility conclusion or closure of the parent gap.

## Evidence and reproduction

`evidence/environment.txt` contains only an explicit allowlist: source SHA,
compiler/tool versions and host target, rustfmt version, C++ version,
pkg-config ModSecurity version and compile/link arguments, OS/kernel/architecture,
and official tarball digest. No process environment enumeration was performed.
Inherited Cargo configuration is used unchanged. Cargo.lock and dependencies are
unchanged. Reference runtime reports v3.0.17 from `/usr/local`.

From repository root, in the authorized offline image:

```sh
verification/form-error-state/run-native.sh /tmp/form-native
cargo test --locked -p modsec --test request_body_contracts form_error_state -- --nocapture > /tmp/form-rust.raw 2>&1
python3 verification/form-error-state/compare.py /tmp/form-native /tmp/form-rust.raw
```

The comparison runs its own known-answer controls first, checks complete case and
message counts, then compares exact messages; newline and carriage-return bytes
are escaped by both public clients. There is no timestamp/ID normalization:
clients select only rule message text (all fixture data), retaining order and
phase markers. No full callback formatting or secret-bearing environment is saved.
`native.cpp`, the integration test, rule files and body files are public client
sources and exact inputs. `evidence/native/`, `rust.raw`, and `compare.raw` preserve
fresh results. Reference stderr files are empty.

Baseline `evidence/baseline/load.raw` records rejection of diagnostic count
selectors on the assigned main. `full*.rules.conf` retain the complete current
fixture inputs. `values*.rules.conf` remove only the two unsupported diagnostic
count rules per phase to expose the separate value discrepancy; `values.raw`
preserves all nine cases, failures and actual messages. Both baseline runs used
the exact current public integration test; failures are expected (exit 101).
These were freshly repeated in the clean scratch container after restoring only
three production source files from its assigned base HEAD. To reproduce on the
base, copy the fixture directory and public integration-test module into that
checkout and enroll the module in request_body_contracts.rs. Run once with the
full rules, then substitute values.rules.conf and values-size.rules.conf as the
respective rules.conf and size.rules.conf and repeat. The reduced run intentionally
also fails the diagnostic count/total-message assertions, but executes all nine
cases and preserves the empty-vs-zero discrepancy.
Initial client compile corrections were adding the RuleMessage include and
qualifying ModSecurityIntervention; they preceded all successful native runs.

## Safety and dependency inventory

No dependency, lockfile, build script, FFI signature, unsafe function/block/impl,
threading, borrowing, native allocation or resource lifecycle is changed.
`compile.rs` admits two scalar names to its existing count resolver;
`variables.rs` returns an existing borrowed empty-byte Value representation;
`Transaction::process_request_body_evaluate` preserves an Option<bool> in safe
TransactionState for successful forms. These changes do not change contracts or
invariants of existing PCRE2, libxml2, libinjection or persistence wrappers. The
form parser, state setter and affected source files contain no unsafe/FFI code.
No affected §6.4 object was identified; independent review must confirm this
inventory. The C++ client is reference-only, never linked into the engine.

## Applicable checks

Source checkpoint `7523bf63143f19d77eeab56135b51d1770e237a8`, tree
`5cc992182b4fdbdca005c91aa3da7ffa25dbdd2b`:

- `cargo test --workspace --locked`: exit 0, 2,396 passed, 0 failed,
  15 pre-existing ignored (**held/not run**, not counted as passes). This includes
  `form_error_state::form_error_values_remain_unset_without_processor_assignment`
  and `section_2_1_get_post_get_ruleset_is_transaction_local`, both confirmed run.
- `cargo +nightly fmt --all -- --check`: exit 0.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: exit 0.
- Job `job-0000000000004784`, locked normal inherited Cargo settings. Raw artifacts:
  workspace `6186ba44-3f26-4504-a983-5596f3191228`, fmt
  `abe16e2c-7bc6-40b4-b99c-13a0223877b3`, Clippy
  `92d3b672-1735-44fe-83b9-0a72a9a434cb`.
- `cargo build --workspace --locked`: exit 0 in a new `clean=true` container,
  with no preheat/shared sccache. That container starts at the assigned base;
  this task's newly generated source-only diff was applied with `git apply --index`
  and `git write-tree` matched the exact source checkpoint tree above before
  building. Raw artifact `066d1678-0d6d-414d-9e2a-1e720dac6839` (SHA-256
  `7cd5d8545a816d4fd73d15ec5de04f1e6fd42154d8c46a39265fcf58b6f69653`).
  No Cargo settings or flags were replaced. The scratch HEAD itself remained the
  base; tree equality, not a synthetic commit SHA, binds the build to this task.
- Local focused public test and comparison: exit 0; 438 messages exactly equal,
  12 JSON diagnostic messages explicitly held/different. Comparison self-tests:
  two passed (byte sensitivity and narrow hold selection).

`native-dependencies.txt` records allowlisted native library SONAME dependencies
and the library digest; these are available components, not claims to test them.
No official component self-test suite was run in this bounded task (**held**).
Subsequent evidence/comment-only changes do not alter the checked Rust behavior,
public client sources or complete rule/body inputs. See PR for final exact head.

## Cumulative-main verification (merger request)

Merged fresh main `41cff9b5cf085e21558c2c60fd06121aecac5431` without conflicts;
source candidate `010b37a8eae338051068656efd45c25a3a2a625a`, tree
`d73d6955152b4536f8c53e8fecb1c7e11d86698f`. This includes the nearby JSON argument
projection and transaction-local processor-copy changes from main. No additional
production changes were needed. The existing safe state/resolver change composes
with them; dependency and unsafe inventory of this PR remains unchanged.

Repeated the exact three reproduction commands above (output prefix
`/tmp/form-cumulative-native` and Rust output `/tmp/form-cumulative.raw`). Fresh
native results, Rust results and comparator output are in `evidence/cumulative/`.
All commands exited 0: 438 exact messages, 12 JSON diagnostic observations still
explicitly HELD. Comparator known-answer controls passed. Processor-specific
macro copies remain outside this fixture's coverage, not claimed compatible.
No environment enumeration or additional environment capture was performed.

Job `job-0000000000004799` at that source candidate repeated:

- `cargo test --workspace --locked`: 2,407 passed, 0 failed, 15 ignored/HELD;
  the new form regression and exact section 2.1 GET/POST/GET regression ran.
  Raw artifact `42b033d2-6332-499b-814c-208fdd551d29`.
- `cargo +nightly fmt --all -- --check`: exit 0;
  artifact `e9303daa-f819-456a-86f7-67fd8f0d0ca1`.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: exit 0;
  artifact `c6b27368-bac4-49cd-ad25-0092b23e5954`.

Fresh `clean=true` scratch (no preheat/shared sccache) repeated
`cargo build --workspace --locked`: exit 0. Scratch began at the assigned PR
revision `2a32418e9dea597d5d2f5704621083ed50c5a3ad`; applied the current-main merge
diff with `git apply --index /tmp/cumulative-main.patch`, then checked
`git write-tree` equals the source candidate tree above before building.
Build artifact `a98d3435-2766-40bd-98c7-e984c8159746`, SHA-256
`11ea478169135ca81cf9d8a95dbd9b71ffb69b767893b00c7c3c270fd2a6087e`.
Inherited Cargo settings remained unchanged. This final evidence-only addition
does not change checked Rust sources, rules, bodies or clients. Independent review
of the cumulative head remains required; all earlier exclusions remain HELD and
the parent gap is not closed.
