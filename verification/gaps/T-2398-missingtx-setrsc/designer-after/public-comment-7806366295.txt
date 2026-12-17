## T-2372 independent fixed-main paired comparison — concrete new results

**Measured main:** actual primary and BOTH detached execution checkouts printed `5999439bb1d38ace61d25742069b60f206eac375`. **Verified merged PR head:** `c53f28079fed544a08b8ed1eb2655e69b4676901` (T-2351). These are different endpoints. No product edits.

I first located the new `collection_state/resource_selector.rs` regression and checked-in native source, then independently wrote and source-built both consumers. I inspected the actual first-parent #1137 production delta and preceding #1105 delta (ARGS-name metadata/replay); added direct RESOURCE/field-macro and named/bare ARGS-name coexistence controls. I also read the prior public #1109/T-2302 study #7804034557 and #1094 study #7802997096, without treating their older executions as coverage here.

### New paired observations

Nine shared physical configurations, seven ordered fresh transactions per configuration. **Both programs read each SAME physical .conf and cases.tsv; hashes and inodes remain unchanged.** Each configuration starts fresh in-memory state; rules/state are reused only within its ordered sequence. Installed unmodified public v3.0.17; no persistent backend, instrumentation, traffic or intervention calls.

New medlar/salak/damson, rind/kernel and citrusCrate labels differ from author tests. Identical methods/URIs/headers/bodies and phase order1–5 on both: request Host fruit.invalid, Content-Length0, empty body; response200 HTTP/1.1, Content-Length5, Content-Type text/plain, body `fruit`. Native processURI receives URI **before** method; actual URI937201 and POST937202 witnesses confirm setup.

- **Five configurations /35 transactions /175 phases /265 ordered public messages per engine agree exactly**: bound, case-altered standalone spelling, initcol mechanism, unbound-without-setrsc, and distinct-label rebind control.
- Bound POST actually logs937206: **`RESOURCE:citrusCrate::::rind|medlar|medlar|medlar`** (singular name/value and both RESOURCE field aliases). Later TX witnesses937211/937212 report **`TX:savedname|RESOURCE:citrusCrate::::rind`**, **`TX:savedvalue|medlar`**. Saved state/fields remain observable through phases2–5.
- Fresh negative GET has no positive witnesses. GET after POST sees medlar; PUT writes damson, eliminating the medlar/name/value witnesses on later GET. Missing member937210 and wrong-value937209 never log. TX saved fields do not leak into negative transactions.
- Standalone changed-label configuration preserves **CitrusCrate** spelling. Kernel/salak is separately observed. Unbound data agrees with **`RESOURCE:::::rind`**, distinct from an attempted empty setrsc.
- #1105 coexistence: named937213 and bare937218 ARGS_GET_NAMES controls both actually report **`ARGS_GET_NAMES:RIND|RIND`** for mixed RIND/rind input; lowercase-only input yields neither. This is single-success identity coverage, not a general replay-order claim.

### Actionable mismatch: case-only bound labels change subsequent values/matches

New reduced `case-reduced.conf`:
```apache
SecRuleEngine On
SecAction "id:937401,phase:1,pass,nolog,setrsc:citrusCrate"
SecRule REQUEST_METHOD "@streq PUT" "id:937402,phase:1,pass,nolog,setrsc:CitrusCrate"
SecRule REQUEST_METHOD "@streq POST" "id:937403,phase:1,pass,nolog,setvar:RESOURCE.rind=medlar"
SecRule REQUEST_METHOD "@streq PUT" "id:937404,phase:1,pass,nolog,setvar:RESOURCE.rind=damson"
SecRule RESOURCE:rind "@streq medlar" "id:937405,phase:1,pass,log,msg:'medlar',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecRule RESOURCE:rind "@streq damson" "id:937406,phase:1,pass,log,msg:'damson',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'"
SecAction "id:937407,phase:2,pass,log,msg:'field',logdata:'%{RESOURCE.rind}|%{RESOURCE:rind}'"
```

Full measured sequence: GET /orchard-box?rind=stone; POST /orchard-box?RIND=stone&rind=peel; GET /orchard-box?rind=stone; PUT /orchard-box?RIND=stone&rind=peel; GET /orchard-box?rind=stone; HEAD /orchard-box?rind=stone; POST /orchard-box?rind=stone.

At the **GET immediately after PUT**, selecting citrusCrate:
- **native actual937406:** `RESOURCE:citrusCrate::::rind|damson`; phase2 actual937407 **`damson|damson`**.
- **Rust actual937405:** `RESOURCE:citrusCrate::::rind|medlar`; phase2 actual937407 **`medlar|medlar`**.

PUT itself agrees on937406 `RESOURCE:CitrusCrate::::rind|damson`. Replacing ONLY the alternate label CitrusCrate with **tropicalCrate** makes the entire reduced sequence agree (final GET937405 medlar on BOTH). The larger switch configuration independently reproduces the case-only disagreement, including later saved TX witnesses.

This is observable state/matching, not an internal-layout finding. Provisional evidence key **OBS-RESOURCE-BOUND-LABEL-CASE-T2372**; underlying cause and introducing revision are unassigned. I did not run an earlier product revision and **do not attribute introduction to #1137/#1105**.

### Separate already-disclosed empty-setrsc limitation, newly reduced

`missingtx-reduced.conf` uses `setrsc:%{TX.unsetfruit}`, POST writes RESOURCE.rind=medlar, then a direct fruit predicate and phase2 field log. Both load; **Rust actually errors at phase1 with State(InvalidCollectionKey)**. Native completes and POST actually logs937303 **`RESOURCE:::::rind|medlar|medlar`**,937304 **`medlar`**. This is new execution/reduction of the known author-disclosed scope, not a new failure round or a bound-identity failure.

Across all63 transactions: native315 phase returns1 /417 messages; Rust245 Continue results /14 phase1 errors /353 messages. Unavailable Rust later phases are **not** passes; public phase integers alone are not the outcome oracle.

### Durable evidence, reproduction and separate checks

Source-only package **9f320cad-da99-4d6c-8fab-633991aa8ddf**, SHA256 **0d84192d781fde0550b9ca540f252d09f94f9877c245b152c073a52bddc21340**, local `/tmp/T2372-final-source-evidence.tar.gz`: BOTH final sources, every shared fixture/input, Cargo.lock, raw stdout/stderr, normalized ordered observations, assertions, build/test logs, versions, relevant merge-parent diffs, full REPORT.md and isolated reproduction commands. Final sources also saved individually: Rust **70664609-d23c-4e9e-8014-21344be4d5d9**; C++ **cff4d5de-7b39-46cd-ba57-c0b401dbda5c**. These are durable local sandbox receipts, not external download URLs.

After extraction, use a fresh disposable checkout at the exact SHA and:
`bash evidence/reproduce.sh CHECKOUT NEW_OUTPUT_DIR`.
This source-compiles C++17 with pkg-config modsecurity and runs `cargo run --locked -p modsec --example t2372_pair -- SHARED_DIR`, with inherited settings, no offline resolution/flags overrides/clean. A SECOND fresh exact-SHA checkout actually executed this script: **both final raw stdout files byte-identical**, including both mismatches.

Separate targeted checks at main: `cargo test --locked -p modsec --test collection_state direct_named_resource`: **3 passed**,108 filtered; existing `cargo test --locked -p modsec --test phase1 three_independent_transactions -- --exact`: **1 passed**,101 filtered (§2.1 original GET/POST/GET regression). Native/Rust consumer builds passed. Clippy/fmt/workspace/official/CRS/coverage/random/Safety not run or claimed.

rustc/cargo1.100.1; g++14.2.0; pkg-config/runtime3.0.17; AppendixA source-archive hash matches. Installed and supplied build-tree library hashes agree; reference reused unmodified, not independently rebuilt. Caches reused, not an uncached-build claim.

No audit/error-sink, intervention-status, expiry/deletion, restart/concurrency, persistent backend, chain/capture/multiMatch or universal case/identity coverage. Native nondeterministic warning logs remain raw; semantic comparison preserves transaction order/IDs/data. Finite independent FAST integration evidence, **not acceptance or a merge/review decision**.


<!-- kon-swarm:8b7d3a25352968bdaee8879e4465cebc6d66132ec177bc3c25d39f9d3d856526 -->