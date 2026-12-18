# T2821: inherited block report request-input fault

## Provenance and classification

Current fetched main and assignment baseline were both
`a1da699659925445e127c30173bb6297bdc07b48`. The reported historical main is
`44ccd12406e7d321eedbd58e27714ca4a108b81d`. Authorized T2785 checkout was
`97dd4b9af1ed2920e15185c3864c1100f52be24f`; this is not the historical main.
Public report: https://github.com/ADD-SP/modsec/pull/1339#issuecomment-7831939354.
Original artifact `2ef9a987-63ea-4900-87b1-c5e6984e7bae` was retrieved and checked:
SHA256 `2f1af79d2132c0486f0e1f2ec5067764f1ab1b7d4677c317ae448d44a30acf55`.
Its complete extracted contents are preserved unchanged in `original/`.

**Verification fault, not a confirmed engine mismatch.** The report's native
hit.frame actually provides POST /ordinary, and miss.frame GET /ordinary.
Both .conf files are identical POST-matching rule sources. Its Rust command runs
`action_flow_probe` with those source paths only. The historical client's
`Request::with_uri(b"GET", b"/path1?key=value")` ignores native frames, so both
Rust runs actually used GET /path1?key=value. Historical source is retained in
`historical-action-flow-probe.rs` via `git show 44ccd124:crates/modsec/examples/action_flow_probe.rs`.
Default-GET current execution reproduces exactly the reported all-Continue/after
projection. This invalidates the reported positive pairing, not T2785's
intentional GET-only cases and not unrelated official-regression evidence.
Historical direct engine execution was not rerun; no claim of a historical
engine fix or proof that all old behavior was already correct is made.

## Design and scope

No engine or public library API changes. Preserve backward-compatible evidence
example defaults, add explicit `--method`/`--uri`, and always print effective
input so consumers cannot silently confuse rule operands with transaction data.
Unknown flags, missing values and no paths fail explicitly. Example tests check
old defaults, explicit inputs against the actual engine, and malformed options.
Permanent `default_action_groups::inherited_block_pair` uses unchanged original
source, checks all five stage outcomes and message ID/text/phase/decision/status,
and reuses one compiled ruleset POST/GET/GET/POST. Related controls distinguish
no-block, pass default, explicit deny and DetectionOnly. Existing error/loading
regressions remain unchanged. No new integration binary, dependencies or lock
changes. T2819/agent-6818 confirmed no concrete overlap: its PR1363 concerns
non-disruptive multiMatch/keyed-header message commits, not block/deny or adapters.

## Commands and raw results

From repository root:

```sh
python3 verification/gaps/evidence/T2821/reproduce.py
cargo test -p modsec --test default_action_groups inherited_block_pair --locked -- --nocapture
cargo test -p modsec --example action_flow_probe --locked
```

The retained local script compiles the unchanged T2785 public native client,
replays both original frames, compiles `reuse.cpp`, and runs the updated example
and existing framed replay adapter. It retains cases.json, rust.frames, complete
stdout/stderr, and asserts known-answer and fault controls. No official sources,
original frames, inputs or expectations are changed. Native public APIs only;
no instrumentation or external target traffic. `reuse.cpp` loads one immutable
ruleset and creates independent POST/GET/GET/POST transactions.

| Actual input | Native request_headers | Rust direct/example/framed | Message |
| --- | --- | --- | --- |
| POST /ordinary | return1, intervention418 | Deny418/rule28001 | phase1, paired block, disruptive |
| GET /ordinary | return1, no intervention | Continue | phase1, after, ordinary |
| POST then GET then GET then POST, one ruleset | same respective results | same direct results | no cross-transaction leakage |
| Original Rust command, default GET /path1?key=value twice | not a POST input | Continue twice | after twice |

All subsequent request-body/response-header/response-body/logging stages continue
in this measured source. `direct.log`, `reuse.native`, original-frame
`hit.current.native`/`miss.current.native`, `POST.rust`, `GET.rust`,
`default-get.rust`, `framed.rust`, and their stderr files are raw observations.
The framed adapter captures its existing public debug observation stream; the
script decodes it only to check retained rule identity. No debug-stream equality
is claimed. Native C++ returns are retained, not numerically equated to Rust
Outcome. Wrong-method projection is rejected as a POST positive; malformed
frame returns frame_error. An initial script assertion wrongly expected plain
message IDs in the adapter's status-only output; corrected to decode the
existing debug field and rerun successfully. This was an evidence-script check,
not a changed engine expectation. Native reuse stderr preserves existing warning
logs with nondeterministic transaction IDs; logs are not normalized or compared.

Environment/config versions are in environment.txt; installed public runtime
reports ModSecurity v3.0.17 (Linux), pkg-config3.0.17. Appendix A archive hash
matches. Comparing 483 archived src/header C++/header/lexer/parser source files
to `/opt/modsecurity-3.0.17` found no differences. Optional components/config are
those of installed Appendix A library (see existing T2785 environment record);
none of the optional XML/Geo/detector operators are used here. No production
linkage to reference implementation. Rust settings are inherited, not replaced.

## Engineering checks and exclusions

Source checks are tracked separately on PR and in job4865 (clean dedicated
checkout, locked dependencies, shared permitted build cache), pinned
`8fe9ae512f10eb2982ce8bc9fbcf41bd0b6dab93`. It runs affected all-target build,
default-action suite, §2.1 test, example tests, all-target Clippy with -D warnings,
and nightly fmt. Additional local warning-denied library compilation uses
`cargo rustc -p modsec --lib --locked -- -D warnings` without replacing inherited
linker settings. Include-ignored default suite is also run on this source.
Later evidence/docs-only commits do not change checked Rust source. No duplicate
workspace suite; impact is bounded to example inputs/tests/docs.

Scope excludes arbitrary actions, chains, other phases/operators, full audit/error
or debug equivalence, official/CRS completeness, randomized verification and
coverage percentages. Native reuse uses supplied200 response input (not host
status feedback); none of these rules reads response status. Existing ACT-001
and REG-ACTION-BLOCK-DEFAULT-001 are not closed. New structured gap
INHERITED-BLOCK-INPUT-PAIR-001 remains open pending independent confirmation.
No self-closure or full parity/safety proof.

## §6.2 and §6.4 inventory

No direct/transitive/build/dev dependency admission or upgrade; Cargo.lock is
unchanged. Reference ModSecurity is verification-only. No new license/source or
advisory review claim for unchanged dependencies.

Direct added/modified project unsafe fn/method, safe-internal-unsafe, unsafe impl,
Rust FFI wrapper, contract or native production code: **none**. Example option
parsing, Request borrowing, Engine invocation and tests are safe Rust. The C++
evidence client is not shipped or linked to production and uses the original
public C++ API with transaction/rules RAII and intervention allocation cleanup.

Indirect affected unsafe inventory: **none identified**. Existing
`modsec::detector::{is_sqli,is_xss}` and `modsec::geo::GeoDatabase` open/lookup/drop
and Send/Sync implementations are unchanged and not selected by these streq
fixtures. Existing regex PCRE2, XML, CPU-clock and native detector/Geo dependency
boundaries remain unchanged: no type, ownership, thread, lifetime, byte-buffer,
FFI-call or resource invariant changes. The example now accepts normal caller
method/URI strings through the same safe Request API; these were already legal
library inputs. This is the implementer's affected-scope assessment, not an
independent Safety conclusion. Escalate if independent review identifies a
concrete indirectly affected unsafe object.

### Completed engineering results

Job `job-0000000000004865`, raw `engineering.log`, artifact
`c5cd4502-f664-492b-b06c-ed022276b46a`: each separate build/test/Clippy/fmt step
returned0. Default suite71 passed/2 explicit pre-existing opt-in ignores;
§2.1 test1 passed; example tests2 passed. Those two opt-in defaults were then
included explicitly: `defaults-include-ignored.log` shows73 passed,0 ignored.
`warning-denied-build.log` records successful `cargo rustc --lib -- -D warnings`.
Raw local/direct checks were at the same Rust source as job revision8fe9ae5.
An intermediate test compilation used nonexistent RuleMessageDecision::Pass;
it was corrected to the existing Ordinary variant before source checkpoint,
then the strengthened status/decision tests passed. No assertion was dropped.
Final documentation/evidence checks: `git diff --check`, nightly fmt, JSON
parse and `python3 .../reproduce.py`; all successful. Pristine comparison can be
rerun with `python3 verification/gaps/evidence/T2821/pristine-check.py`.
