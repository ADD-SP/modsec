# T-2220 participating-Designer paired observations (BEFORE)

Author-support evidence by agent-5250; **not independent review or §5.1 evidence**.
Actual task workspace.base and measured Rust BEFORE: `cd21cd512eeef727eb708a4be38dfc74f6d7387b`.
The source was exported cleanly using `git archive SHA | tar -x -C /tmp/t2220-before`; only a source example client was added. No product changes or instrumentation. Production AFTER not yet requested/measured. Physical evidence/input directory `/tmp/t2220-pairs` is preserved across turns; binaries and disposable source checkouts live outside it.

## Scope and input provenance

Read full public discussions #1063 and #1061 through next_offset=null using read_discussion; public JSON is preserved. #1061 comment 7797267038 contains exact four-rule bytes and positive/negative transactions. `original1061.conf` preserves these bytes, setup and order. #1063 comment 7798749921 gives IDs, selectors, lowercase transformation, observable TX witnesses and positive/negative reduction, but not full four-rule action bytes. `reduced1063.conf` is an **explicit reconstruction**, with pass/log fruit msg, setvar name/value and `@rx .` TX witnesses; it is not claimed byte-identical to unavailable original source. `matrix.conf` adds literal/no-transform/altered-label/method/URI and phase-3/5 TX controls.

Both compiled clients read exactly the same physical `.conf` and `.tsv` files. No copied/similar per-engine rules. Cases use only local finite ordinary fruit-label pass/log transactions. Repeated keys, case-distinct equal-transformed keys in both orders, empty names/values, absent/empty sources, negative values-only, changed labels and positive-after-controls are included. The empty-name form contains a single-space name (literal space before `=sapote`), not an empty name; the query name is empty. Ten matrix transactions run in stated order as fresh transactions on a reused immutable ruleset.

Rust Request construction supplies method, URI, HTTP/1.1, content-type and body; native uses processConnection loopback endpoints, **processURI(uri,method,version)**, the same header and body, then public phases. Both execute request headers/body, response headers/body (default 200, no body), logging. Rust has no paired connection call. No intervention calls. Ordered snapshots p1/p2/final are cumulative retained messages, NOT match-count or independent case counts. Source client adaptation uses the earlier public checked-in source clients as a starting point and recompiles them, not archived executables.

## Measured BEFORE results

Both clients build and execute all three fixtures successfully. Original1061: 10 cumulative/4 final records per engine, no differences. Reconstructed1063: 10 cumulative/4 final records per engine, 10 cumulative/4 final differences. Matrix: 155 cumulative/72 final records per engine, identical ordered transaction/phase/IDs; 63 cumulative/30 final record differences. See comparison.json for every paired record. Identical IDs are not asserted to imply compatibility.

The reconstructed reduction observes on Rust vs native respectively:
- 221610 `ARGS_GET_NAMES:kumquat=kumquat` vs `ARGS_GET_NAMES:Kumquat=kumquat`;
- 221611 `TX:qn=ARGS_GET_NAMES:kumquat` vs `TX:qn=ARGS_GET_NAMES:Kumquat`;
- 221620 `ARGS_POST_NAMES:sapote=sapote` vs `ARGS_POST_NAMES:Sapote=sapote`;
- 221621 `TX:fn=ARGS_POST_NAMES:sapote` vs `TX:fn=ARGS_POST_NAMES:Sapote`.
Negative emits none. Phase-3 later TX name witnesses reproduce identity differences; phase-5 TX matched-value witnesses agree.

**Discriminating association control:** native bare transformed selector final message retains identity of the LAST equal-transform matching candidate. `KUMQUAT=one&Kumquat=two&kumquat=three` yields `ARGS_GET_NAMES:kumquat`; reversing gives `ARGS_GET_NAMES:KUMQUAT`. POST analogous. This is observed final metadata, not a claim about hidden iteration. Literal `ARGS_GET_NAMES:Kumquat` transformed control selects native first case-insensitive matching source identity (KUMQUAT in first order, kumquat in reverse), whereas Rust uses selector spelling Kumquat. Those four literal-control final differences are retained separately; they are not automatically within the bare-selector fix. No-transform control retains exact matching mixed-case identity and agrees. Altered Mango controls reproduce bare-name identity differences independently of Kumquat/Sapote.

Rust-only typed name projection assertions compare name bytes to effective argument keys after all phases for GET/POST/combined collections, and assert typed name keys are None. All pass. Raw HOST records retain actual values. These do not assert native typed readback parity, or correctness of rule metadata; rule effect and typed projection are distinct. Raw TX readbacks are Rust-only supplementary observations; paired later TX rules supply native-visible witnesses.

## Commands, environment, normalization

BEFORE exact executed source steps:
```
git archive cd21cd512eeef727eb708a4be38dfc74f6d7387b | tar -x -C /tmp/t2220-before
cp /tmp/t2220-pairs/client.rs /tmp/t2220-before/crates/modsec/examples/t2220pairs.rs
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2220-target cargo build --manifest-path /tmp/t2220-before/Cargo.toml --locked -p modsec --example t2220pairs
c++ -std=c++17 /tmp/t2220-pairs/client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2220-native
```
For each x=original1061,reduced1063,matrix run each client with `/tmp/t2220-pairs/$x.conf /tmp/t2220-pairs/$x.tsv`, stdout into `$x.before.raw` / `$x.native.raw`, stderr separately. Then `python3 compare.py`. Each compile and run exit was 0. Build logs separate from execution. Source provenance, locked Cargo checksum, scoped tool versions/settings in environment/origin records. No tests, Clippy, fmt, coverage or dependency admission check run/claimed by this measurement.

`bash reproduce.sh /clean/disposable/git/checkout FULL_SHA before` rebuilds from source against verified endpoint; extracts/copies must use clean task endpoint and same preserved files. No network transaction traffic; ordinary Cargo locked dependency resolution only. Source files, not binaries, are archived.

Native runtime `whoAmI()` and pkg-config report v3.0.17. Appendix A archive hash matches. 487 source/header/parser files compared equal to release archive; installed library hash equals supplied source-build library. See native-provenance.json/script. No changes to native source/library. No exhaustive build-tree reproducibility proof claimed.

Raw outputs are screened: fixed synthetic labels, loopback, fixed reproduction paths, compiler records and native nondeterministic generated transaction identifiers only. No full environment collected. Normalization decodes hex message/logdata fields; retains transaction label, snapshot phase, ID, message, data and record order. No semantic field stripped. Native generated unique IDs/timing appear only in separately retained raw stderr and are not used for message equality. No timestamps/random fields occur in structured MSG output. Phase integers (native 1) and Rust Ok(Continue) are recorded, not asserted equal across different APIs.

Limits: finite synthetic ordinary pass/log examples only; no exhaustive transforms/metadata/audit sink validation, malformed rules, corpus/suites, live traffic, persistent collections, other processors, performance, unsafe/Safety or acceptance claims. No product changes, credentials, interventions or instrumentation. Later AFTER measurement must retain endpoint provenance and these identical physical inputs; remaining discrepancies must not be hidden.

## Retention and current implementation follow-up

The full Designer package is retained here from artifact `2fc10ff2-a573-40d6-ac54-545abc176f7a` (SHA-256 `877b7e08a93ceda15332fff7b1c0179b55a2bdf056943addb70e2098029cecc9`). It includes source clients, same physical input/rule bytes, raw ordered observations, normalized records, commands, version/provenance records, and explicit limitations. `AFTER.md` is specifically the Designer's earlier measurement at `b5fd7616dd459f812f452df8d2efb03c9b64df58`; it establishes that this checkpoint fixed the public reduction but left equal-transformed identity differences. It is not evidence for the later implementation checkpoint.

The author subsequently changed singular retained context for bare GET/POST name selectors to select the last successful candidate, with a permanent duplicate/equal-transform test in the shared `request_fields` binary. This behavior change is checkpoint `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea` (format-only checkpoint `f36a5e8b0bda97c4c2f965647dda102846ace1ac`). Targeted Designer AFTER results are summarized below, but the raw/normalized artifact is not yet retained here, so the historical AFTER records above must not be treated as verification of the latest fix and the Gap remains open.

### Designer targeted AFTER report

Designer `agent-5250` reports a source-built Rust rerun plus recompiled installed native v3.0.17 on the same restored shared physical fixtures and five selected matrix rows at exact production endpoint `6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea`: 92/92 ordered cumulative message records agree; the previous 24 cumulative/12 final bare equal-transform identity and TX-witness differences are absent. Duplicate-identical positive, values-only negative, and altered-label controls agree; typed Rust readback checks are separate. Remaining 10 cumulative/4 final differences concern pre-existing literal-selector controls, not the bare-name adjustment. The measurement is participating-Designer author support, not independent verification; filesystem continuity across workspace restart is explicitly unavailable although fixture file bytes were restored and reused in the measured run. Raw and normalized current-checkpoint observations, clients, rules/input, commands, build logs and provenance are retained in `../t2220-after-evidence/` from artifact `d4a46bdd-16cf-4e19-8860-a2feee17f82c` (SHA-256 `ee1f673556542e80235b34c1c5a47a926ebf66737c3efad971883136c60e4e86`). The distinct literal-selector differences remain explicitly disclosed and are not full-matrix parity.
