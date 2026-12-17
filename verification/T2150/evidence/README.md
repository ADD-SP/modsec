# T-2150 participating-author paired evidence (BEFORE)
Measured by agent-5099, a participating Designer, not independent verification.
Task fork confirmed with get_task.workspace.base and scratch git rev-parse HEAD:
d0797e29701d72374e6b1fddef128191574164eb. Primary product untouched; disposable
local clone /tmp/T2150-pairs/before. Physical rules/inputs retained under
/tmp/T2150-pairs/evidence for subsequent exact-checkpoint AFTER.

Read full public #1042 discussion through next_offset=null, including comment
7794921185. original.conf transcribes its complete minimized rules verbatim;
first three records reproduce quince/plum/quince at /fruit. Other fixed records
and nine related configurations plus adapter discriminators are new ordinary
synthetic fruit pass/log data, not random coverage or official suites.

11 configurations x 9 ordered fresh transactions = 99 measured pairs.
85 ordered-message equal; 14 unequal, explicitly in comparison.json.
Original native n1/quince,n2/QUINCE,n3/quince then final n3/quince; Rust
n1/quince,n2/QUINCE then final n2/QUINCE. Plum misses/fresh following positive
agree. Scalar cycle, mixed cycle and altered lychee cycle expose return-round
loss. Lowercase, repeated lowercase, identity trim, unchanged, failed-uppercase,
final-only and adapter controls agree in this bounded set. cycle/mixed_cycle
retain capture, immediately sequenced RHS/path and phase1,2,3,5 witnesses.
No phase4 witness is asserted (empty response; stage result still recorded).
Adapter URI/method/response status discriminators and native known answers pass;
all native seven stage results=1 and all Rust six outcomes=Continue. These
assertions are separate from failed behavioral equivalence. No interventions.
Raw stdout contains ordered public m_rulesMessages message/data and Rust
messages() message/logdata; normalized JSON preserves order and exact strings,
only separates transaction/stage metadata. No sorting/deduplication or value
rewriting. Native deterministic message projection needs no normalization.

Build: RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example
 t2150_pairs using a clean disposable source checkout and isolated target-pairs.
Native: g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs
modsecurity). Build logs retained separately. Both succeeded. Native installed
unmodified v3.0.17 reused, not rebuilt; runtime whoAmI in native stderr, versions
and official archive hash in versions.txt (matches Appendix A). Optional native
component inventory partial. No Cargo suites, Clippy or formatting run.

Reproduce: git clone --no-hardlinks /path/to/source /tmp/replay; git -C
/tmp/replay checkout --detach <SHA>; bash evidence/reproduce.sh /tmp/replay <SHA>
before; python3 evidence/compare.py. Run only in disposable source clone:
script adds client example, never modifies production. Installed pkg-config
modsecurity required. Input fixtures are shared physical files, not separately
copied Rust/native rules. physical-before.txt and inputs.sha256 retain inventory.

Scope limits: local isolated fixed synthetic fruit-label transactions only;
no traffic, corpora, policies, credentials, instrumentation or security testing.
No audit/error sink, persistence, concurrency, extensions, chains, ordering
repair or query-selection claims; no complete compatibility or safety claim.
Fresh transaction per row, rules loaded once per configuration; empty headers
and bodies, HTTP/1.1, response200; native explicit loopback endpoints12345/80,
Rust default connection. No connection-dependent rules in these fixtures.
