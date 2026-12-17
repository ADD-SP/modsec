# T-2378 participating Designer BEFORE evidence

Author evidence only, not independent verification, Safety, or acceptance.
Measured Rust actual task workspace.base c3336fa2e36150d87d6160799399df3223d36ec8 in a clean disposable source worktree (/tmp/t2378-pairs/before).
Product checkout untouched. Same physical public and altered fixture files consumed by both source-compiled public clients; inode/hash manifest retained for AFTER.

## Inputs and public provenance
Full public PR #1107 discussion was fetched with read_discussion through next_offset=null. public-comment.md is full comment 7806371276. compare.py verifies public/rules.conf and public/inputs.tsv byte-for-byte against their public fences, including terminal blank lines. This recreates publicly specified bytes; no historical private bytes/inode continuity claimed.
The reduced public rules (882000-4) and five rows are executed exactly. Altered Lychee labels add duplicate/mixed-spelling, reverse, negative-value, value-is-not-name, empty-value, absent and fresh rows; six count rules independently log scalar and plural matched metadata, two ordinary selectors provide positive/negative controls. All are local ordinary fruit-label pass/log only.

## Lifecycle and observations
One ruleset/config per endpoint; sequential fresh transactions in file order.
GET /fruit-conformance HTTP/1.1, synthetic 127.0.0.1:1234 -> 127.0.0.1:80.
Connection then URI/request-header processing only; Rust request is attached by public constructor, native processURI(uri,method,version) uses /fruit-conformance, GET, 1.1.
Public tx.messages() and public native tx.m_rulesMessages yield ordered raw rule ID/msg/logdata records.
Native runtime identifies ModSecurity v3.0.17 (Linux), pkg-config 3.0.17 /usr/local; supplied archive hash matches mission. Native installed library unmodified, not rebuilt. These checks do not prove binary/source correspondence.

## Actual findings
Both configurations load: Rust OK; native counts 5 and 9. All executed native connection/URI/phase returns 1, Rust connection/phase Continue. These are not intervention status observations.
Exact public full message equality: 2/5 (absent/fresh). Public regex counts 882001/3 Rust 0 vs native 3 positive/reverse and 1 negative-value; keyed 882002/4 agree at 3/3/1/0/0. Method/URI controls agree on all five.
Altered regex actual counts Rust 0 throughout vs native [3,3,1,0,1,0,0]; keyed counts agree with native. Counts include empty values and do not inspect values for name matching. Unrelated header value X-Fruit-Lychee does not count as a name.
Separate metadata difference: native count MATCHED_VAR_NAME and MATCHED_VARS_NAMES are REQUEST_HEADERS:regex(^X-Fruit-((Lychee))$), whereas Rust uses REQUEST_HEADERS:/^X-Fruit-((Lychee))$/; same distinction for NAMES and missing patterns, even zero/absent counts. This is preserved, not normalized away. Consequently full altered ordered message equality is 0/7.
Ordinary selected-value/name controls agree including retained metadata; negative and empty values suppress selected-value but not selected-name; absent/value-is-not-name/fresh suppress both. No transaction leakage observed.
comparison.json contains complete differences and normalized ordered messages. Normalization only groups raw MSG lines by unique case label; IDs, order, text, spellings and values remain exact. Native numeric returns and Rust outcomes remain raw, not equated. No test-assertion pass is substituted for observable agreement.

## Execution and reproduction
See reproduce.sh, source clients, checkout.log and build/run logs. Actual build: g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity); cargo build --locked -p modsec --example count_pairs2378. Actual execution: cargo run --locked -p modsec --example count_pairs2378 -- /tmp/t2378-pairs/{public,altered}, and same absolute dirs for native. All compile/run commands succeeded.
Build/config versions and linkage are allowlisted in environment.txt. Inherited Cargo settings retained; warmed shared caches were not disabled. Clean source checkout does not mean uncached build.
No product test suite, Clippy, fmt, workspace checks, coverage, Safety, instrumentation, interventions, network traffic or security research performed; not required for this narrowly scoped author measurement.
Only request-header phase, finite fixtures, pass/log and public retained messages are covered. Response behavior, later phases, audit logging, arbitrary bytes/scale, extensions, bridge internals and failure paths are not assessed. Native stderr includes existing rule logging and nondeterministic IDs; raw retained unchanged. No general compatibility conclusion.
AFTER awaits a concrete exact production-checkpoint request; preserved physical source/fixture files must be reused.

# AFTER and combined findings

Measured at author's concrete production checkpoint fbbce283fd3dabfe2545d58237ae4ab95a0179c9; exact HEAD asserted in after-checkout.log. Clean disposable source worktree /tmp/t2378-pairs/after; only the preserved standalone source client was added to its examples directory. Primary product checkout remains untouched.

The disposable filesystem was reset across turns. Preserved fixture/client bytes were restored from BEFORE artifact bf7712f3-c27e-4fd9-a06a-d1dfcc12d07e (archive SHA256 0b51a993bd2f20866c46980e1f5463a1f75ec07925e9c5108cf9445f30b53a62). Historical inode continuity is NOT claimed. Current identical physical rule/input files were read by both clients. Public extraction checks still pass. after-physical-files.txt and after-inputs.sha256 document current fixtures; original manifests remain historical evidence, not current inode claims.

Compiled preserved Rust client source against AFTER with `cargo build --locked -p modsec --example count_pairs2378` (success), then executed both fixture directories with `cargo run --locked -p modsec --example count_pairs2378 -- /tmp/t2378-pairs/{public,altered}` (success). Compiled preserved C++ client afresh with the same g++/pkg-config command and executed both current physical directories, retaining *.native-after.raw/stderr. Reference rerun was to verify current environment and shared restored physical inputs after restart, not to replace prior measurements. compare.py asserts all ordered reference messages identical to the original native observations, then compares Rust AFTER; no semantic message normalization beyond grouping is performed. Versions are in after-environment.txt. No complete environment or secret/cache settings collected.

## Actual observations vs assertions

| Configuration | Transaction order | Native and Rust AFTER regex counts (both collections) | Keyed controls |
|---|---|---|---|
| Public | positive, reverse, negative-value, absent, fresh | 3, 3, 1, 0, 0 | 3, 3, 1, 0, 0 |
| Altered | positive, reverse, negative-value, value-is-not-name, empty-value, absent, fresh | 3, 3, 1, 0, 1, 0, 0 | 3, 3, 1, 0, 1, 0, 0 |

Missing-selector altered counts remain zero throughout. Duplicates and mixed spelling count as physical matching occurrences. Changing selected values does not change counts; an unrelated header whose VALUE is the selected label does not count. Empty selected value counts as one. All load/connection/URI/request-phase results successful, with the endpoint-specific return encodings preserved raw. These are actual executed results, not just load acceptance.

Metadata/logdata separately: Rust AFTER now agrees with native for counted regex MATCHED_VAR_NAME and MATCHED_VARS_NAMES, including missing/absent zero counts: `REQUEST_HEADERS:regex(^X-Fruit-((Lychee))$)` (and analogous REQUEST_HEADERS_NAMES); keyed metadata remains `REQUEST_HEADERS:x-fruit-lychee`. Before used slash-delimited selector metadata; this previously observed difference is corrected on these fixtures. MATCHED_VAR and MATCHED_VARS expose the actual scalar counts. Ordinary selected-value/name messages, including their original physical header-name spelling and ordering, remain equal to native; selected-value is suppressed for negative/empty values while selected-name remains. No transaction carry-over observed in absent/fresh controls.

Comparison assertions: exact ordered retained message equality public BEFORE 2/5 -> AFTER 5/5; altered BEFORE 0/7 -> AFTER 7/7. The script's historical-vs-current native equality assertions pass for all 12 transactions. These comparisons assert observed-message equality, not whole engine compatibility. Full ordered records remain in raw files and normalized JSON; counts plus metadata are separately indexed by after-counts-and-metadata.json. comparison-summary.txt and comparison.json preserve outcomes/differences.

Reproduction: extract source-only archive; from a checkout containing both commits, run `bash /path/to/t2378-pairs/reproduce.sh fbbce283fd3dabfe2545d58237ae4ab95a0179c9 /tmp/repro-t2378-after` for AFTER or use c3336fa2e36150d87d6160799399df3223d36ec8 for BEFORE. Use different disposable destinations for the two. Clients read the same extracted fixture paths; no archived executable used. Script outputs /tmp/{public,altered}.{rust,native}.raw. compare.py validates the archived observed records. No original example or product tests are claimed here; author owns those checks. No test suite, Clippy, fmt, coverage, Safety, instrumentation, interventions, network or security work performed. Earlier limitations remain. This remains participating Designer AUTHOR evidence, NOT independent review or verification.
