# T-2786 — Remaining verification operators

## Design and scope

Baseline: `da3a5173b552570f4a17e6f3c827643c5d0917cb` (includes #1324).
Implementation tested: `20612c0374249a0f5a9be4da88c1a12fc9ada5a8`.
Implement fixed-operand, case-insensitive `verifySSN`, `verifyCPF`, `verifySVNR`
through the existing compiled-regex evaluation path. No public API changes.
Unlike verifyCC's full-subject offset search, these operators rebase the subject
at each byte suffix excluding the final one-byte suffix, construct native
searchAll candidate order (full matches plus groups, reversed), and capture only
the first verified candidate into TX.0. The next search starts at the last
participating group's end. Empty candidates terminate that suffix search.

SSN counts exactly nine ASCII digits, rejects all-equal/all-increasing sequences,
zero fields, area 666 and areas >=740. CPF uses the first eleven digits before
NUL and two weighted modulo-11 checks; SVNR uses the first ten digits before NUL
and its weighted checksum. Native SVNR's blacklist loop omits all-eight/all-nine
entries: both pass the checksum and are deliberately accepted. Formatting bytes
are ignored. Existing capture, negation, transformation and transaction isolation
apply; expanded operands do not replace the fixed compiled expression.

No new dependencies or lockfile changes (§6.2); no version-admission delta.
Production uses only the safe pcre2 crate and never libmodsecurity.

## Evidence and reproduction

All fixtures are fictional, locally constructed non-personal strings. No
lookups, services, traffic, official test modifications or instrumentation.
`native.cpp` uses only the installed unmodified v3.0.17 public API. It asserts
known-answer positive and negative controls and records raw load/URI/header return
values and interventions. Capture is observed through subsequent TX rules.
`native.stdout` and `native.stderr` are raw results; exit status was 0. Malformed
regexes were loaded only, never executed. `environment.txt` records allowlisted
metadata, exact reference version and release archive SHA-256.

```sh
c++ -std=c++17 verification/T2786/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T2786-native
/tmp/T2786-native > /tmp/T2786-native.stdout 2> /tmp/T2786-native.stderr
cargo test -p modsec --lib --test phase1 --locked
cargo test --workspace --locked
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

`affected.log`: affected library and phase1 tests passed (325 + 119 tests), at
the implementation revision above, with inherited Cargo settings. Boundary/error
coverage includes empty inputs/operands, malformed regex rejection, invalid
checksums, field restrictions, repeated values, capture selection, byte/NUL
component cases and transaction reuse. The NUL/non-UTF8 component tests are Rust
self-tests, not native compatibility claims.

Final implementation revision: `c5fedece583d375b8e41b1e7cbb9c443d1a7b369`.
- `cargo test -p modsec --lib --test phase1 --locked`: PASS (325 + 120),
  artifact `f25d13a9-74c5-4a37-b90a-014516500190`.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: PASS,
  artifact `09bd28b5-9b1b-4f32-9f9d-99478a568587`. Earlier Clippy failed
  on ambiguous NUL test literals; fixed with equivalent explicit hex escapes.
- clean=true container, no preheat/shared sccache, exact final implementation SHA,
  `cargo build -p modsec --locked --offline`: PASS, artifact
  `4557eeec-6f4b-4611-bf55-3b18d2f49726`. Initial build could not fetch missing
  cached crates; copied local Cargo registry cache/index (no build artifacts) and
  reran offline successfully. Git bundle transported the exact checkpoint.
- Earlier workspace tests, §2.1 example and nightly fmt passed on `20612c0` in
  job-0000000000004807. That job's aggregate success is misleading: its summary
  records clippy=101. Individual outputs, not aggregate exit, determine results.
- Updated checks in `job-0000000000004811` on final code SHA
  `c5fedece583d375b8e41b1e7cbb9c443d1a7b369`: all PASS.
  Commands: `cargo test --workspace --locked --offline`,
  `cargo run -p modsec --example three_transactions --locked --offline`,
  `cargo +nightly fmt --all -- --check`. Individual exit statuses are 0.
  Raw workspace artifact `c9d2a80c-9f64-4e10-99b4-fc9fd7972785`;
  example `0e4f25be-fd75-404a-9781-6bf1f4483054` reports GET Continue,
  POST Deny 403 / rule 1001, GET Continue; empty successful fmt artifact
  `b9103ab9-4c28-4fd8-b35f-36eb5e2fa5c5`; revision/status summary
  `ce4f3e1e-77ee-461b-9f0d-708340451fd8`.
  Subsequent commits change evidence only, so these code/configuration results
  are reused, not represented as new executions.

## Negated checksum capture regression

`negated.cpp` is a second public-API observation client; its raw stdout/stderr
are preserved. Reproduce with the same compiler command as native.cpp, replacing
native.cpp by negated.cpp. All 16 cases passed: each checksum operator, successful
or failed checksum, with capture present or absent. Input is trimmed; TX.0 starts
as `seed`. Subsequent TX rules distinguish capture (411), normal action execution
(412), and retained seed (413). Full rule sources are in the client.

On baseline `d22d2a9ce7a9375ea74fbce1f2781d7fb87a53da`, Rust returned 413
rather than native 411 for negated verifyCC on tiny synthetic `18` with capture.
`negated-before.log` records the permanent regression failure (test source added;
Clippy literal fix only, no functional production change). `negated-after.log`
records the passing repaired test. Run:
`cargo test -p modsec --test phase1 negated_checksums_publish --locked`.

Root cause: rule-level capture publication only occurred after successful rule
matching, and negated scalar regex dispatch discarded positive captures. Native
checksum evaluation writes TX.0 before rule negation. The common regex operand
boundary now publishes verified TX.0 when capture is active, before any target's
negation/chain decision; ordinary @rx policy is unchanged. No-match and absent
capture preserve previous slots. Permanent regression also checks TX.1 retention
and transaction isolation. All target/chain/multiMatch combinations are not
exhaustively compared and remain HELD; no complete shared-evaluator parity claim.

## §6.4 inventory

Direct project unsafe functions/methods/blocks/impls added or modified: **none**.
Indirect project-owned unsafe objects affected: **none identified**; detector
FFI (`detector::detect_sqli`, `detector::detect_xss`, native detector ABI) is not
called by verification operators and its inputs/contracts are unchanged.

External indirect FFI reachability: `Regex::{new_verification,new_verify_cc}` call
`pcre2::bytes::RegexBuilder::{build,jit_if_available}`;
`Regex::verification_capture` calls `capture_locations`, `captures_read_at` and
`CaptureLocations::{get,len}`. Existing `Regex::{is_match_raw,captures,with_pattern}`
route verification policy through these methods. External PCRE2 allocation,
compile/JIT, matching, offsets, clone/share and destruction remain owned by the
unchanged pcre2 dependency. New suffix/group iteration changes safe call patterns,
not raw pointers/contracts. No project unsafe Send/Sync impl exists on this path;
sharing derives from existing member types. Dedicated Safety applicability and
independent reports are for Driver/Merger to assess; ordinary checks do not
substitute for them. Other operators' unchanged FFI paths are outside this slice.

## Exclusions / remaining HELD scope

- Invalid-pattern admission repaired in the follow-up below. Execution of
  malformed native patterns was not attempted; its compatibility remains HELD.
- Native suffix searches with non-progressing lookbehind group offsets are
  outside this slice. Rust terminates on non-progress; compatibility is HELD.
- Alternate PCRE1 profiles, regex resource-error parity, full logs/offset messages,
  all rule/action/chain/target combinations and independent comparison: HELD.
- No claim of complete checksum-family or ModSecurity compatibility; no random
  count claimed. Coverage percentage and independent Safety evidence: HELD.

## Review follow-up: malformed-pattern admission

Code revision: `554305b906996bfeae460b543471973691c584d6`; previous head:
`de8115bd27bc4104eed2cbba701d492625105977`. Reviewer finding 1 confirmed.
Native SSN/CPF/SVNR constructors create Utils::Regex without validating compile
success, unlike verifyCC::init. Therefore these three operators now retain a
compiled expression **or its compilation error**, admitting malformed operands
generally. No substitute pattern or special rule/input branch is used. Ordinary
public Regex constructors, @rx and verifyCC still reject invalid compilation.
All safe matching entry points propagate the retained structured error if this
state is evaluated in Rust; this is a protective policy, NOT a measured native
execution result or compatibility claim.

Reproduction (local load only, no malformed native transaction):
```sh
g++ -std=c++17 verification/T2786/admission.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T2786-admission
/tmp/T2786-admission
cargo test -p modsec --lib --test phase1 --locked --offline
```
Raw 35 rules/results: admission.cpp, admission.stdout, admission.stderr.
Native v3.0.17 / PCRE2 10.46: exit 0. Four malformed patterns per operator
(`(`, `[`, `(?`, `*`), valid literal, absent and whitespace operands.
Native admits malformed patterns for the three new operators, rejects them for
CC/rx, and rejects missing operands for all five. Initial client assertion
incorrectly assumed rx admitted missing operands (exit 1); source review of raw
results corrected only this local client assumption, not any official fixture.
Permanent regression covers load acceptance, CC/rx rejection and Rust-only
structured execution errors on ordinary, empty and one-byte subjects.
Affected tests: 325 library +121 phase1 PASS; raw log is archived with the PR.
Clean=true container: initial offline build could not resolve json-event-parser;
copied only local Cargo registry package/index/source cache, not build artifacts,
then `cargo build -p modsec --locked --offline` PASS on exact code revision.
No network, preheat or shared sccache used in this clean build.

§6.2: no dependency/lockfile delta. §6.4 incremental inventory: Regex inner state
now retains Result; new private Regex::compiled reads/clones the safe dependency
error; all existing regex matching entry points go through it. No project unsafe
block/function/impl added or modified. Indirect external compile/JIT/error clone,
matching, clone/share and destruction paths are affected; dedicated Safety must
reassess their applicability at the published head. Project detector FFI remains
uncalled by this family; no change to its safety contracts. Dedicated independent
scope/results remain HELD, not replaced by these tests.
Workspace tests, §2.1, nightly fmt and affected all-target Clippy on this new code:
HELD until the follow-up job results. Native malformed execution, broad combinations
and all other exclusions above remain HELD; gap remains OPEN/partial.
