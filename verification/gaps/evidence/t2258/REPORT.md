# T-2258 participating-author paired measurement

This report is author evidence by agent-5340, a participating Engineering Designer, not an independent verification or approval. No product edits, commits, instrumentation, native rebuild, interventions, network traffic, security tests, policies, corpora, or credentials.

## Endpoints and reference

BEFORE is actual T-2258 workspace.base d51f6b1e69ef31fa880991cc476f0ba2b0d32a51, confirmed by get_task and disposable clean Git clone HEAD before adding the standalone public consumer example. The primary checkout was not modified.
AFTER measured exact requested production checkpoint 207b5a21727a88042b644150347d6779bf99812b in a disposable clone. Source endpoint was asserted equal before build; clone receipt is after-clone.log. No other production endpoint is claimed.

Installed unmodified v3.0.17 is used through public C++ headers/library selected with pkg-config modsecurity. Runtime whoAmI is preserved in each native raw file; versions.txt records compiler/Cargo/pkg-config and allowlisted source-archive and installed-library hashes. No full environment or cache settings collected. Existing installed library reused, not independently rebuilt. Full optional-feature inventory omitted.

## Public counterexample

Read all PR1081 discussion items using read_discussion through next_offset=null. public-comment.md preserves full item.body of cited public comment7800493232. generate.py extracts the actual fenced apache block and asserts exact bytes against rules/public.conf. Its SHA256 is f4fe051baf7a7f2f91a47f862c132c8c4a70b1c64a277b737ffdffe5b8e6232e.

public.tsv first line is exactly the publicly specified fresh method Salak and URI /fruit?basket=Medlar, followed by public negative GET /fruit?basket=Kiwi and fresh repeat. Historical original fixture files are not available or claimed. Connection settings, response status, invocation of phases and omitted request/response headers/bodies are explicit choices here where public fenced input does not specify them.

Observed native rule225301 message fruit data n=2;mv=Salak; BEFORE Rust data n=2;mv=Medlar. Both later rule225302 data n=2. Negative has no225301 and later n=0. Repeat reproduces. Capture variant adds capture and ;cap=%{tx.1} exactly as publicly described; native n=2;mv=Salak;cap=Salak, BEFORE Rust n=2;mv=Medlar;cap=Salak. Ordered snapshots differ10/15 per configuration.

## Shared physical files and observable scope

Every native and Rust invocation reads the same physical rule file and same TSV, not two generated copies. before-physical-manifest.json records path, device, inode, SHA256. Original files were preserved at the BEFORE handoff, but the resumed disposable workspace did not retain /tmp. This AFTER run restored the original source-only artifact 0b67f649-6d13-40aa-8ec8-e8afb9098e8c (SHA256 aaa7266e06198a66a2cefbe427fe510693a229d48abe35c543cdd8bd721dce03). All 26 rule/input SHA256 hashes were verified against before-physical-manifest.json before execution; after-physical-manifest.json records restored device/inode/hash. Their identities and bytes remained unchanged during AFTER. Byte continuity is established, physical inode continuity across resumption is NOT established and is not claimed. Native and BEFORE observations are original measurements, not reruns. Within the original paired BEFORE measurement both consumers read the identical physical files; AFTER consumed byte-identical restored files.

Rules compile once per consumer/configuration and are reused across TSV lines, with a fresh independent transaction per line. Methods and URIs are ordinary fixed synthetic fruit labels; no HTTP traffic is sent. Both use connection127.0.0.1:4242→127.0.0.1:8080, HTTP/1.1, response200, no headers or body appends. C++ processURI(uri,method,"1.1") ordering is deliberate. Method/URI/status known-answer rules discriminate swapped adapters and wrong matching; all40 explicit known-answer/multiplicity-counter assertions pass BEFORE (before-assertions.json).

Observed native public tx.m_rulesMessages and Rust tx.messages() after each of request headers, request body, response headers, response body and logging. Core ordered records are ID/msg/logdata, losslessly hex encoded in raw/*.out and decoded in *-normalized.json. Snapshot transaction index and stage preserve association/order. Original returns and message records are separately in raw/*.raw; native numeric returns1 are not asserted numerically equal to Rust Outcome::Continue. C++ native m_match descriptions and Rust full message Debug are retained as side-specific raw fields, not equated or used for a compatibility conclusion. No diagnostic instrumentation.

No timestamp/address normalization is needed in compared fields. Empty native strings compare to absent Rust msg/logdata as an empty display string; no claim of API type compatibility. TX state and final capture are witnessed by public later expanded messages; Rust internal state is not compared against native internals.

## BEFORE results

24 configurations,358 transaction executions/pairs,1790 cumulative snapshots;1058 agree. These are finite configurations with repeated transactions, not random volume or independent unique-case counts.

12 ordinary configurations = both selector orders × capture on/off × primary phase1/2/3, each with16 TSV transactions. They cover distinct/reversed fruit labels, repeated query labels, interleaved miss, empty/absent key, method-only/query-only, wrong key, case-sensitive miss, and positive→negative→positive. 528/960 whole ordered snapshots agree BEFORE. In all12, later state witnesses and single-message multiplicity agree for every snapshot, separately asserted in before-state-assertions.json.

Example Plum /orchard?basket=Pear, query→method capture:
- native retained msg fruit:REQUEST_METHOD:Plum; data n=2;path=seed/Pear/Plum;name=REQUEST_METHOD;mv=Plum;cap=Plum
- BEFORE Rust msg fruit:ARGS_GET:basket:Pear; data n=2;path=seed/Pear/Plum;name=ARGS_GET:basket;mv=Pear;cap=Plum
Reversed selectors:
- native msg fruit:ARGS_GET:basket:Pear; data n=2;path=seed/Plum/Pear;name=ARGS_GET:basket;mv=Pear;cap=Pear
- BEFORE Rust msg fruit:REQUEST_METHOD:Plum; data n=2;path=seed/Plum/Pear;name=REQUEST_METHOD;mv=Plum;cap=Pear
Both have exactly one retained225801; state writes/final capture/later witnesses already agree.

## Separate controls / residuals

Four mixed multiMatch controls agree240/320 snapshots BEFORE. Distinct repeated-query candidates retain a different message/effect ordering; not this ordinary message-context fix.
Four target-added third-selector controls (basket|method + added other) agree120/320 snapshots BEFORE; this is outside the exact two-selector scope.
Two original named basket + added second named other controls happen to agree160/160 snapshots on these inputs at this current baseline. This does NOT clear the broader historical original-query+second-key discrepancy: current labels, transforms and witnesses are finite, not historical artifact bytes. Do not conflate these controls with mixed ordinary repair.

## Reproduction / checks / limitations

Sources native.cpp and rust.rs are standalone public consumers. generate.py documents fixture construction but is NOT needed to run preserved inputs.
From an extracted source-only bundle:
  bash reproduce.sh /path/to/authorized/git d51f6b1e69ef31fa880991cc476f0ba2b0d32a51 before /tmp/fresh-before
  bash reproduce.sh /path/to/authorized/git 207b5a21727a88042b644150347d6779bf99812b after /tmp/fresh-after
Run BEFORE first to create native files when reproducing into an empty output tree. The script builds source, never uses an archived executable. It uses a disposable clone and checks requested exact HEAD. Physical rule/input paths are passed unchanged to both clients. compare.py emits actual normalized observations, differences and assertion results separately.

Actual initial build commands:
  g++ -std=c++17 /tmp/T2258-evidence/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T2258-native
  CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example t2258_evidence --manifest-path /tmp/T2258-before/Cargo.toml
  bash /tmp/T2258-evidence/run.sh /tmp/T2258-rust-before /tmp/T2258-native before
  python3 /tmp/T2258-evidence/compare.py before

Build: locked Rust public consumer at exact BEFORE PASS; C++17 pkg-config consumer build PASS. Tests: custom known-answer assertions40/40 PASS; state/multiplicity assertions12/12 PASS. No cargo test suites run in this measurement assignment. Clippy and formatting NOT RUN, separate from successful builds/custom checks. No independent acceptance or full compatibility claim. Broad suites, audit/error sinks, chains, arbitrary selector classes/transforms, concurrency/persistence, phase reentry and full host outcomes are outside this finite measurement.


## AFTER results and combined conclusion

Measured by the same participating Designer, not independent evidence. The locked public-consumer build at exact 207b5a21727a88042b644150347d6779bf99812b passed (rust-after-build.log). Only the Rust side was remeasured; installed native library SHA256 and allowlisted versions were checked and match the original record (after-versions.txt). Native results and BEFORE measurements were not regenerated.

All 12 ordinary configurations now agree 960/960 snapshots (BEFORE 528/960). The two exact public examples, capture off/on, now agree 30/30 (BEFORE10/30). Public positive retained mv is Salak on both sides; capture also stays Salak, state n=2; negative and fresh repeat remain correct. Changed-label ordinary cases now retain the final successful selector name/value while preserving the observed path and final capture. Known-answer assertions40/40 and the12 state/multiplicity configuration assertions pass AFTER. state_assertions.py makes the latter explicit and reproducible.

The deliberately separate controls are unchanged: mixed multiMatch240/320, added-third-selector120/320, and original named query plus second named key160/160. Their raw ordered outputs are unchanged BEFORE versus AFTER for each of these configurations. The first two remain residual differences outside the ordinary two-selector claim; current finite agreement in the last group does not clear the historical discrepancy. Across all24 configurations,358 transactions and1790 cumulative snapshots, agreement improves1058→1510. These are repeated finite snapshots, not unique/random validation counts.

Actual AFTER commands (source consumer copied only into disposable checkout):
```
git clone --shared --no-checkout /workspace /tmp/T2258-after/source
git -C /tmp/T2258-after/source checkout --detach 207b5a21727a88042b644150347d6779bf99812b
test "$(git -C /tmp/T2258-after/source rev-parse HEAD)" = 207b5a21727a88042b644150347d6779bf99812b
cp /tmp/T2258-evidence/rust.rs /tmp/T2258-after/source/crates/modsec/examples/t2258_evidence.rs
CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example t2258_evidence --manifest-path /tmp/T2258-after/source/Cargo.toml
bash /tmp/T2258-evidence/run.sh /workspace/target/debug/examples/t2258_evidence /tmp/not-used-native after
python3 /tmp/T2258-evidence/compare.py after
python3 /tmp/T2258-evidence/state_assertions.py after
```
The second argument of run.sh is unused for AFTER. reproduce.sh remains the fresh source-build reproduction entry point and builds both consumers without archived binaries. Its new final state assertion invocation records this additional check. For fresh reproduction, run BEFORE then AFTER on the same extracted rule/input tree. Original observed raw outputs and original endpoint provenance remain in this bundle.

Check accounting AFTER: Build PASS (locked dev consumer, stable Rust, command above); custom observable assertions PASS40/40 plus12/12; Cargo test NOT RUN; Clippy NOT RUN; formatting NOT RUN. No claim that custom observations replace product regression suites, review, safety verification, independent verification, acceptance, or full compatibility. Primary checkout remained untouched. Source-only bundle contains consumers, fixed inputs, public cited source text, allowlisted version/hash records, build receipts, raw/normalized observations, assertions and comparison scripts; no executable/cache/build tree, environment dump or credentials.

## Superseding updated production measurement: 48adeb31c4202e5a6743c53043a3cbb50f8a015f

Author requested a new AFTER at this exact production checkpoint. Disposable clone endpoint is asserted by reproduce.sh and recorded in updated-clone.log. The earlier207b5a results above remain historical and MUST NOT be attributed to updated48ade. Product primary checkout remained untouched.

The resumed workspace again lacked /tmp. Restored source bundle483b5ad4-adab-4d9d-b9cf-5b0df86bb738 (SHA256 bb250ab9c6da55a957226958cf4a1f9d0f0072a630878ac5d530d1ec4af80345); verified all26 original input hashes and recorded new physical identities in updated-physical-manifest.json. After execution hashes AND restored device/inode identities were rechecked. No continuous physical identity across resumptions is claimed. The same preserved bytes, original native and BEFORE observations were reused. Native was compiled from source by reproduction script, but not rerun (run.sh only invokes it with label before). Allowlisted library/compiler versions match earlier record; updated-versions.txt differs only endpoint label.

Commands actually executed:
  bash /tmp/T2258-evidence/reproduce.sh /workspace 48adeb31c4202e5a6743c53043a3cbb50f8a015f updated /tmp/T2258-updated

Locked Rust public-consumer build PASS (rust-updated-build.log); source-built C++ consumer PASS (native-updated-build.log). Custom known-answer assertions40/40 PASS; all12 ordinary later-state and multiplicity comparisons PASS. Cargo tests, Clippy, formatting NOT RUN in this measurement assignment. Builds and assertions are separate outcomes.

Updated ordinary whole ordered snapshots agree864/960, down from960/960 on207b5a. Query→method remains480/480; method→query384/480. Public examples30/30 agree. Separate controls unchanged: multiMatch240/320; target-added third selector120/320; original query+second key160/160. Total1414/1790 agree. This is a concrete repeated-label message-context regression in the assigned ordinary scope, NOT a state-write/capture/multiplicity regression and NOT a claim about unrelated controls.

Reproduce minimal affected observation using rules/mq-c0-p1.conf (same rule syntax shown in preserved file), input zero-based tx4, inputs.tsv line5:
  Plum /orchard?basket=Pear&basket=Plum
After request headers native225801 msg is fruit:ARGS_GET:basket:Pear and data n=3;path=seed/Plum/Plum/Pear;name=ARGS_GET:basket;mv=Pear;cap=.
Rust225801 msg is fruit:ARGS_GET:basket:Plum and data n=3;path=seed/Plum/Plum/Pear;name=ARGS_GET:basket;mv=Plum;cap=.
Both later witness state paths agree. Capture variant's final capture also agrees while retained msg/data differ. Ordinary mismatches occur at tx4,5,6,15, both capture settings, primary phases1/2/3; cumulative snapshot multiplicity accounts for96 differing snapshots. updated-differences.json and raw/updated-* retain exact ordered observations and phase/transaction association.

This superseding evidence is participating-author evidence only, not independent review. Author informed of finding and exact URI correction before handoff. Reproduce with the command above in an extracted bundle and a source Git database containing exact48ade; compiled executables and source Git checkouts are deliberately excluded from this source-only archive. Prior BEFORE/native records remain measured original records, not recreated findings.

## Superseding FINAL measurement: ea680c9bc5ba6f18af251dd238023620b37d57fa

Concrete author request repeated the AFTER measurement at exact repeated-argument fix checkpoint above. All earlier endpoint results remain historical; this section supersedes their current-head conclusion, not their provenance. Participating Designer measurements: NOT independent evidence.

Actual primary HEAD and disposable clone HEAD both verified as ea680c9bc5ba6f18af251dd238023620b37d57fa. Product checkout untouched; consumer source added only in disposable clone. Native and BEFORE NOT rerun. Restored archived source/observations bd20a584-9803-4a35-a7d0-880f1ac79622 (SHA256 9a16798b7c5315c07dbab8bb825854c4fb71cbe56a67d981be91d0978cb3fdb8), verified all26 original input hashes; final-physical-manifest.json records restored identities. All26 hashes AND restored physical identities unchanged after execution. /tmp was absent at turn resumption: continuous original inode identity across turns is unavailable and is NOT claimed. Both clients' preserved runs address the same named shared rule/input paths with verified identical bytes, never separately generated variants. Original native observations remain retained.

FINAL (measured production checkpoint 503a5d; applicable to ea680c9, whose production source/dependencies are identical) all12 ordinary configs agree960/960 ordered cumulative snapshots (BEFORE528/960; prior48ade864/960). Both exact public example configurations capture off/on agree30/30 (BEFORE10/30). Repeated-label method→query cases now agree as well. Custom known-answer assertions40/40 PASS; all12 configuration state/multiplicity comparisons PASS. Full ordered message records, including retained msg/logdata, are compared, not merely assertions. Separate controls unchanged byte-for-byte from BEFORE: multiMatch240/320; added-third-selector120/320; original named query+second named key160/160. First two remain explicitly outside scope; last finite agreement does not clear the historical wider discrepancy. All24 configurations total1510/1790 agree across358 transactions. These are finite repeated snapshots, not random/unique validation counts.

Actual commands (all output logs retained):
```
git clone --shared --no-checkout /workspace /tmp/T2258-final/source
git -C /tmp/T2258-final/source checkout --detach ea680c9bc5ba6f18af251dd238023620b37d57fa
test "$(git -C /tmp/T2258-final/source rev-parse HEAD)" = ea680c9bc5ba6f18af251dd238023620b37d57fa
cp /tmp/T2258-evidence/rust.rs /tmp/T2258-final/source/crates/modsec/examples/t2258_evidence.rs
CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example t2258_evidence --manifest-path /tmp/T2258-final/source/Cargo.toml
bash /tmp/T2258-evidence/run.sh /workspace/target/debug/examples/t2258_evidence /tmp/not-used-native final
python3 /tmp/T2258-evidence/compare.py final
python3 /tmp/T2258-evidence/state_assertions.py final
```
Fresh reproduction: run reproduce.sh for BEFORE then FINAL against an authorized Git source containing each exact endpoint, on one extracted rule/input tree; see original reproduction instructions. Consumer executable compiled from preserved source, never shipped. final-versions.txt matches BEFORE allowlisted compiler versions, pkg-config flags/version, official source tar hash and installed native-library hash. Native comparison remains unmodified installed v3.0.17 public interface. No instrumentation or interventions.

Separate accounting: locked Rust consumer build PASS at exact FINAL (rust-final-build.log); finite observable assertions40/40 PASS and state/multiplicity comparisons12/12 PASS; Cargo test suites NOT RUN, Clippy NOT RUN, formatting NOT RUN. Original native consumer build and BEFORE runs reused, not claimed newly executed. No product regression/safety/independent review/acceptance or full compatibility claims. All previous limitations still apply. Source-only archive screened: consumers/scripts, fixed inputs, cited public text, allowlisted versions, build receipts, raw and normalized records only; no executable, cache, environment dump, credentials or product edits.


## Applicability to published PR head

The archived final source measurement was made at production checkpoint 503a5d24498039f40c22818c1e1e7b7546d6617e by participating Designer agent-5340. At published head ea680c9bc5ba6f18af251dd238023620b37d57fa, independently checked task checkout and git diff show only `crates/modsec/tests/multi_match.rs` changed since that endpoint; the full patch adds assertions and a capture-preservation regression only. `crates/modsec/src` tree, both Cargo manifests and Cargo.lock are byte-identical (details in `endpoint-applicability.txt`). Therefore production measurement applicability is asserted, not a new Designer rerun; author evidence is not independent verification. The published head's targeted test separately passed 20 tests per PR record.
