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
selectors on the assigned main. `full*.rules.conf` are the exact initial fixtures
used then (before adding argument-count markers). `values*.rules.conf` remove
only the two unsupported diagnostic count rules per phase to expose the separate
value discrepancy; `values.raw` preserves all nine cases, failures and actual
messages. The same public integration-test flow ran those fixtures, expecting
45 messages rather than the current 50; assertion failure was intentional. To
reproduce on the base, copy the current fixture/test sources into that checkout,
substitute the retained baseline rules, and run the command above. Assertions
about argument-count markers and total message count will additionally fail with
those historical fixture versions; the raw value discrepancy is unchanged.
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

Applicable clean locked build, workspace tests (including §2.1), nightly fmt and
affected all-target Clippy results will be appended after execution.
