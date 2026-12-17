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
