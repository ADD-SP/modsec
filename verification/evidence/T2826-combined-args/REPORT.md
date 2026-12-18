# T2826 ordinary bare combined ARGS ordering

Author evidence; independent review/confirmation and Gap closure remain pending.
Actual fetched main and initial branch: 805fc99e3aa21e535d4261e0041a30a066767040,
including merged T2804/#1351. Production implementation is unchanged since
c626326b7daf2e5a2f7cefc0b0dc07e931526bd7. Later changes extend tests/docs/evidence.

## Design, root cause and scope

The complete combined dictionary already supplies first-seen caseless name ranks.
Retained singular text used those ranks, but ordinary TX replay in phases 2/3/5
still used physical query-then-form encounter order. Regex capture snapshots also
needed the same final source-group winner and candidate-by-candidate association.

The fix reuses `argument_context_indices` for positive, unmodified, single bare
ARGS singular selection, final captures and ordinary candidate-major TX replay.
An earlier nonmatching source member still anchors its caseless group. Indices,
not physical vectors, are sorted; occurrence identity, capture subject/ranges and
existing plural projection remain paired. Canonical ARGS family labels preserve
physical member spelling, including lowercase selector input. No operator or
transformation invocation is added/reordered. No test-specific production branch.

The ordinary gate excludes negation, chains, multiMatch, unions, custom variable
substitution/exclusions and startup target additions. Runtime target removal,
appended targets, JSON/XML parsing, broad plural metadata semantics and multiMatch
are not repaired or newly claimed. General combined source projection can also
improve JSON observations without changing its parser. Existing residual Gaps stay
OPEN. No new public API, ownership, lifetime or threading contract. Peers CtlParse,
AuditWrite and CrsHostSemantics confirmed no concrete file/semantic overlap.

## Original and minimized observations

`T2782-ARGS-TX-GROUP-001` original `base--query_interleaved` remains permanently
addressable in the original 336-fixture evidence. The new matrix includes the
minimal query-only/form-only interleaved cases plus cross-source cases. With
`inputs/phase2.conf`, URI `/grove?Apple=pear&berry=plum&apple=lime`, form body
`inputs/combined.body`, native retains final TX ARGS:citrus/orange/6; baseline
Rust retains ARGS:apple/grape/6 although singular text already says citrus/orange.
`TX:trail` makes every successful candidate's order observable, not just the last.

`before/` was executed in an isolated default container verified at the baseline
SHA; only the unchanged public client was copied into a temporary example.
`after/` uses the fixed public Rust API. These are 182 deterministic paired
fixtures, not random/official-test counts: baseline 93 equal, fixed 182 equal
ordered callback/retained projections. Native-only `regression.tsv` supplies
permanent expectations in the existing grouped request_count binary. Existing
T2804's 500 snapshots remain intact; the new matrix adds query/form combinations,
interleaving, caseless cross-source keys, early nonmatches, equal values, empty
keys/empty values/empty transactions, decoding, phases 1/2/3/5, lowercase family,
captures with/without TX replay, uppercase, messages/tags, string operators and
text/plain isolation. Rules are reused across fresh transactions. Invalid regex
rejection followed by valid empty evaluation covers error recovery for ARGS/POST.

`original-comparison.json` / `original-raw.json` retain the exact original T2782
336-label replay on this fixed implementation: 313 equal, up from T2804's 278;
no formerly equal fixture regresses. All 23 unequal observations are retained,
including selected JSON/query collision, negation and multiMatch; none is hidden,
reclassified as passing, or closed. Author results cannot self-close Gaps.

## Reproduction and environment

Reference: installed unmodified ModSecurity v3.0.17 under /usr/local, runtime
`whoAmI()` in every native stderr record. Archive SHA-256 and compiler/pkg-config
versions are in `versions.txt`; source archive matches Appendix A. Inherited Cargo
settings are preserved (GNU target linker flags include -D warnings); no RUSTFLAGS
override, instrumentation, official-source/input/expectation changes, external
traffic or private data. Only inert local synthetic transactions and files.

Unchanged clients: `../T2782-args-json/native.cpp` and `client.rs`.
From repository root:

```sh
g++ -std=c++17 verification/evidence/T2782-args-json/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2782-native
cp verification/evidence/T2782-args-json/client.rs crates/modsec/examples/t2782_client.rs
cargo build -p modsec --example t2782_client --locked
python3 verification/evidence/T2826-combined-args/run.py /tmp/t2826-replay
cmp verification/evidence/T2826-combined-args/after/comparison.json /tmp/t2826-replay/comparison.json
python3 verification/evidence/T2782-args-json/run.py /tmp/t2826-original-replay
rm crates/modsec/examples/t2782_client.rs
```

To reproduce before: run the same script/clients at baseline; optional script
arguments 2/3 select native/Rust binaries. Its temporary root may differ in raw
command paths, never in rule/transaction content. It checks known-answer row
extraction, changed-value distinction, rejected-load and failed-phase rejection,
and nonzero client status before comparing. An initial exploratory trail separator
containing another '=' was rejected by native; changed to '~' for both clients
before establishing the permanent fixtures. That run is not counted. Lowercase
family comparisons initially failed, revealing the canonical-prefix issue; fixed
and all 182 rerun. No failed checks are described as passing.

Limitations: the reused clients validate header/body phase outcomes, not later
phase integer/typed parity; they invoke all phases but compare only ordered
callback/retained msg/data/tag fields, not byte-identical diagnostics, audit output,
persistence or all §5.3 behavior. Rust raw readback is retained but not directly
compared with native ABI representations. TX/captures/order are witnessed through
identical later-rule log expansion. Results are not exhaustive compatibility or
independent Safety evidence. No full official suite/random/platform claim.

## Checks (tracked separately)

At c626326b7daf2e5a2f7cefc0b0dc07e931526bd7, job
`job-0000000000004874` succeeded, artifact
`71f2f4a5-5441-4d0b-a6b1-d15ee9ec80b4`, raw `checks.log`:

- `cargo test -p modsec --test request_count --locked`: 188 passed, none ignored.
- `cargo test -p modsec --lib bare_name_context_tests --locked`: 2 passed.
- `cargo run -p modsec --example three_transactions --locked`: GET Continue,
  POST Deny 403 rule 1001, GET Continue (§2.1).
- `cargo +nightly fmt --all -- --check`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.

The subsequent 14 capture-without-TX fixtures pass the targeted matrix test
(1 test, all 182 snapshots); the restored original error-test selection passes
its targeted test (1 test). Raw logs: `final-matrix-check.log` and
`name-selection-check.log`. Nightly fmt and affected all-target Clippy are rerun
after these test-only changes (`incremental-clippy.log`). Production/dependencies are
unchanged; no workspace-wide checks are duplicated. Coverage thresholds apply at
final acceptance; no coverage improvement/threshold claim is made here.

Clean locked affected build at that production revision: a clean=true container
(no preheat or shared sccache), source archive extracted into a new empty directory,
locked offline vendor transport, 29.55 seconds, raw `clean-build.log`:

```sh
cargo --config 'source.crates-io.replace-with="vendored-sources"' --config 'source.vendored-sources.directory="/tmp/t2826-vendor"' build -p modsec --locked --offline
```

Source archive SHA-256: 0a9c48925a6e1c7f59fa559c428e14de8c8374817533092ad64dfb0f8215e0c4.
Vendor archive SHA-256: 0a974329a996f24ddb9cd4e04782af6416b9754a105ac002a1b4ae542839f5a3.
No warmed target is removed/redirected and no dependency version changes.

## §6.2 direct and indirect dependency inventory

No Cargo.toml, Cargo.lock, feature, build-script or native-source edits. No new or
upgraded direct, transitive, build, development or native dependency. Existing
source/license/admission/version inventory is unchanged; no new admission needed.
Production remains independent of the public-client verification programs.

## §6.4 direct and indirect affected inventory

Changed safe private objects: `modsec::evaluate::ordinary_bare_combined_values`
and `modsec::evaluate::request_headers` (candidate family label, singular/capture
selection, ordinary TX replay scheduling). Existing `argument_context_indices`
is reused unchanged. No project unsafe fn/block/impl is added/modified. No pointer,
ABI, unsafe allocation/lifecycle, Send/Sync or caller obligation changes. Physical indices
are bounds-checked safe Rust and never enter unsafe operations.

Conservative indirect objects: later rules may consume changed TX/capture bytes
through `modsec::detector::detect_sqli` and `modsec::detector::detect_xss`, safe
wrappers containing existing calls to `modsec_detect_sqli` / `modsec_detect_xss`,
`detector_abi.c` and pinned vendored libinjection. Their pointer/length/lifecycle
contracts and code are unchanged; downstream operands may change. Existing PCRE2
operator execution, XML parsing and nix clock paths likewise retain unchanged
contracts/owned or borrowed byte-slice inputs; no new unsafe implementation.
`modsec::geo::GeoDatabase` unsafe Send/Sync, open/lookup/drop wrappers remain on
the separate GEO path; this patch changes no database/resource/thread contract or
lookup input source. Driver was notified early for dedicated Safety/second-review
assessment of indirect scope; ordinary functional tests do not replace that gate.
No author Safety certification or self-approval is claimed.

## Follow-up: composed detector diagnostics

In response to independent Safety evidence identifying insufficient composed-path
coverage, commit `5cd91e6233456ea404f97d10b137d4db03b82377` adds
`arguments::bare_argument_context::bare_combined_args_projected_tx_reaches_native_detectors`
to the existing `request_count` test target. This public-API test feeds projected
ordinary combined ARGS TX and capture values into both native detectors. Inert
local subjects cover normal, empty, and 4096-byte values. Negated detector rules
produce four observable witness messages per transaction; retained logdata checks
the source-group-selected value rather than physical-last value. No production,
foreign source, input fixture, expectation, contract or dependency was changed.

Job `job-0000000000004907` at that exact revision passed each separate check:

- `cargo build -p modsec --locked`.
- `cargo test -p modsec --test request_count --locked`: 189 passed, none ignored.
- `cargo run -p modsec --example three_transactions --locked`: §2.1 passed.
- `cargo +nightly fmt --all -- --check`: passed (empty log artifact
  `42b8edac-19c4-4f18-9e83-0008442a0516`).
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `bash verification/evidence/T2826-combined-args/safety/run-sanitized.sh`:
  one composed test passed, no ASan/UBSan diagnostic. Rust nightly 1.102.0
  (cb1dc3302 2026-12-11), cc Debian 14.2.0-19; script records flags and options.
  Rust ASan and C ASan+UBSan cover the project detector bridge and vendored
  libinjection translation units; system native libraries are not rebuilt.

Raw logs are retained in `safety/{normal,clippy,sanitized}.log`; full command and
sanitizer configuration are in `safety/run-sanitized.sh`. The diagnostic uses its
own target directory and extends inherited target flags; the warmed target is
untouched. This is local memory-diagnostic instrumentation only, not modification
or instrumentation of the official behavioral reference. It is not differential
evidence or a safety proof; untested inputs/schedules and uninstrumented system
libraries remain limitations. No Miri or full workspace rerun. Previous clean
locked build remains applicable to unchanged production/dependencies. The final
evidence-only commit does not change executable code or the tested configuration.
Independent exact-head review and per-object Safety disposition remain required;
this author evidence does not close the Safety finding or any Gap.

## Integration follow-up: main 7c9afeb7

Cleanly merged actual main `7c9afeb7a35839980eb7bf6f834360c0078a5de4`
into checkpoint `99aa98b666548efa2185c753a063cb6118618565`, without manual
resolutions. Main added appended-argument traversal and header multiMatch paths;
inspection confirms their predicates exclude this contribution's ordinary,
unmodified single bare ARGS path. Selector-local appended ordering remains
authoritative only for updated targets; no new scope claim is made here.

Job `job-0000000000004911` ran the following at that checkpoint, retaining
inherited Cargo settings, with separate successful results:

- `cargo test -p modsec --locked --lib --test request_count --test default_action_groups --test phase1 --test request_body_contracts --test target_update`:
  lib 331, request_count 189, default_action_groups 76, phase1 131,
  request_body_contracts 58, target_update 133 passed; zero failures.
  Two existing opt-in CRS tests were initially ignored by the default harness;
  both were then explicitly run against the pinned local checkout with
  `cargo test -p modsec --test default_action_groups --locked default_action_crs:: -- --ignored`:
  2 passed, zero ignored. No test was silently skipped.
- `cargo build -p modsec --locked`: passed (routine incremental build;
  earlier isolated clean locked production build is recorded above).
- `cargo run -p modsec --example three_transactions --locked`: passed,
  Continue / Deny 403 rule 1001 / Continue.
- `cargo +nightly fmt --all -- --check`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.

Full raw logs are job artifacts: tests `80f8c2f4-056e-42d6-b7df-5d8daadd1f0e`,
build `370c1435-483a-4a3b-a7cc-381d9c4a110e`, example
`a4a9e0cd-e05e-46b5-bbd0-9494ff246be8`, fmt
`a2390b34-65e4-4406-854e-1d77839af785`, Clippy
`f25c3cf2-f70d-49c3-ba02-0eae36d373a7`.
An earlier attempted job used obsolete module names as test binaries; it was
cancelled and is not passing evidence. The corrected commands above actually
ran the intended suites. No workspace duplication, new native differential,
coverage or exhaustive-conformance claim. Existing original evidence and open
residual Gaps remain unchanged. Contribution dependency and affected-object
inventories are unchanged; independently reassess baseline integration and
per-object Safety on the newly published exact head before merging.

## Integration follow-up: main 76eb179f

In response to merger blocker 7834547661, fetched actual main
`76eb179f4bd72b3ab0df65c68835918d9baace9c` and cleanly merged it at
`5a82eed6149683536cbc3c313ab5e300b88be60a`. No manual resolution or new
production edit was needed. This includes #1373's named-header traversal,
regex capture snapshots and successful multiMatch round-message scheduling,
plus the body error fields and request-body submission changes. These are
material evaluator neighbors, so the previous integrated test results are not
claimed as sufficient for this revision. Incremental checks are being rerun.

Inspection of the main-relative diff confirms ordinary combined ARGS retains
its `!is_chain && !multi_match` gate. #1373's broadened capture update and round
message paths apply to multiMatch; this contribution's candidate-major ordinary
TX path and capture snapshots remain separate. Main's chain-member count regex
change is outside the non-chain predicate. Request-body diagnostic fields flow
through unchanged; valid form handling remains covered by the combined fixtures.
No target, input, expected snapshot or Gap status is changed by this integration.

Contribution §6.2 inventory remains: no added/upgraded direct, transitive, build,
development or native dependency; Cargo.lock unchanged by integration. Main's
Cargo.toml addition registers a verification example, not a dependency. The
opening 'production unchanged' statement refers to this contribution only, not
the integrated main delta. §6.4 direct safe objects remain
`modsec::evaluate::{ordinary_bare_combined_values,request_headers}` and reused
`argument_context_indices`. Indirect changed selected TX/capture bytes may reach
`modsec::detector::{detect_sqli,detect_xss}`, extern declarations
`modsec_detect_sqli/modsec_detect_xss`, detector_abi.c and vendored libinjection.
No new/modified unsafe block, fn, impl, ABI, borrowing or threading contract.
Existing dependency PCRE2/XML/nix contracts are unchanged. GeoDatabase open,
lookup, drop and unsafe Send/Sync remain outside this contribution's reachability
change. Previous Safety reports remain historical evidence only; exact-head
incremental review and per-object Safety reassessment will be requested via Driver.

## Integration follow-up: main 2fb8a503

In response to merger comment 7835449175, refreshed actual main to
`2fb8a503135376b45200cb0827a8de22cc91f89c` (including the cited
`9385a10be2f8fd8e0063cb26f201f387f6025399`) and merged it cleanly at
`df07babba0d26fc66729e4b17e5ce615da50600c`. No manual resolution,
production adaptation, fixture or expectation change was required.

The material evaluator delta since base 76eb179 changes the `TxCount` regex
branch to publish member captures even when negation rejects the rule, and
expands admitted action-update redirect macros. These changes are not assumed
unrelated: a subsequent TX count rule can consume combined-ARGS assignments,
and its captures can overwrite the prior capture state. The branches are
mutually exclusive within one condition, but inter-rule state composition is
observable. The integrated existing request_count suite covers both new count
capture/readback modules and this PR's combined-ARGS capture/TX cases. Redirect
updates admit only immutable request macros, not TX/capture macros; the updated
flow lowering and ordinary setvar/action regressions are included in the
incremental check scope. Configured audit writer changes can consume rule
messages downstream; affected logging/audit regressions are included too.

The main-relative contribution remains the same narrow safe evaluator change.
No new direct/transitive/build/development/native dependency versions, manifest
or lockfile changes occur in the integrated baseline delta. Contribution §6.4
inventory remains the two safe evaluator functions and the unchanged reused
index projection, with changed bytes potentially consumed by detector wrappers,
extern declarations and detector_abi.c/libinjection. No project unsafe object,
ABI, pointer, caller obligation, borrow/ownership or thread contract is changed.
PCRE2 remains an existing regex execution dependency; its capture results now
compose with the new main count branch. GEO objects remain unaffected, not
certified. Exact-head incremental independent reviews and dedicated per-object
Safety reassessment must address this integration; old reports are not silently
relabelled. Original evidence, exclusions and open Gaps remain unchanged.

## Conflict-aware integration: main 40020e2d

Imported complete-history main bundle (SHA-256
`da040c3696ceb5706797259d66a197db79e82ea723f1c373a46a8afa9ce2fe22`),
verified using `git bundle verify`, and verified main commit
`40020e2d6116b3ef74dfcc33df7f792d57ee235e`. The actual merge conflict
was final regex capture selection in `request_headers`. Resolution preserves
main's new `argument_count_update_capture_replay` first branch and its updated
argument context indices, then retains this contribution's complete combined
`argument_context_indices(..., "ARGS")` projection for ordinary bare ARGS.
These are separate predicates: updated count targets cannot satisfy the ordinary
unmodified single-bare-ARGS predicate. No snapshots or inputs were changed.
Main's SESSION collection reads and count-target processing are retained.

Contribution exclusions and all open Gaps remain unchanged. §6.2 contribution
inventory: no added/upgraded direct, transitive, build, development or native
dependencies; no contribution manifest/lockfile change. §6.4 contribution direct
safe objects remain `modsec::evaluate::{request_headers,
ordinary_bare_combined_values}` and reused `argument_context_indices`. The
conflict resolution composes capture selection with main's safe updated-count
branch; no project unsafe function/block/impl, contract, ABI, ownership or
threading change is introduced. Indirect changed TX/capture bytes can reach
`modsec::detector::{detect_sqli,detect_xss}`, extern declarations
`modsec_detect_sqli/modsec_detect_xss`, detector_abi.c and libinjection.
Existing PCRE2/XML/nix contracts remain unchanged; main's SESSION lookup uses
its existing collection binding and does not modify this contribution's index
projection. GEO wrappers and unsafe Send/Sync remain outside this contribution.
Prior independent reports are historical only; incremental exact-head review
and Safety reassessment are required after this executable integration.

## Incremental integration: main 4e0e1dbd

Following the stale-base merge-executor rejection, verified the complete-history
bundle SHA-256 `7b37aa4ef0dd311fe00e17d34215dbcf090511831fbb4d7c1476a4aec7b1bda0`
and merged actual main `4e0e1dbd0e5932818f38956d6496db51ea15131a`
without conflicts. No manual source, input or expectation changes were needed.
Main adds the explicit omitted request-body limit action state and adjusts
submission intervention and concurrent-audit response action exhaustiveness.
This can affect which body bytes become combined ARGS, so the request-body
contracts and combined-ARGS regressions are included in incremental checks.
The evaluator and the prior count-capture conflict resolution are unchanged.

The main-relative contribution, exclusions and open Gaps remain unchanged.
Section 6.2: no added/upgraded direct, transitive, build, development or native
dependencies, manifests or lockfile changes. Section 6.4: direct safe contribution
objects remain `modsec::evaluate::{ordinary_bare_combined_values,request_headers}`
and unchanged reused `argument_context_indices`. No unsafe object, contract,
ABI, ownership or thread guarantee is changed. Indirect TX/capture bytes can
still reach `modsec::detector::{detect_sqli,detect_xss}`, their extern declarations
`modsec_detect_sqli/modsec_detect_xss`, detector_abi.c and libinjection. Existing
PCRE2/XML/nix boundary contracts are unchanged. GEO objects remain out of scope.
Main's body-policy changes are safe Rust; the changed body visibility requires
incremental functional and dedicated Safety reassessment, not relabelling old
exact-head evidence. Check outcomes are retained in the exact-head PR comment.

## Incremental integration: main b384158d

Refreshed actual main to `b384158dd0e0c6537cc4596958d7b9263e5482ed`
and merged it without conflicts. The complete imported commit graph confirms
that SHA as an ancestor of this integration; no shallow boundary or source
patching was used. Main's #1389 changes `compile` and `request_headers` for
standalone positive non-disruptive TX-count multiMatch. Those changes and the
new `request_count::tx_multimatch` regressions are retained unchanged. Ordinary
unmodified combined ARGS remains a separate non-multiMatch predicate. No input,
snapshot or expectation was edited. Checks are recorded separately in the
exact-head PR comment; the grouped request_count suite includes tx_multimatch.

The contribution scope, exclusions and open Gaps remain unchanged. Section 6.2:
no added/upgraded direct, transitive, build, development or native dependencies;
no manifest or lockfile changes. Section 6.4 direct safe contribution objects
remain `modsec::evaluate::{ordinary_bare_combined_values,request_headers}` and
unchanged reused `argument_context_indices`. No project unsafe object, ABI,
caller obligation, ownership, lifecycle or thread guarantee is changed.
Indirect changed TX/capture bytes may reach
`modsec::detector::{detect_sqli,detect_xss}`, extern declarations
`modsec_detect_sqli/modsec_detect_xss`, detector_abi.c and libinjection.
Existing PCRE2/XML/nix boundary contracts remain unchanged; GEO wrappers and
unsafe Send/Sync remain outside the contribution. Main's added TX-count rounds
compose in the shared evaluator, requiring exact-head independent incremental
functional review and per-object Safety reassessment, not relabelled historical
reports. No safety proof or Gap closure is claimed.
