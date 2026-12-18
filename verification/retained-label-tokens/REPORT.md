# T-2807: retained label token boundaries

Author evidence only; not independent review, Safety or acceptance.
Baseline checkout verified: `44ccd12406e7d321eedbd58e27714ca4a108b81d`.
Measured implementation: `becd07eede0264e794eb24e68c25dc729c3eb5ac`.
Original Gap: `REG-MACRO-TERMINAL-PERCENT-001` in
`verification/gaps/REG-ORIGINAL-SLICE-002.json`; remains **open**.

## Design and scope

Read pristine scanner rules (`EXPECTING_ACTION_PREDICATE_VARIABLE`) and
`run_time_string` grammar after reproducing the public discrepancy. `}%` is
consumed by the variable-state scanner; `}%{` returns the percent to the scanner
for the next macro. Native RunTimeString evaluation simply joins literal and
variable elements. This is tokenization, not an action log escaping operation.
Odd-backslash free-text escapes require a preceding non-backslash text byte;
a leading backslash does not provide that context. Literal bytes remain intact.
No native instrumentation, patches or hooks were used.

Add a private byte-token iterator shared by retained-label admission and
execution. At runtime literal tokens are copied and macro tokens are delegated
to existing message/global/logdata resolution. The logdata resolver retains its
special RULE/member and matched-context behavior. Variable results are appended,
not reinterpreted as label templates by the new layer. Raw compiled templates
remain unchanged for the public `rule_label` API. Direct rules, SecAction,
defaults and action updates use the boundaries. Empty literals continue rejecting;
empty runtime values remain present. Tag ordering and other rule metadata remain
unchanged. No parser-generator replacement, public API or trait change.

Excluded: operator/setvar syntax or public TransactionState expansion semantics,
ruleEngine, ctl target filtering, audit/debug completeness, general variable
coverage and unrelated existing default-action diagnostics. Design peers for
Modes, TargetFilter and #1345 were contacted; no concrete code overlap identified.

## Measurements

`evidence/before.json` retains 12 baseline probes, raw stdout/stderr as hex.
`after.json` retains 13 probes (adds escaped unknown-family literal). All probes
use identical rule bytes for both public APIs and inert local POST/GET requests.
All ten valid post-fix probes load and expose the same message/logdata/tag
payloads; all three invalid probes reject on both sides. Return codes differ
for load rejection (native 2, Rust client 1); these client exit codes are not
claimed to be the engine error API. Native logs and Rust original streams remain
raw; transaction IDs are not compared or normalized. Fresh GET has no matching
message. Cases include terminal/suffix percent, adjacent macros, empty macro
values, ordinary literals, leading/odd/even escapes and escaped unknown family.
Separate `error-controls.json` preserves native rejection of malformed logdata
and revision macros; two older Rust tests incorrectly deferred these to execution.
Their existing entry points are retained, with stronger load-error assertions.
Numeric metadata is tested with quoted values to avoid unrelated native greedy
unquoted-number behavior already modeled by the engine.

Unmodified original files `action-msg.json`, `action-tag.json`, and
`config-secdefaultaction.json` were run with the existing paired adapter:
10 actual pairs; native original assertions 10 passed; Rust 7 HELD / 3 failed
(the latter are existing rejection-diagnostic predicates, not successful loads).
Seven pairs complete both sequences and agree on ordinary phase/rule/payload
projection, host status and interventions, including all five Gap originals.
Three pairs agree on load rejection only. One additional original is HELD by
adapter action restrictions. The other 769 originals are unselected and HELD,
not executed. No full compatibility claim: Rust debug/error predicates remain
HELD, and complete audit/error/debug streams and disruptive-message classification
are not compared. Raw original inputs, expectations, frames, outputs and predicate
subjects are retained in `evidence/originals.tar.gz`. No expectations were changed.
The paired command exits 1 for those scored diagnostic failures.

## Reproduction and environment

Use the Appendix A image. `evidence/originals-manifest.json` pins archive hash,
source/client hashes, command, native build/linkage, native runtime version,
compiler/platform, allowlisted environment and Cargo.lock. Native pkg-config is
3.0.17; pristine source archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Installed native library is verification-only. No external traffic. Native client
is unchanged from the baseline ordinary-labels client, copied into evidence for
reproduction. Rust source remains the unchanged workspace client at
`verification/reference-regression/ordinary-labels/src/main.rs`.

```sh
cargo build -p ordinary-labels-rust -p modsec-reference-regression-replay --locked
# Work in a temporary copy of evidence, so committed evidence is not overwritten.
cp -r verification/retained-label-tokens/evidence /tmp/T2807-reproduce
g++ -std=c++17 -Wall -Wextra -Werror /tmp/T2807-reproduce/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/T2807-reproduce/native
python3 /tmp/T2807-reproduce/reproduce.py
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute-file action-msg.json --execute-file action-tag.json \
  --execute-file config-secdefaultaction.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2807-originals
# Expected paired exit 1: inspect original results and limitations above.
```

## Checks

| Check | Command | Result on measured implementation |
|---|---|---|
| clean locked affected build | `cargo build -p modsec --locked` | passed |
| affected tests | `cargo test -p modsec --test message_logging --locked` | 286 passed, none ignored |
| §2.1 existing example | `cargo run -p modsec --example three_transactions --locked` | GET Continue / POST 403 / GET Continue |
| nightly formatting | `cargo +nightly fmt --all -- --check` | passed |
| affected all-target Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | passed |
| workspace regressions | `cargo test --workspace --locked` | queued separately; not yet claimed |

Clean container `fe17d641-c432-4cc5-9d58-ef1a336f9d90`, clean=true,
preheated_from=null; fetched a focused Git bundle and checked out the exact
measured implementation before building. Inherited Cargo settings were retained;
no target removal or RUSTFLAGS override. Logs are in evidence. Final coverage
thresholds and random counts are not claimed; rapid phase §2.2 has not been met.

## §6.2 dependency inventory

No direct, transitive, build or dev dependencies added/upgraded; Cargo.toml and
Cargo.lock unchanged. No dependency admission/age/license/source changes.
Installed libmodsecurity remains verification-only, not linked by production.

## §6.4 complete direct and indirect inventory

Added/modified unsafe fn or method: none. Added/modified safe entry point containing
unsafe: none. Added/modified unsafe impl (including Send/Sync/generic impl): none.
Project FFI wrapper or contract, resource lifecycle, ownership or concurrency
invariant changed: none. The new private iterator and expansion layer use safe
slices and Vec; they call existing safe variable-resolution APIs with the same
macro references, retaining existing context/lifetimes. Compiler admission,
TransactionState message/global/logdata entry points and their callers are the
indirectly affected safe-Rust scope; no project-authored unsafe/FFI object's
implementation, contract or invariant is changed. Operator regex/transform,
libinjection, libxml2, time/geo FFI and collection storage implementations remain
unchanged. No dedicated Safety or second FFI review object identified. This is
an impact inventory, not a safety proof or independent Safety conclusion.
