# Ordinary in-memory action diagnostics (T-2482)

Author comparison, not independent verification. Baseline:
`6fb0fd28dc78ca1c6f2b098913a84cd269dc5297` (the actual assigned checkout).
Only synthetic passive standalone SecAction/SecRule declarations, no requests,
files, Includes, external traffic, instrumentation, or official test inputs.
The label `fruit-label` is passed literally to both public loading APIs.

## Results and design

- Complete invalid `id:pear`: both reject the ID. Native reports
  `Expecting an action, got: id:pear,...`; Rust reports `invalid id`.
  This is **not** a semantic mismatch: the native scanner only recognizes
  numeric ID tokens (`src/parser/seclang-scanner.ll:110`). Both retain
  the caller's label and line. Native's end-of-token column and wording
  differ incidentally and are not compatibility targets.
- Missing `phase:` / `status:` before a comma: both reject that action.
  Native names the failing suffix; Rust previously discarded the PEG cause
  and displayed only `invalid action list`. This diagnostic-information
  gap is improved: Rust now names the incomplete action, retains the
  payload-byte offset, exposes `LoadError::action_list_cause()`, and
  chains its typed `action_list::ParseError` through `Error::source()`.
  It does not claim native column equality.
- Invalid ID conversions now retain `ParseIntError` via
  `rule_id_cause()` and `Error::source()`, without changing ID display.
  Outer errors remain `SourceError::RuleAt { path: "fruit-label", source }`,
  inner classification remains `LoadErrorKind::Syntax`.
- Valid complete pass/log controls still load. The diagnostic PEG rule is
  used only after rejection; accepted syntax and actions are unchanged.
  Existing terminal-message/tag recovery is preserved.

## Explicit residuals / next actionable gaps

Mixed `id:pear,phase:,pass,log` and
`id:pear,phase:1,pass,log,msg:` are rejected by both, but native's primary
cause is the initial invalid ID; Rust's whole-list parser rejects the later
missing value before ID compilation. **Not merely wording; not fixed here.**
Do not infer the native primary cause from Rust's later payload offset.

The reduced `id:71001,phase:1,pass,log,msg:` is accepted by native and
rejected by Rust. This is a distinct syntax-acceptance gap. Before changing
it, inspect native retained message bytes via public metadata; this report
does not claim empty-message execution behavior. Raw cases remain permanent
in both clients and the §5.5 record, not counted as passing compatibility.

## Reproduction

```sh
pkg-config --modversion modsecurity
pkg-config --variable=prefix modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ verification/ordinary-load-diagnostics/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2482-native
/tmp/t2482-native
cargo run --locked -p modsec --example t2482_load
cargo test --locked -p modsec --test rule_origin ordinary_action_diagnostics
cargo test --locked -p modsec --test rule_origin --test phase1
```

Installed pkg-config: 3.0.17, prefix /usr/local; public runtime:
`ModSecurity v3.0.17 (Linux)`. Release archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Only unmodified installed library and released scanner source were used.
Rust: 1.100.1 (20ddd0171 2026-11-25); nightly rustfmt:
1.12.0-nightly (cb1dc3302d 2026-12-11).
Inherited Linux GNU Cargo flags: `-D warnings`. No dependencies changed.

`native.out` and `rust-after.out` contain all 14 corresponding input rows,
unmodified typed/display output, without normalization. `rust-before.out`
retains the initial four SecAction observations before implementation.
The expanded clients additionally cover SecRule, missing status, and isolated
empty msg / mixed ID+phase cases; no expanded pre-fix Rust run is claimed.

Tests are grouped into the existing rule_origin target. Normal controls,
source labels, physical line 2, payload offsets, typed cause downcasts,
malformed boundaries and quoted commas have meaningful assertions.
The phase1 target includes the §2.1 GET/POST/GET isolation regression.

§6.4 inventory: no direct or indirectly affected project-owned unsafe/FFI
object. Changes are diagnostic-only safe PEG/string/error paths; no compiled
rule, transaction, dependency, trait-safety or FFI invariant changes.
No full compatibility, random coverage, official suites, transaction/log
comparison or independent confirmation is claimed.
