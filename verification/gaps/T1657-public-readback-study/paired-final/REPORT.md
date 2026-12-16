# T-1674 participating-design paired evidence (not independent verification)

Executed native v3.0.17 and Rust at BOTH required exact checkpoint
`ffd7ca134e3187fca7e99137a0346541156cbfda` and task workspace.base
`6c277fb9a71819e3cc820b8a91dbf206b28a1928`. Actual detached worktree HEADs and
base ancestry verified, retained in environment.txt. No product or GitHub edits.
Author agent-3996 owns implementation and permanent regressions/§5.5.

## Scope and actual outcome

54 ordered fresh transactions: 18 header layouts x marigold/pear/cherry. Shared
physical shared.conf and inputs.tsv used by BOTH programs, loaded once each.
Late response header attachment only; early timing intentionally excluded.
Native processURI("/palette", "GET", "1.1") order independently witnessed by
actual GET and /palette message records. Host local.invalid, empty request body,
response 200 HTTP/1.1. Pass/log synthetic rules only; no intervention calls,
network traffic, security tests, instrumentation or production native linkage.

Both final clients build and complete (exit 0), all stage calls native 1 / Rust
Ok(Continue); submission native 1 / Rust Ok(ResponseBodySubmission) in all cases.
Complete ordered rule ID/message/logdata plus retained append/P4 bytes agree in
27/54 cases for BOTH base and exact; the differences are not interchangeable:
exact reduces P4 execution disagreements but leaves wrong retained bytes.

- Space/tab padded saffron: native empty retained body and no P4; base retains
  fruit and executes P4; exact retains fruit but skips P4. Exact P5 still exposes
  fruit in RESPONSE_BODY despite native empty.
- Violet then saffron: native retains fruit and runs P4; both Rust versions
  retain empty and skip P4 on explicit submit_response_body.
- Saffron then empty (also saffron then violet/indigo): native retains empty and
  skips P4; base retains fruit and runs P4; exact retains fruit but skips P4.
- Empty/indigo then saffron: native retains fruit and runs P4; Rust empty/skips.
- Basic saffron/indigo, present-empty, omitted, leading-semicolon, mixed-case
  names/value, fresh omitted/positive controls agree. All three fruit labels
  reproduce the same header-dependent behavior. See comparison.json for exact
  per-case phase-3/4/5 scalar/body/later TX.palette/TX.stage/TX.fruit records.

Public #857 comment 7762878797 supplies original saffron/indigo/violet/marigold
discriminants. This study rebuilds sources rather than relying on that report's
unavailable artifact. List-first MATCHED_VAR rule and scalar macro deliberately
remain distinct: list-first can be violet while effective scalar is saffron.
Rust final host readback includes raw ordered RESPONSE_HEADERS, scalar and TX.
Native getResponseBody/getResponseBodyLength publicly observe retained bytes,
not private instrumentation. Native RuleMessage public records preserve order.

## Root-cause evidence and concrete correction supplied to author

exact-product.diff changes only process_response_body: first->last, no trim.
But response_body_is_selected, called by submit_response_body, still takes first
and trims. It sets retained snapshot and response_body_submission_selected;
the latter can prevent reaching the corrected P4 selection entirely. Author
has been given a concrete correction request, not a product patch.

## §6.4 impact inventory

Changed safe method Transaction::process_response_body; indirect selection
path: submit_response_body -> response_body_is_selected -> submission_selected
and response_body_snapshot -> process_response_body and process_logging.
Other readbacks: retained_response_body, response_body, RequestVariables and
TX macro/state through ordinary safe slices. call-sites.txt inventories current
project callers/tests/examples. No unsafe code is changed directly in
lib.rs/fields.rs. However selection can newly enter normal phase-4 rule
evaluation; depending on configured rules, this may reach detector FFI in
detector.rs and header-index FFI in variables.rs. These indirect paths are not
an empty affected-object inventory. Current-head per-object evidence and its
bounded conclusions are in PR discussion #7763531552 (detector SQLi path) and
#7763428070 (header-index path); the present report does not establish coverage
of every potentially reachable object (including XSS detector paths). This is
NOT a blanket safety claim; remaining coverage requires independent §6.4
assessment.

## Adaptation errors and boundaries

Initial extra scalar count rule &RESPONSE_CONTENT_TYPE is explicitly unsupported
on both Rust revisions (LoadError, not silent acceptance); retained original
fixture and errors. Removed that unrelated unsupported probe from the common
comparison, not from product behavior. #860 count projection is not modified or
claimed tested. Initial dot-style RESPONSE_HEADERS.Content-Type macro caused a
Rust State(InvalidMacro); replaced by supported RESPONSE_HEADERS:Content-Type
rule + MATCHED_VAR. Original fixture/error preserved, not counted as successful.
No permanent test, workspace test, Clippy, formatting, unsafe, randomized,
full official/CRS or acceptance claims. Build/run checks are separate from these.
Native retention and Rust retention compared as public bytes; no shared
borrowing/native host API identity claim. Host Rust records are not normalized
into equivalent native host scalars; native rule records supply that observation.

## Reproduce and origin

reproduce.sh compiles C++17 with unchanged installed pkg-config modsecurity and
runs cargo run --locked -p modsec --example t1674_pair with separate locked target
directories. Use exact revision objects in a clean checkout. No offline Cargo
resolution, compiler directories, binaries or .git in archive. Probe unwraps
are temporary client fixture validation only, not production code.

environment.txt records versions/options/linkage/command environment. Original
tar checksum matches Appendix A. source-integrity.txt confirms relevant native
transaction/rule-message sources and public headers byte-match official tar;
no independent source-to-installed-binary reproducible-build proof claimed.
License/source/advisory check is OFFLINE official release-note identifiers and
Cargo registry manifest declared licenses/repositories; not a current exhaustive
advisory audit. Native used only as local oracle, no new/updated dependency or
registry-age admission. No cargo audit/deny needed or run. Cargo.lock retained.

## Final correction measured at d51ba29276193bb79e4a5955993bed7b2937893d

The historical discrepancies above remain in the preserved before/exact outputs,
not in the final corrected run. Pinned background job
job-0000000000002799 rebuilt the identical temporary Rust example using
`RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=/tmp/t1674-target-fixed cargo run --locked -p modsec --example t1674_pair -- <shared.conf> <inputs.tsv>`.
Actual HEAD and ancestry are in fixed-environment.txt. This is a separate target
from before/exact. Native and before/exact raw evidence was reused unchanged;
no duplicate native execution or independent-verification claim.

**Final observed result: 54/54 cases agree** for complete ordered rule ID,
message, expanded logdata (P3/P4/P5 scalar/body/later TX effects), and retained
bytes immediately after submission/append and P4. Native stage returns are 1;
Rust stage returns are Continue, with successful typed submissions and exact
retained lengths. check-returns.py additionally validates all 54 stage records
per run and all 270 successful Rust host queries per revision (Ok(None) is a
successful absent TX value, not an error). Raw ordered host header values,
scalar, and TX readbacks remain in fixed.out, not conflated with native's
rule-level observation. Normalization strips only encoding/API spelling, never
rule order or scalar/list differences. Returns are in returns-normalized.json;
return success is not used as a substitute for body/state comparison.

The final safe-code delta changes BOTH selection paths to last Content-Type
field and preserves token whitespace before semicolon; original header storage,
order, scalar/list distinction and replay remain untouched in the measured
delta. fixed-product.diff and fixed-call-sites.txt document the actual current
implementation and callers. fixed-unsafe-inventory.txt records the final scoped
inventory (safe helper and safe body method, snapshots/readback/logging indirect
paths). It identifies no directly changed unsafe code, but phase-4 evaluation
can indirectly reach existing detector and header-index FFI as noted above.
The cited current-head evidence is bounded and does not cover every potentially
reachable detector object. Independent §6.4 work remains necessary for any
uncovered affected object. No product source edits,
permanent test changes or GitHub writes were made by this Designer.

Build/run: native, before, required exact, corrected fixed all completed.
Postprocessing initially treated successful absent TX values as failures; changed
the checker to accept Ok(None) as absence and reran successfully. This was a
checker assertion issue, not an engine result change. Workspace tests, Clippy,
formatting and permanent regressions remain author-owned and were not run here.
The author must retain this source-only archive and add permanent bilingual
§5.5/regression records. Results apply only to these ordinary local transactions,
not early attachment or untested APIs/features. Fresh controls are ordered
separate transactions with marigold, pear and cherry; not randomized coverage.
