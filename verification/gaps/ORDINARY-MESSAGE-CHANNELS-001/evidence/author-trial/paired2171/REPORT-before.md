# T-2171 participating designer BEFORE observations

Author/team design evidence, **not independent** verification or acceptance. Measured by agent-5145.
Actual task workspace.base and clean disposable source checkout HEAD:
`df1f3afd3ce20ed13b8778b11f9c1a025702f2bd`.
No product edits, implementation commits, native source changes, instrumentation,
intervention calls, network traffic, policy corpus, safety testing or suite execution.
Only finite local ordinary fruit-labelled explicit single pass/log rules and synthetic transactions.

## Public provenance and source

Read all six full discussion bodies of PR #1045 to next_offset=null;
`public-1045.json` preserves those bodies. Comment 7794840015 cites the
checked-in T2138 pear evidence; comment 7795312461 supplies public PUT control
method/URI/fruit and ID 984901, but not a complete source rule. Our PUT rule is
an explicitly marked reconstruction (ordinary pass, log,noauditlog, phase1),
NOT a claim of byte-identical unavailable historical inputs.
Granted T2138 checkout verified actual HEAD `bff154de55ea4da5e0ee928de67b8c869beeaba4`.
The `original-pear-verbatim.conf` and original inputs are copied verbatim from
that checkout. Loaded `original-pear.conf` differs only in local disposable sink
path; identical physical bytes are read by both clients. Only the original
pear-f transaction is executed from that fixture; unrelated original rules do
not match. Both native and Rust use the same physical *.conf and *.tsv files.

## Build/run, environment, observables

`versions.txt` allowlists only git SHA, rustc/cargo/g++ versions, public pkg-config
version/flags, and Appendix A native release archive hash (matches).
Runtime public `whoAmI()` reports ModSecurity v3.0.17 (Linux).
Installed /usr/local headers/library via `pkg-config modsecurity`; no production
link changes. Dependency cache may be reused; source checkout was clean before
adding one disposable public client example. Locked Cargo resolution.
No environment dump, binaries, build cache or credentials in the source bundle.
Optional native build components and provenance of the installed shared object
were not independently audited. No rebuilt or instrumented native library.

Compile native.cpp with `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`.
Copy probe2171.rs into a disposable checkout crates/modsec/examples/, then
`cargo run --locked -p modsec --example probe2171 -- /tmp/paired2171 MODE INPUT.tsv`.
Exact commands in reproduce.sh; normalization in normalize.py.
C++ compile and all seven native runs exit 0; Rust client build and seven runs
exit 0. Initial adapter build failed for a missing Transaction lifetime parameter;
error retained as build-before-adapter-error.log, fixed in the client only.
No production build, test, Clippy or formatting claim is made by this measurement.

Identical addresses, ports, Host fruit.invalid, X-Harvest fruit, method/URI,
HTTP/1.1, response status 202 and Content-Type text/plain; empty bodies.
Native processURI receives **uri, method, version**. Native phases return 1;
Rust phases return Ok(Continue). Phase1 observation followed by three ordinary
phase5 observations (Rust process_logging then two opt-in re_evaluate_logging;
native three processLogging). Call order is retained, not changed to fix any
separate lifecycle issue. Ordered callbacks observed using documented
setServerLogCb(logcb, RuleMessageLogProperty) and transaction userdata; cast only
as documented by the public C++ callback contract. Raw ordered SERVER records,
public m_rulesMessages, TX collection resolveFirst, phase returns and later
native local Native audit snapshots retained. Rust messages(), tx_get,
audit_decision and finalized host H view retained. Callback payload is consumed
synchronously, never retained as a pointer. No direct Rust unsafe call.

## Actual results

268 paired host snapshots across initial controls, original pear, and extended
reverse-order controls in On/Off/RelevantOnly modes. These include repeated
observations and overlapping controls, **not 268 unique/random cases**.
Native cumulative callback message records equal native public retained records
in every measured snapshot. TX p1/p5 counters agree in every snapshot: phase1
runs once, phase5 counters progress 1/2/3; fresh apple does not inherit state.
Negative banana matches no rules. Ordinary positive apple/mango validate method,
URI/header delivery and channel observation; public PUT reconstruction is also
measured, not inferred.

For each fruit pair of explicit phase1 and phase5 rules:

| Actions in physical order | Native callback/retained | Rust messages BEFORE | RelevantOnly native emits / Rust selected |
|---|---|---|---|
| log,auditlog (apple) | yes | yes | yes / yes |
| log,noauditlog (pear) | no | yes | no / no |
| nolog,auditlog (plum) | yes | no | yes / no |
| nolog,noauditlog (peach) | no | no | no / no |
| log (mango) | yes | yes | yes / yes |
| nolog (guava) | no | no | no / no |
| auditlog,log (apricot) | yes | yes | yes / yes |
| noauditlog,log (cherry) | yes | yes | no / no |
| auditlog,nolog (date) | no | no | no / no |
| noauditlog,nolog (kiwi) | no | no | no / no |

Native original pear-f likewise has no callback or retained message on all
three logging calls; Rust messages grows 1/2/3. Reconstructed public PUT 984901
is absent from native callback/retained and present in Rust messages from phase1.
All audit modes preserve these message-channel differences. On selects/emits
all transactions; Off selects/emits none. RelevantOnly plum selects/emits native
but not Rust. No complete compatibility claim.

In Matrix-On final H, pear IDs are [] native versus four IDs in Rust host H;
plum has four native IDs versus [] Rust. Cherry (noauditlog,log) retains four
native IDs and these are emitted in H when On even though RelevantOnly suppresses
the transaction. Thus merely filtering audit_logging=false CANNOT implement the
native retained channel: ordered log/nolog/auditlog/noauditlog save-message effects
are a separate concept from audit relevance. A new projection must preserve
existing broader Rust observations while accounting for this order and missing
nolog,auditlog data. Both native public channels coincide in this measured
ordinary single-rule scope; do not invent a difference between them.

Overall counts across all seven runs: 75 retained-vs-Rust snapshot mismatches,
0 native callback-vs-retained mismatches, 0 TX mismatches, 6 finalized selection
mismatches, 24 native-H-vs-Rust-host-H mismatches. Per-endpoint/source records
are in normalized-before.json; summary-before.tsv keeps all final-call IDs.
These are observable differences, not assertion failures of official tests.
The normalizer assertions only check native sink snapshots are append-only.

## Normalization and limits

Raw native snapshots and stdout preserve timestamps, random boundaries and
transaction association. Normalized messages compare ordered (ID,msg,logdata)
exactly for deterministic ASCII synthetic payloads, keeping transaction and
stage labels separate. No timestamps/addresses/random IDs are used as equality
criteria. Native emission presence is measured by newly appended bytes between
successive snapshots; emitted IDs parsed from actual Native H bytes, never
inferred from decision. Rust selected host view is NOT physical emission. No
Rust sink dispatch or serialization invoked; no emitted-byte parity claimed.
Existing Rust H projection is recorded distinctly from native retained messages.
No complete audit contents, metadata parity, default action composition,
chain/multimatch semantics, macro edge cases or broader rulesets are claimed.
Original fixture's other fruits are not executed. Exact source/input files stay
physically under /tmp/paired2171 for requested AFTER at a production checkpoint.
AFTER will reuse these inputs; no rerun just for packaging is required.
