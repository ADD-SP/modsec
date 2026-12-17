# T-2224 participating-design paired evidence — BEFORE

This is author-side participating Designer evidence, **not independent review or verification**. Product code was untouched. Rust was built from a new clean detached source worktree at the actual task workspace.base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`. Native is the installed unmodified public v3.0.17, identified by both pkg-config and ModSecurity::whoAmI; appendix-A source tar digest matches. No instrumentation, intervention calls, external traffic, credentials, official/security corpus, fault injection or safety testing.

## Public provenance
Read all 124 discussion entries of PR #938 through next_offset=null using read_discussion. The cited public comment #7797428614 describes `scalar-update-unsupported.conf` and TX.fruit / ByMsg / addon / quince-ledger, but does not include that file's exact contents. The original fixture is **unavailable in the public comment**. These are disclosed-label reconstructions, not a claim to reproduce the missing file verbatim. No archived client or archived fixture was recovered. Public comment text is retained separately as artifact `7e2f59e8-d870-422a-9ba3-f7239a45f3f3`.

## Inputs and measurements
13 immutable physical files in fixtures/, each loaded once by each client; eight ordered independent POST transactions per accepted file. Both clients read these very same files and inputs.tsv, not generated equivalents. Query strings are passed through processURI(uri,"POST","1.1") natively and Request::with_uri(...).with_protocol(...) in Rust. No explicit host argument synthesis. Each client processes request-header and request-body phases in order and reads public messages afterward. Phase1 seeds TX.fruit from ARGS_GET.seed; phase2 evaluates the target, writes selected metadata to TX and logs readback; an unrelated count rule logs ARGS_GET count. Body is empty; no response/logging phase or intervention query is called.

Raw stdout uses TSV, hex-encoding only message/msg-data/tag/version/revision strings losslessly. Native stdout reports processURI, processRequestHeaders and processRequestBody integers separately; Rust stdout reports typed Results. Successful native return 1 is **not** compared numerically to Rust Continue and is not an intervention result. All completed native calls returned 1; all completed Rust calls returned Ok(Continue). Ordered message projections include rule ID, expanded msg/logdata, tags, version, revision. Full native default warning logs are retained separately, with their original nondeterministic transaction IDs; comparison does not assert rendering, source attribution or timestamp parity. The normalized JSON losslessly decodes the selected fields, preserving fixture/transaction/message order. Assertions are reported separately from cross-engine agreement.

## BEFORE findings
Native accepts all 13 configs (104 transactions); Rust accepts six (48 transactions). All 48 jointly executable ordered message projections agree. The seven Rust-rejected files are scalar-msg, scalar-dot-msg, scalar-allargs-msg, scalar-msg-multimatch, scalar-id, scalar-tag, scalar-count-msg. These are unavailable Rust transactions, not runtime differences. Reasons are retained in raw/normalized records. Ordinary named ByMsg scalar additions are the narrow production target; broader scalar Id/Tag/count observations are bounded controls, not implementation requirements inferred here.

Native scalar-msg discrimination:
- original-only: 87101/87102 data `TX:fruit|quince|quince`.
- added-only: 87101/87102 data `ARGS_GET:addon|quince|plain`.
- both: addition wins; data `ARGS_GET:addon|quince|quince`.
- multi-hit: ordinary rule logs one addon hit; counts record 3 query fields.
- neither, changed key and fresh absent: no 87101; readback `||plain`, `||plain`, `||` respectively.
- changed or absent msg label bypasses update: added-only has no target hit, retaining original-only behavior. Native and Rust agree on all eight requests for these bypass controls.
- with multiMatch,t:lowercase,t:uppercase, native both logs TX:fruit then ARGS_GET:addon; repeated matches log TX:fruit, addon, addon; subsequent readback keeps last addon metadata. This observation is confined to the measured pipeline, not arbitrary multiMatch support.
- native accepts count addition but it cannot match @contains quince; the unrelated count rule still reports 0/2/3 correctly. No claim the count addition should become supported in this slice.
- existing argument-original ByMsg/Id/Tag controls all load on both and all ordered message records agree; changed-key input specifically exercises basket original while addon is absent.

152 explicit per-engine per-transaction matched-message-count assertions pass. These assert the observed ordinary discrimination, independently of comparator equality; they are not 152 compatibility cases. No complete compatibility claim.

## Reproduction
From repository containing the base object, create a detached clean worktree:
`git worktree add --detach /tmp/t2224pairs/before 42f2c8a8056f3a69dced3375b68fd8c13b395bfe`
Extract this source-only evidence into /tmp/t2224pairs (or equivalent matching layout); retain the supplied physical files. Do not regenerate them to claim exact replay.
```
c++ -std=c++17 -O2 /tmp/t2224pairs/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224pairs/native
cargo build --locked --offline --manifest-path /tmp/t2224pairs/client/Cargo.toml
mkdir -p /tmp/t2224pairs/raw-native /tmp/t2224pairs/raw-before
for f in /tmp/t2224pairs/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 /tmp/t2224pairs/native "$f" /tmp/t2224pairs/inputs.tsv > /tmp/t2224pairs/raw-native/$n.tsv 2>/tmp/t2224pairs/raw-native/$n.stderr
 /tmp/t2224pairs/client/target/debug/t2224-pairs "$f" /tmp/t2224pairs/inputs.tsv > /tmp/t2224pairs/raw-before/$n.tsv 2>/tmp/t2224pairs/raw-before/$n.stderr
done
python3 /tmp/t2224pairs/compare.py before
```
Initial Rust build used `cargo build --offline` after copying repository Cargo.lock: Cargo pruned unrelated workspace package entries and added this source-only client package. Registry package/version/checksum sets were unchanged. The resulting client Cargo.lock is supplied for subsequent --locked reproduction. Offline requires already cached dependencies; omit --offline if unavailable (no production dependency changes).

Build tracking: C++17 -O2 pkg-config build passed; Rust dev-profile offline client build passed at exact base. Initial compile logs retained. No product test suite, Clippy or formatting run is claimed for this evidence-only assignment. Product tests/checks belong to the implementer. Versions/config defines are a narrow nonsensitive allowlist, not a process environment dump.

## Limits and AFTER
No original private fixture, ARGS_POST body-source test, chains, exclusions, pattern selectors, other transformations, response/audit behavior, plural metadata, security policy or unsafe assessment. Source-line differences/default native log wording are not compared as compatibility evidence. AFTER must rebuild Rust in a separate disposable checkout of the author's exact production checkpoint, using the exact same preserved physical input files; native records need not be rerun for mere packaging. Inputs and source files remain at /tmp/t2224pairs across turns.
