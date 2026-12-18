# Independent integrated numeric-envelope qualification — T-2765

## Verdict and provenance

Tested clean source: `58df8578be9d04e5203055ee8bf0db462bc88a54`.
No repository edits, Git commits, GitHub writes, external traffic, native patches,
instrumentation, hooks, subprocess agents or official-input/expectation changes.
Only fixed, inert ordinary local fruit examples were used.

The exact main contains #1315 (`3a44711c8`) and #1313 (`d5299ef1d`), verified
by ancestry, not merely branch names. #1313 adds unit-source snapshot tooling;
it does not change the tested numeric loader. Its full official unit replay is
held, not claimed executed here. `provenance/ancestry.txt` retains commit records.
The #1315 source report and Gap are retained in `provenance/REPORT.md` and
`provenance/NUMERIC-OPEN-ENVELOPE-001.md`; correction diff is also retained.
This is an independent §§5.1/5.3 bounded integrated comparison, not a review of
#1315's implementation or approval of all mainline capabilities.

**27 complete fixed inputs executed on both public clients: 22 agree, 5 differ.**
`summary.txt` enumerates every input; `normalized.json` preserves both outcomes,
not only booleans. These are deterministic directed cases, not a random count.
The scoped numeric open-envelope repair is independently confirmed for the two
archived inputs and tested fresh numeric continuations. A nearby nonnumeric
open-message admission difference remains; a blanket arbitrary-open-action
rejection claim is not reference-compatible. No claim that #1315 introduced it.

## Exact archived cases and historical correction

Committed `tail-limits-crlf.conf`: 243 bytes,
`ec6b98ed76cecf6c23847e22ff917ddd866af05470594778d34fdb09612b9a1a`.
Committed `tail-min-crlf.conf`:
`61f2bee8992090fbcf622d1df3a2df8e01e1cbffc3e78326e7e18d10e91d3d23`.
Both copied byte-for-byte, including CRLF, never reconstructed. Both now accept
one rule (252101), log apple, retain TX.fruit=apple through all five phases,
and never intervene in three fresh HEAD/GET/HEAD transactions. ID 252102 does
not execute. Limits logs accuracy=2147483647/maturity=0; min logs
accuracy=0/maturity=-2147483648.

The #1315 REPORT explicitly corrects the earlier tail-min claim of two rules,
418 and pear: committed `before/tail-min-crlf.raw`, current native and current
Rust all instead show one rule/apple/no intervention. The before-limits raw
records Rust rejecting line 3; that historical failure is not the current result.
Before records are historical author observations, not new executions here.
The correction is evidence-backed; it must not be interpreted as relaxing an
expected second rule. An error echo containing pear is not a transaction result.
Original artifact `3269ec4c-2a48-4c6d-85da-05b26f92cbb7` returned **artifact
unavailable**. Independent extraction/identity verification against that artifact
is **held**, not passed. The exact historical erroneous narrative's original
location was not independently recovered; its wording/provenance is known here
from the committed correction, not a new claim of inspecting the missing archive.

## New independent variants and controls

Twenty new ordinary configurations (ten forms × LF/CRLF) change rule IDs, fruit,
metadata, status and continuation shape from author self-tests:

- Open accuracy:11; open maturity:-12; bare HEAD continuation; ordinary comment;
  and closed terminal numeric quote: accept one rule and retain plum, never
  execute ID 276502. Closing the outer quote alone does not restore the tail.
- Open numeric followed by four bare phase2–5 SecAction declarations: accepts
  one rule, plum remains across all five phases. Response-body access is explicitly
  On before the numeric action, so the phase4 negative is meaningful.
- Quoted accuracy:'11' control: accepts two rules; HEAD/GET/HEAD yields
  deny409/melon, continue/plum, deny409/melon. Rule 276502 genuinely executes.
  Quoted numeric five-phase control: accepts five rules and records ordered
  plum, stage2, stage3, stage4, stage5 values/messages in each fresh transaction.
  This distinguishes effective load scope from equal HTTP outcomes alone.
- Overflow and apostrophe-tail controls: both reject (four inputs); wording and
  source positions differ, not asserted byte-identical. No post-rejection ruleset
  is executed or claimed compatible.
- The form initially named `nonnumeric-open-negative` was **not** a successful
  negative control: native accepts and Rust rejects, for both endings. The name
  records the initial intent, not an expected result or pass. Native's message
  includes trailing newline bytes (CRLF includes CR). It never sets fruit.

Five additional reduction/control inputs make the difference explicit. Minimal
local example retained here is 29 bytes, EOF without newline:

```
SecAction "id:276501,msg:plum
```

(The displayed code block newline is not in `min-open-msg-eof.conf`.) Native
loads one rule and logs plum, while Rust rejects line1 invalid/unsupported syntax.
Adding only the final double quote (`min-closed-msg-control.conf`, with LF) makes
both accept. An open numeric EOF control also accepts on both. The newline and
explicit phase1/pass/log versions preserve the nonnumeric difference. This is
an admission/observable message difference, not an internal-parser mismatch.
No attack interpretation, global unclosed-quote acceptance proposal, or claim
of a globally minimal grammar witness is made.

## Public observation and normalization

Standalone C++ uses installed unmodified public ModSecurity/RulesSet::load and
Transaction methods. Rust uses public Engine::load, rule_label and synchronous
Transaction phase methods. Complete source inputs are loaded once per process,
then immutable rules are reused for three fresh ordered transactions; no state
is carried between them except the common ruleset. Rust borrowed response header
and body data remain alive through all calls. See `request-inputs.json` for exact
request/response data, response status, phase order and stopping policy.

Native public phase return 1 is compared to Rust Continue, and public intervention
flag/status to Rust Deny. Native RulesSet::load success is rule count; Rust count
uses known IDs and rule_label (all IDs in each fixture are enumerated). Acceptance
and effective scope are independently evidenced by subsequent fruit/log effects.
Native callback output, public retained RuleMessage logs, intervention.log/url,
errors and stderr are retained separately in untouched stdout/stderr files.
Retained messages avoid mistaking native's delayed disruptive callback delivery
for missing rule effects. Native message/variable values are not guessed from
Rust. No simulation or internal AST matching is involved.

`compare.py` compares retained rule count, transaction/method association,
phase-specific intervention/status and fruit, and ordered rule messages with
id/msg/data/revision/version/severity/accuracy/maturity. None/empty and absent
numeric metadata map to native empty/zero. All tags are empty in these fixtures.
Native volatile timestamp/unique_id and source location/log wording are excluded
from normalized equality, while raw output preserves them and transaction/stage
boundaries. Nothing conflates transaction IDs across requests. Deny logs retain
operator/method/phase/status details in raw results; no redirects are configured.
Audit logging is deliberately Off; no full audit-sink or persistence claim.

## Build, environment, execution and reproducibility

`environment.txt` records clean revision, compiler versions, inherited Cargo
settings, native linkage/library hashes, package/runtime version and Appendix A
archive hash (matches). Configured native feature macros are in
`native-features.txt`. All 483 release archive C++/scanner/header files checked
under src/headers match installed source bytes (`native-source-integrity.json`).
This plus runtime v3.0.17 and installed linkage is the recorded unmodified-native
provenance; no new reference build was performed or claimed.

Cargo used offline locked workspace dependencies; `cargo build -p modsec --lib
--offline --locked` passed. An out-of-repository public client has its own lock;
all 39 dependency packages match workspace lock versions/sources. Its final build
uses --offline --locked. No RUSTFLAGS override, workspace target deletion or
cargo clean. Its isolated external package creates a separate default target;
workspace warmed target is preserved. Native compiled with c++ -std=c++17 and
pkg-config's installed flags. See reproduce.sh for exact final build/run commands,
clients/ for public sources, and public-client/ for manifest/lock/main.
The complete reproduce.sh was itself rerun successfully (exit 0); its raw stdout
and stderr are retained.

A direct rustc linking attempt initially failed (E0463) because this Cargo's
artifact layout did not expose the expected dependency tree. Error files are
retained; the Cargo public client resolved this without modifying the repository.
An initial config-header lookup used the wrong path and was corrected to
src/config.h. These were verification setup failures, not engine outcomes.

Initial run1 (22 inputs) had no response body and phase4 correctly stayed inert
on both: raw inputs/outcomes/clients are retained, not counted twice. Run2 enabled
response-body access for relevant controls and supplied identical response body;
it demonstrated phase4 effects. Final native client additionally prints public
retained messages and intervention strings. run2 raw output is retained, and final
results use the augmented client. No engine changes were made between runs.

New executions of prior author tests: numeric_open_framing **3 pass**, and phase1
**114 pass**, including `section_2_1_get_post_get_ruleset_is_transaction_local`.
These reruns do not turn author-written assertions into independent reference
coverage. Author's historical 38 pairs, 2391-test workspace, fmt/Clippy/clean-build
claims remain prior self-test evidence only; those full checks are **held** here.
No independent full official/CRS suite, random campaign, coverage run, unsafe or
concurrency validation was executed; all are **held**, not passed/compatible.

All 27 groups have reliable dual load observations. Accepted native cases execute
69 transactions and accepted Rust cases 54. Transactions after rejected loads
are **held/not executed**, not compatible; in particular native's five accepted
open-message cases cannot be assigned Rust transaction outcomes. Later phase
calls after the first intervention are **held/not executed** on both clients
(stopping policy), not silently counted. Every other accepted transaction runs
all five phases. Full compatibility, every numeric spelling, Include composition,
load reuse after error, host log sink equivalence, persistence, concurrent ruleset
replacement and all public-API §3 obligations are outside this evidence.
