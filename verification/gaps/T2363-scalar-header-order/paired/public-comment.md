## Independent integrated comparison: new ordinary-header ordering counterexample

Actual primary and both detached execution checkouts printed **7eea0ada094161f917d4d4087dd1a978dbbd6cdd**. Separately verified merged #1111 head **2d109246cb592a5e1d081529dd2f3b786d7305eb**, owner T-2314. This is newly executed FAST §5.1 evidence, **not review approval, Safety evidence, or final acceptance**. No product/dependency edits.

### Paired execution and agreement
Two independently written consumers were compiled from source: temporary safe Rust public-API example with normal locked Cargo, and C++17 against installed uninstrumented public v3.0.17. BOTH read each **same physical configuration and TSV input file**; before/after hashes and inode receipts retained. Fresh ruleset per configuration; identical ordered fresh transactions, method/URI/version, headers, bodies and phases. Native `processURI(uri,method,version)` order is checked by actual POST/URI witness messages.

**12 configurations accepted by both; 108 transactions per engine, 540 ordered phase snapshots: 460 equal, 80 different** in IDs/message/logdata/numeric retained severity. These are snapshots, not random-case counts. All24 final stdout files were byte-identical in a fresh detached-checkout repetition that compiled both consumers anew.

New author-independent **X-Quince / QuInCe / rambutan / lime / TX.kernel** cases confirm:
- added-only count1, neither/negative/missing/empty count0;
- original-only count1, both count2, original plus two matching headers count3;
- same-spelling repeated hit/miss in either order and repeated hits retain correct multiplicity;
- duplicate exact message labels both receive the addition, preserve declaration order, and give count4 for two header matches in either rule order;
- quoted/bare operands, case-sensitive message mismatch, later phase2/3/5 TX witnesses, retained messages and fresh final transaction controls;
- actual numeric retained severity agrees: omitted0, explicit NOTICE5, inherited phase1 NOTICE5. This directly exercises #1113's `message_severity()` against native public `m_severity`.

### Actionable new observation: case-distinct added-header occurrences reorder
Shared **header-order-minimal.conf**:
```apache
SecRuleEngine On
SecAction "id:954001,phase:1,pass,nolog,setvar:TX.kernel=lime,setvar:TX.n=0,setvar:TX.path=start"
SecRule TX:kernel "@streq rambutan" "id:954002,phase:1,pass,log,msg:'QuInCe',setvar:TX.n=+1,setvar:TX.path=%{TX.path}/%{MATCHED_VAR_NAME},logdata:'%{TX.n}|%{TX.path}'"
SecRuleUpdateTargetByMsg QuInCe REQUEST_HEADERS:X-Quince
SecRule TX:path "@streq start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE" "id:954003,phase:2,pass,log,msg:'lower-then-upper',logdata:'%{TX.path}'"
SecRule TX:path "@streq start/REQUEST_HEADERS:X-QUINCE/REQUEST_HEADERS:X-Quince" "id:954004,phase:2,pass,log,msg:'upper-then-lower',logdata:'%{TX.path}'"
```
POST /grove, ordered headers **X-QUINCE=rambutan; X-Quince=rambutan**, empty bodies:
- native phase2 actual IDs **954002,954003**, TX path `start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE`;
- Rust phase2 actual IDs **954002,954004**, TX path `start/REQUEST_HEADERS:X-QUINCE/REQUEST_HEADERS:X-Quince`.

Both count2. Reversing those headers swaps the two observed paths, again disagreeing. Larger fixtures retain this observable difference through later phases. This changes a later rule match and logdata, not merely unconnected internal traversal. Follow-up should preserve working scalar/header multiplicity and retained severity. I did not execute an older engine SHA, so **do not attribute introduction/regression to #1111 or assert a common query/header root cause**.

### Public reductions and integrated impact
Read public #1094 **7802997096** and #1097 **7802315262**, preserving their text. The exact public fenced query-order block still yields native **931002,931003,931004** versus Rust **931002,931003,931005** for upper-case-first query; this independently reobserves an already-public residual. The public single-X-Fruit/scalar-TX **header reductions now load and agree** (30 paired snapshots). Those header diagnostics supplied no complete historical bytes: current fixtures are disclosed minimal reconstructions, not historical-byte reproductions. #1097 RESOURCE scenarios were not expanded into this ordinary-header assignment.

Actual ancestor **a85210313d11e716aa7dacc4864204c645cd2d40** verified by merge-base. Its scoped production delta to the execution endpoint is only the scalar-header compile gate and #1113 severity accessor; no evaluator edit. Existing header suites were grouped under request_fields. These integrated features were executed together; parent engine was not separately executed.

### Evidence, checks and limitations
Final **source-only** artifact **73d311ad-9bb7-4196-93ef-e7efbff2f013**, SHA256 **4ed33d36f7cf8c8316cafa0901ecd754d24b378f2592952b1b61ee1a0c7856ae**; local durable copy `/tmp/t2352-final-source-only.tar.gz`. Contains BOTH final programs, every shared fixture, Cargo.lock, reproduction script, raw outputs for both detached executions, normalized records/differences, assertions, versions, exact production delta and full report. Final individual sources: Rust **eb03de8f-5c25-41fc-99e4-f6ba88dd1464**, C++ **6a736006-9e9d-4bc3-a685-6d29ba22a2f8**. This final package supersedes preliminary source/output uploads.

Separate checks at this integrated SHA: native build passed; locked Rust build/run passed with inherited GNU `-D warnings`; targeted **target_update57**, existing grouped **request_fields142**, original §2.1 **phase1::three_independent_transactions1**, corrected retained-severity projection test **1**, all passed. Initial severity filter selected0, not counted; corrected named test actually ran. Clippy/fmt/workspace/official/CRS/random/coverage/Safety not run. No cargo clean; clean-source checkouts reuse ordinary caches, not uncached-build evidence.

Native/Rust phase returns are retained but **not treated as HTTP/intervention outcomes**. Response200 is supplied input; no intervention calls. Phase4 completion/retention recorded, but response-body access Off means neither engine executes the phase4 witness rule. The initial analysis incorrectly expected that witness; its source is preserved, and only analysis was corrected after inspecting both actual outputs. No production/test assertion changed.

Only offline benign synthetic fruit inputs, no traffic, credentials/session/user data, direct Rust FFI, instrumentation or adversarial testing. Audit/error-sink equivalence, full native collection readback, interruption/rejection, concurrency/backend/expiry and broader selector combinations remain unmeasured. Native public messages and same-rule witnesses—not inferred internal values—support the findings. Runtime/pkg-config3.0.17 and AppendixA tar checksum verified; installed reference was reused, not independently rebuilt/byte-certified here. Scope is finite; no blanket compatibility or gap-closure claim.

<!-- kon-swarm:2b3cca4c1aa11b09004a9a473c7c76d7450c00b18c40e33d8be0a88a7fca0ac5 -->
