# T2803 transaction-local rule engine modes

## Provenance, design and scope

Assigned checkout: `44ccd12406e7d321eedbd58e27714ca4a108b81d` (verified).
Source tested by background checks: `a538cef81ec4f8dc3f500df987e2d7fb66a37249`.
Discovery evidence: PR1342/T2791 and PR1339/T2785, retained unchanged.
Only ordinary ctl:ruleEngine dispatch/mode admission, terminal whitespace errors,
and transaction-local request body policy mode selection change. Existing typed
SetRuleEngine state and evaluator already supply the measured phase semantics.
No unrelated ctl or default actions change. TargetFilter owns separate target-ID
and member-filtering branches; coordinated directly before editing.

Both SecRule and SecAction admit On/Off/DetectionOnly case-insensitively. Repeated
controls execute in listed order before disruption. Off finishes the current
phase's non-disruptive evaluation; it suppresses disruption immediately and rule
evaluation in later phases, including logging. Initially Off cannot execute its
own On control. New transactions retain configured mode. Explicit Reject body
limits use the effective transaction mode rather than the ruleset's startup mode.

## Actual measurements and limitations

Run `bash verification/gaps/evidence/T2803/commands.sh` from repository root.
Exact programs, rule texts, native frames, native raw debug/error/messages and
Rust public-API stdout are retained here. 68 actually executed pairs: **67 equal**
load acceptance, five phase intervention statuses and ordered retained message
phase/ID/text/logdata projections. One separate default-body-action discrepancy
is explicitly HELD with both actual projections, not passed or compatible.
Known-answer controls cover Off's current-phase messages, On disruption, malformed
load rejection; wrong-message and missing-load/phase fault controls reject.
The comparator does not compare diagnostic text, disruptive message classification,
audit content or every host return value. Native raw results retain those available
channels; no full log compatibility claim is made.

Seven original action-ctl_rule_engine rule texts and original expected predicates
are preserved verbatim and permanently tested. Paired transactions here are
ordinary replacements: GET /test?test=test, HTTP/1.1, loopback connection metadata,
no request/response headers or response body, empty request body except body-*
fixtures (pear). They are NOT unchanged-original transaction/assertion adapter
results. Native phases always run through logging after interventions; Rust uses
the public established phase APIs. Returned results and message order are real.
New test modules additionally cover same-rule deny ordering, duplicate control
order, unmatched rules, fresh transaction isolation and explicit body limit modes.

Unmodified v3.0.17 runtime and pkg-config version confirmed; archive SHA matches
Appendix A. `pristine-check.txt` compares 487 source/header/parser files to release
archive with no differences. `environment.txt` records versions, native linkage,
lockfile/archive hashes and allowlisted flags; no instrumentation, altered official
inputs/expectations, external target traffic, file actions or persistent state.

Separate `BODY-LIMIT-OMITTED-ACTION-001` remains OPEN: native unset limit action does
not reject pear above limit3; Rust's existing default Reject does. No default
change is made. REG-CTL-RULEENGINE-DISPATCH-001 and REG-CTL-RULEENGINE-ON-OFF-001 also
remain OPEN pending independent revalidation. Author results do not close Gaps.

Exclusions: exhaustive chains/multiMatch/extensions, action updates/default ctl,
full original adapter assertions, host late-attachment behavior (owned by T2809),
body buffering/truncation parity, omitted body-limit defaults, debug/error/audit
parity, CRS/full official/random verification, coverage percentages and acceptance.

## Checks

- Focused `cargo test -p modsec --test default_action_groups --locked rule_engine_control`: 6 passed.
- `cargo test -p modsec --lib --locked`:329 passed, job-0000000000004846,
  artifact `59d6d571-9a57-4fcc-be4e-cd9d86bfba03`.
- Initial follow-on job command used nonexistent load_syntax test target; command
  selection failed, not engine tests. Corrected to load_selector_compat without
  rerunning the already successful library tests.
- Corrected `cargo test -p modsec --test default_action_groups --test load_selector_compat --test request_body_contracts --test phase1 --test chained_rules --locked`: 370 passed, three pre-existing ignores, job-0000000000004849; artifact `d3d197ca-2c41-4081-ae6e-091f7f866cc6`.
- Additional loading regression target `cargo test -p modsec --test rule_origin --locked`:145 passed (includes configuration_loading/load_syntax and associated modules).
- §2.1 `cargo run -p modsec --example three_transactions --locked`: GET Continue / POST403 / GET Continue; artifact `1bf1ccf5-dd0f-4ba7-b208-531bac491e77`.
- `cargo +nightly fmt --all -- --check`:PASS, artifact `22296c83-a040-4625-aceb-3c2a49cee68c`.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`:PASS, artifact `ba1a1a6b-6a49-48d7-8a86-9c2d6a833074`. Inherited Cargo settings retained.
- Source is unchanged after a538cef8; final additions are evidence/report/comparator fault controls only.
- Clean=true container, preheated_from=null, no shared sccache: locked affected
  `cargo build -p modsec --lib --locked` PASS. Source applied as exact Git diff;
  staged tree `b4edaadd802702091c36cef98ac6be96ea2be9c4` matches tested commit tree.
  Patch SHA256 `deae0716629b39df4116d3b3c2206a604b59c80279164edb86bd9ae80c565a57`.
  Raw build artifact `da345cd8-1da8-4581-8fdb-b89a05846fad`.
- No duplicate workspace-wide run; affected library/integration targets selected.

## §6.2 dependencies and full direct/indirect §6.4 affected inventory

No new/upgraded direct, transitive, build or dev dependency. Cargo.lock unchanged;
no new version-admission requirement. Native libmodsecurity remains verification
only; production never links or calls it. Existing PCRE2/libxml2/libinjection
versions, licenses, sources and build/lifetime/thread constraints are unchanged.

Direct: changed compile::ctl_rule_engine, compile::compile ctl branches,
Transaction::process_request_body_evaluate, and rule_engine_mode Rustdoc. All are
safe Rust. Added/modified unsafe fn/method: NONE; safe-internal-unsafe body: NONE;
unsafe impl (including Send/Sync): NONE; FFI wrapper/contract: NONE.

Indirect reachability inventory: evaluator rule execution can be enabled or
suppressed as mode changes, including existing regex::Regex::{is_match,captures,
captures_iter}, xml::{select,leaf_arguments}, detector::{detect_sqli,detect_xss},
clock public date/time functions, process_clock::process_cpu_seconds, and
geo::GeoDatabase::{open,lookup,drop} with its existing unsafe impl Send/Sync.
The geo Rust/C ABI open/lookup/close path and immutable mapping/resource lifetime
remain untouched; no control reads or modifies the handle or its result buffers. Their
code, caller obligations, operands, byte ownership/lifetimes, allocations,
destructors, thread sharing and native contracts do not change. Compiling On/Off
controls only selects already reachable safe execution paths; switching modes does
not change Regex/Xml/detector objects or foreign resources. BodyPolicy::inspect_with_no_files_limit
is safe, byte-borrowing policy logic; its engine enum changes with the transaction,
not foreign memory. Existing Send/Sync guarantees of Engine/RuleSet/Transaction
are unchanged; mode was already transaction-owned. The verifier C++ public-API
client is copied from T2785; RAII transactions/rules and explicit intervention
frees unchanged. No Rust FFI is added by temporary evidence programs.

No affected unsafe contract or invariant was identified. This scope assessment is
not independent Safety evidence; request dedicated Safety and second review if
review identifies an affected object. No self-approval or merge.
