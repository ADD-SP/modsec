# T-2307 requested exact production AFTER

Participating Designer agent-5455 author evidence; NOT independent verification,
Safety, review or acceptance. No product edits or commits.

## Endpoints and reproducibility

BEFORE: actual task workspace.base 1e40bc75ac8961c8f5174e39a0794acd00ea228a,
previously measured by me; preserved original records reused, not rerun.
AFTER: 7ae2dc3370978aef3d25a5dcff2f13ff674617d0, clean disposable source
checkout /tmp/t2307-final-source; exact HEAD asserted before adding only an
untracked public client example. Tracked diff empty. No claim about b97450b or
any other later endpoint. Prior 14fec52 measurement is distinct, artifact
74f258c3-96f9-423a-8d4b-8d8aa5c7a95f, and is not this AFTER result.

Original physical files were absent after workspace replacement. Restored their
exact archived bytes from that artifact (SHA256
e623e142657d6e4b71e212bdb05635c1bf297841f314f884fdd99861f18803ab);
all 11 original manifest hashes verify. No cross-turn inode continuity claim.
Both rebuilt clients consumed the SAME physical files at
/tmp/t2307-final-after/pairs/{nested,flat,altered}/{rules.conf,inputs.tsv}.
No rule/input regeneration or separate per-engine copies.
Full original BEFORE provenance, public comment/fenced rule hash comparison,
request-only projection, unspecified historical facts and commands are retained
in pairs/REPORT.md and pairs/public-comment.md. Public full rule text is retained,
not asserted fully executed. These are the same disclosed request projections.

To reproduce AFTER: clean disposable clone at the exact AFTER SHA; extract this
source-only bundle; run:

    sh reproduce-after.sh EVIDENCE_ROOT DISPOSABLE_SOURCE

Script compiles clients from source using Cargo.lock and pkg-config modsecurity;
no archived executable. Rust public tx.messages()/tx_get; native public
m_rulesMessages and processURI(uri,method,version). Neither uses interventions,
private calls or instrumentation. Installed unmodified v3.0.17 runtime/version
is captured in each native raw file; environment.txt is a nonsensitive allowlist.

## Scope and check tracking

27 fixed rows: nested/flat/altered labels x nine transactions each. Ordinary fruit
pass/log/setvar rules, discriminating method control and literal/bare/no-match,
case/reverse/empty/fresh-transaction controls. Same immutable rules reused per
variant; fresh transaction for every row. No network, corpus, generated scenarios,
security work, credentials or interventions. No original §2.1 deny example run:
this assignment excludes interventions; owner retains that regression duty.

Build: `cargo build --locked -p modsec --example t2307_pair --manifest-path
/tmp/t2307-final-source/Cargo.toml`, inherited flags, source-local default target.
Native build: `c++ -std=c++17 pairs/native.cpp $(pkg-config --cflags --libs modsecurity)`.
These are client builds and public measurements, NOT product tests. Test, Clippy,
fmt, clean-cache build and Safety checks NOT performed. No replacement RUSTFLAGS
or cache deletion. Logs and exact script retained.

Normalization parses stdout fields preserving ordered messages, associations and
multiplicity. Only native stderr unique_id values are consistently mapped to
transaction-local tx-N; raw stderr retained. Native stdout exact equality with
original measurements is checked. Phase results are API-specific representations,
not equal numeric API values. Rust TX readout is not a native private-state probe;
action effects are compared through public retained message snapshots.

No general compatibility proof, independent finding, acceptance or Safety claim.
No claim for mixed/negated selectors, response metadata, chains, multiMatch,
other sizes/platforms or audit-log API. Existing indirectly reached typed header
bridge and compiled regex paths still require designated Safety scope/evidence;
no Safety testing or unsafe/private call was attempted here.

## Actual measured result

Both client builds exited 0; all six client runs exited 0; compare.py assertions
exited 0. Ordered retained messages equal native: BEFORE **6/27**, exact production
AFTER **27/27**. Non-target controls equal before/native/after **27/27**; selected
780205/780207 contexts equal AFTER/native **27/27**. The six prior 14fec52
780246 name-effect ordering discrepancies are absent on this exact endpoint.
All native raw stdout byte-identical to original reference runs; all 11 preserved
source/input manifest hashes verify. All configurations accepted (native LOAD 19;
Rust LOAD accepted); all native connection/URI/phase returns 1; Rust connection
and phase returns Continue. Rust final public TX trace reads seed for all 27.
These phase/read checks were separately asserted from comparison.json. Complete
raw and normalized ordered records, including intermediate TX trace messages,
are retained; assertion success is limited to these stated observations.

Historical pairs/REPORT.md describes BEFORE; root REPORT.md is authoritative for
this production AFTER. Files rust-production.* / native-production.* now refer
only to 7ae2dc3370978aef3d25a5dcff2f13ff674617d0 and this native rerun.
No rerun merely for publication packaging.
