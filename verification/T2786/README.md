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

Full workspace, §2.1 example, nightly fmt and all-target Clippy are separately
queued in `job-0000000000004807` on that exact SHA: **HELD pending results**.
A separate clean=true container checks the exact implementation SHA with
`cargo build -p modsec --locked`, no preheat/shared sccache: **HELD pending result**.
These statuses must not be read as passed.

## §6.4 inventory

Direct project unsafe functions/methods/blocks/impls added or modified: **none**.
Indirect project-owned unsafe objects affected: **none identified**; detector
FFI (`detector::detect_sqli`, `detector::detect_xss`, native detector ABI) is not
called by verification operators and its inputs/contracts are unchanged.

External indirect FFI reachability: `Regex::new_verification` calls existing
`Regex::new_verify_cc` -> `pcre2::bytes::RegexBuilder::{build,jit_if_available}`;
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

- Native admits invalid regex `(` for all three operators; Rust rejects it with
  a structured load error. This admission difference remains OPEN. Execution of
  malformed native patterns was not attempted, and no outcome is invented.
- Native suffix searches with non-progressing lookbehind group offsets are
  outside this slice. Rust terminates on non-progress; compatibility is HELD.
- Alternate PCRE1 profiles, regex resource-error parity, full logs/offset messages,
  all rule/action/chain/target combinations and independent comparison: HELD.
- No claim of complete checksum-family or ModSecurity compatibility; no random
  count claimed. Coverage percentage and independent Safety evidence: HELD.
