# T-2656 author comparison

Status: implemented; independent verification pending. Base:
`ce2ace480e65aad1dc8fee13a05b2c7f72cf98b9`; code/test checkpoint:
`ea33226baf342c0351ebef746fffc6605c8eeb71`. These are author observations,
not independent compatibility or safety clearance.

## Scope and result

Ten local synthetic configurations, each reused for POST/GET/POST independent
transactions, agree with unmodified native v3.0.17 on load acceptance, phase
continuation/no intervention, ordered callbacks and retained rule IDs/message/data.
The two original configurations under ../tx-pattern-order/plural/ also agree
using their retained native evidence and fresh post-fix Rust output.
No external traffic, malformed HTTP, detector tests or native instrumentation.

The plural macro copies the first selected name; the singular macro still copies
the last successful candidate. Reversal changes the winner; duplicate updates do
not; spelling is retained; uppercase patterns match bare keys case-insensitively;
qualified-name and empty selections produce no action effects. Whole-TX and keyed
controls and an operator-filtered first candidate are included. Raw native outputs
are alongside inputs; rust.out includes all twelve configurations; comparison.out
lists the observed agreements. Normalize Rust's optional absent logdata (`None`)
to native's empty string only. Ignore language-specific wrapper syntax, not message
bytes or event order. Native status=0 with intervention=false means no intervention,
not an HTTP status emitted by the host. Compare Rust Continue accordingly.

## Reproduction and environment

From repository root, in the supplied isolated image:

```sh
pkg-config --modversion modsecurity
g++ verification/tx-pattern-order/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2656-native
for f in verification/plural-action-copy/*.conf; do
  /tmp/t2656-native text "$f" > "${f%.conf}.native.out"
done
cargo run -p modsec --locked --example tx_pattern_order -- verification/plural-action-copy/*.conf verification/tx-pattern-order/plural/*.conf
cargo test -p modsec --locked --test message_logging matched_vars_names_message
cargo test -p modsec --locked --test label_semantics tx_
cargo test -p modsec --locked --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

Observed rustc/cargo 1.100.1, nightly rustfmt 1.12.0 (2026-12-11),
x86_64 Linux GNU; inherited target flags include -D warnings; Cargo.lock unchanged.
Native pkg-config/runtime both report 3.0.17; official archive SHA-256:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
The original ordinary native controls are also preserved in artifact
e1226bf6-9416-4f36-b341-94dd927cefaa.

Focused results: 5 message tests, 65 TX label tests, and 1 section-2.1 test pass;
fmt and Clippy pass. No workspace-wide tests run.
A genuinely clean `create_container(clean=true)` build, without preheating or
shared sccache, ran `cargo build -p modsec --locked`: passed.
The container checks out base, so the two changed Rust files were copied byte-for-byte
from the checkpoint before building; hashes and full compilation/environment log:
artifact b7fc6aa3-f905-4cca-80b5-cf98c2fc32ac.
evaluate.rs SHA-256: 7f0c2ddfb95119318e04bcf887a29a120ada392f88e533e6edb8e5ea34988917;
test SHA-256: acc806f19d054a5077612b5fcbc07b8d6ca338bfa65fb9f7390474243e9ea4b3.

Extra affected-target execution `cargo test -p modsec --locked --test message_logging`
had 250 passes and one pre-existing failure:
debug_log_level::invalid_or_out_of_scope_debug_levels_are_rejected,
debug_log_level.rs:96, accepted "13". Restoring both source files to untouched base
in the scratch container and running that exact filtered test reproduced exit 101.
Baseline evidence: artifact 4179d66c-d500-4e02-82e3-9a02507c9ac3.
No assertion is weakened and unrelated debug-level loading is not changed.

## Section 6.4 inventory and reachability facts

- Modified safe object: modsec::evaluate::request_headers, ordinary positive
  single-pattern/whole TX action scheduling. It retains an already-owned
  Option<(Vec<u8>, Vec<u8>) rather than clearing it. No new unsafe object.
- Indirect safe objects: modsec::evaluate::apply_assignment;
  modsec::state::TransactionState::{set_plural_matched,
  expand_bytes_with_context_inner_and_plural_fallback}; existing macro expansion
  now reads that projection rather than the singular fallback. No signature,
  ownership, lifetime, trait implementation or dependency changes.
- Project unsafe remains in modsec::detector::{detect_sqli,detect_xss}, which call
  the existing C bridges. Those functions, contracts and dispatch are untouched.
  This projection/assignment path does not itself call them. A later arbitrary
  rule may consume corrected TX bytes through an operator, including those
  detectors; that downstream dataflow is reachable, not independently tested here.
  PCRE2 is accessed through the existing safe dependency API, unchanged.
- No unsafe fn/impl/block, raw-pointer ownership, FFI wrapper or caller obligation
  added or modified. These facts are an implementation inventory, not a safety
  verdict; independent scope assessment/evidence remains the reviewers' and
  Driver's responsibility. No broad compatibility or Gap closure claim.

## Refreshed main validation

Merged current main ef6e9b41b427c1f2c9091473ac29f71cad4be730 cleanly at
36deb0bccfef384018bedfbaf4b6df2beb8d3671. Main independently corrected the debug
level assertion noted above; no T-2656 debug fix was made. At the merged revision:
all 254 message_logging tests, 65 TX label controls and the section-2.1 test pass;
fmt and Clippy pass; replaying the twelve paired cases produces byte-identical
Rust/comparison output. A second clean=true container fetched a local Git bundle,
checked out that exact merged SHA with clean status, and built the locked affected
crate without preheating/shared sccache. Full log:
artifact 61b38652-2a9d-4fe4-a880-1862b3a0f7a3.
The subsequent documentation-only update does not change tested sources.

## Actual merge-conflict resolution (2026-12-18)

After GitHub rejected the approved prior head with an actual merge conflict,
merged main c55a45ed62fbd589c927dbda9f6dbe2d0707fcea at
c10db92cd38697645c25cbc6f842dc5bb22588ed. The sole conflict was adjacent new
tests in matched_vars_names_message.rs: preserved both the plural TX ordering
regression and main's original-query-pattern/message-target regressions as
separate tests. Production auto-merge preserves both projection conditions.
Against this main, the production PR diff remains only ordinary_tx_projection
and its condition in request_headers; the Section 6.4 inventory/reachability
above is unchanged for this delta, not independent clearance for the new head.

At that exact merge checkpoint, job-0000000000004727 passed the same commands
listed above: message_logging **265 passed**, label_semantics tx_ **65 passed**,
section-2.1 **1 passed**, nightly fmt and locked all-target modsec Clippy passed.
Full log artifact: aafcd217-a4b2-4384-b991-c9d616c7fadc.
A fresh clean=true container (no preheat/shared sccache) fetched a local Git
bundle, checked out the exact checkpoint with clean status and successfully ran
cargo build -p modsec --locked. Full revision/environment/build log artifact:
1f02a418-81aa-4d03-845f-fd08a7e74d15.
No dependencies or unsafe contracts changed in the PR delta. This subsequent
bilingual report update is documentation-only. Independent incremental review
and exact-new-head safety assessment are requested; Gap verification stays pending.
