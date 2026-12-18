# Ordinary target-control token admission (T-2825)

## Design and scope

Rapid-iteration partial delivery, based on main
`805fc99e3aa21e535d4261e0041a30a066767040`; fixed production/test revision
`702f123602682ac2acfd206c50f8f1c4950405ef`.
Only `ctl:ruleRemoveTargetByTag` token admission changes. Both SecAction and
SecRule compilation use the same safe helper. Validate the entire scanner
alphabet before consuming the first two semicolon-delimited fields. Match
v3.0.17's getline split: retain interior empty fields, discard the final empty
field, ignore further fields. Names remain ASCII-case-insensitive. A missing
second field remains a structured load error; an empty interior second field
is accepted and has no effect on the ordinary scalar target in these fixtures.
An empty first field is accepted, but does not select the literal `fruit` tag.
A third field does not change the second-field target.

No selector filtering/runtime/API/grammar-generator/dependency change. Existing
logos/peg admission and ordinary transaction evaluation are reused. Public
#1350 owns ID filtering and collection/selector semantics; coordination confirmed
its helpers overlap but its residual token semantics remain excluded. This PR
is independent and does not import its branch. ID prefix/empty/extra-field
behavior is preserved as an **open residual**, not claimed fixed. Dynamic tags,
chained-tag ownership, collection member semantics, whitespace/quoting breadth,
regex targets, other controls, audit output and complete log metadata are out
of scope. ArgOrder, AuditWrite, CrsHostSemantics and load-time target-update
owners were contacted; no runtime edit overlap was identified.

## Participating measurements (not independent verification)

[`cases/`](cases/) preserves 38 unchanged inert local rule files, including
normal/error controls and originals. [`native.cpp`](native.cpp) and
[`public.rs`](public.rs) load identical bytes through public APIs, then process
GET / POST / GET transactions at `/fruit`. Rules pass and log synthetic fruit
markers, update TX, read it in a subsequent rule, and retain an unrelated sibling.
There is no traffic or official source/input/expectation modification or
instrumentation. [`commands.txt`](commands.txt) reproduces the measurements.
[`evidence.tar.gz`](evidence.tar.gz) contains baseline/fixed stdout, native stderr,
binary hashes, environment, source binding, summary and check logs.

Appendix A archive SHA-256 matches
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
pkg-config and runtime both report native 3.0.17. Environment capture includes
stable/nightly/compiler versions, native optional-component defines and inherited
Cargo configuration. No dependencies or official sources were modified.
Initial metadata lookup tried absent config paths; the retained environment was
subsequently completed from `/usr/local/cargo/config.toml` and native
`src/config.h`.

- 24 tag files: 14 successful executions and 10 rejected loads agree after the
  change on the compared observations. Before the change, 10 of those files
  were incorrectly rejected. Extra-field removal yields POST messages `[704]`;
  interior-empty/no-tag controls yield `[702,703,704]`, including the observable
  subsequent TX write/read effect. Each GET yields no messages.
- 14 ID files: 10 remain Rust load rejections versus native acceptance, including
  the ordinary ID form absent from baseline main; 4 agree on rejection. Native
  accepts a decimal numeric prefix, leading zeros, extra fields and interior
  empty targets. These results are explicitly not counted as fixed or passed.
- Normal and mixed-name tag forms are positive controls. Missing fields and an
  invalid character in an ignored extra field are error controls. The entire
  payload, not only consumed fields, is validated.
- Compared: acceptance/rejection, ordinary phase-1 completion/no intervention,
  retained message IDs/order and downstream TX effect. Error categories are
  compared as malformed-field/scanner admission, not exact text or location.
  Native raw diagnostics remain in the archive. No broad compatibility verdict,
  random-count claim, complete audit/log/capture equivalence or Gap closure.

Two old local assertions misclassified empty first fields and extra fields as
invalid. They were replaced with native-rejected missing-field forms; accepted
originals are now permanently exercised with actual-effect assertions in
`phase1::ctl_token_admission`, not silently dropped.

## Separate checks

At `702f123602682ac2acfd206c50f8f1c4950405ef` (later changes evidence/docs only):

| Check | Scope and result |
| --- | --- |
| Clean locked build | `cargo build -p modsec --locked`, passed in clean=true container `8e4b1b2d-a883-4cf9-97a6-32261dab806e`, no preheat/shared sccache; baseline plus exact production patch |
| Targeted self-tests | `cargo test -p modsec --test phase1 ctl_token_admission --locked`, 2 passed |
| Existing regression | `cargo test -p modsec --lib --test phase1 --locked`, 329 library + 125 phase1 passed |
| §2.1 example | `cargo run -p modsec --example three_transactions --locked`, GET Continue / POST 403 / GET Continue |
| Nightly format | `cargo +nightly fmt --all -- --check`, passed |
| All-target affected Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings`, passed |
| Partial coverage | `cargo llvm-cov -p modsec --lib --test phase1 --locked --summary-only`, line 67.54%, no exclusions; not a final-acceptance claim |

Check job `job-0000000000004872` records each separate exit status as zero.
No duplicate workspace test run. An initial new-test compile failed from a
`u32` expected slice against public `u64` rule IDs; corrected and the focused
suite rerun successfully before the full checks. Initial failure and successful
focused logs are retained. Build settings were inherited, not replaced.

## §6.2 direct and indirect dependency inventory

No runtime, transitive, build or dev dependency introduced/upgraded; Cargo.lock
unchanged. Existing parser, operator, transformation and FFI dependencies are
reused at locked versions. No dependency-age/source/license/advisory change to
admit. Native ModSecurity is verification-only and never linked to production.

## §6.4 direct and indirect affected inventory

Direct production object: private safe
`compile::ctl_remove_target_by_tag`; its existing two safe compile dispatch
call sites are unchanged. No added/modified unsafe function/method, safe function
containing unsafe, unsafe impl (including Send/Sync), FFI wrapper, caller
contract, resource lifecycle, ownership/lifetime or concurrency invariant.
Indirect paths: existing RemoveTargetByTag action construction, transaction-local
control state, selector evaluation and subsequent ordinary actions can now run
for additionally admitted forms. They use the same compiled target strings and
state path as already admitted inputs; no project-authored unsafe object's
preconditions/invariants change. Existing PCRE/transformation wrappers can be
called or omitted through that existing evaluation path, with unchanged input
representation, contracts and lifetimes. No affected §6.4 object identified;
independent review must confirm this inventory. No self-approval or merge.

Gap [CTL-TOKEN-ADMISSION-001](../gaps/CTL-TOKEN-ADMISSION-001.md) remains open
pending independent integrated verification and the stated residuals.
