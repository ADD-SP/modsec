# Integrated candidate/capture controls

Parent record: T2562-NAME-PATTERN-001; PR #1234. This is an additional
observation of the same standalone name-pattern candidate projection, not
closure of any general pattern/chain/TX/header gap.

## Baseline and reconciliation

The real merge baseline is c36e0e3a7d6680c9916d214c05e79e151212fe69.
Merge checkpoint 02cbdb361d4eb239df44134663e0632d4ed53f0d reconciles the
overlap by retaining both MULTIPART_NAME bare projection from main and
combined/form slash selectors from this PR. Other merged main changes are
baseline, not new #1234 implementation.

Fresh ordinary integrated controls use only public APIs, local synthetic
requests, pass/log and the unmodified installed ModSecurity 3.0.17.
They combine header-pattern capture, terminal literal query capture, then
combined/form name-pattern capture and multipart bare-name projection.
The same ruleset processes a fresh empty transaction. Observer message order,
retained message order, count, literal name readback, capture readback and
no previous-transaction leakage are asserted in the shared request_count binary.

## Actual failure and bounded fix

On the merged checkpoint plus the new tests, both form/multipart tests failed:
after body processing public TX.1 was garden_rose, versus native garden_lily.
Original failure retained as artifact 63f1a88f-979c-476f-834c-b82a494934e4.
Native raw streams are form.native.txt and multipart.native.txt.
Minimal input is minimal.conf with body
garden_rose=4&garden_lily=5&garden_rose=6, empty query, URL-encoded POST.
minimal.native.txt retains the native result.

Root cause: singular name context was projected to the final dictionary group,
but capture ranges/subject still belonged to the first physical candidate.
The fix retains per-candidate capture pairs for standalone combined/form
name patterns and selects the pair at the same projection index. Physical
plural occurrence order is unchanged. Existing bare-name capture semantics,
GET patterns, chain scheduling, multiMatch, target updates and headers are not
expanded by this fix. General parity remains open. Independent verification
and current-head indirect §6.4 assessment remain required.

## Reproduction

From the repository root:

    python3 verification/gaps/T2562-NAME-PATTERN-001/integration/reproduce.py
    cargo test --locked -p modsec --test request_count name_pattern_integration -- --nocapture --test-threads=1

The Python client compiles the parent native.cpp unchanged, then regenerates
only these new native outputs. Reference pkg-config/runtime version 3.0.17;
no instrumentation, external traffic, official tests or historical inputs.
The Rust tests are source public clients, not production reference wrappers.
Exact final-checkpoint build/test/format/Clippy evidence is posted separately.
No dependencies or unsafe source were added. Capture execution indirectly uses
the existing safe PCRE2 adapter; routine tests do not substitute for §6.4.

Local development compile errors were confined to test readback field/types;
a subsequent assertion was corrected from absent Option to a present empty
collection, matching the public API. Neither was a native behavior claim.
