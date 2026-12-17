# T-2307 participating-designer BEFORE evidence
Author evidence measured by agent-5455, not independent review, Safety, or acceptance.

## Endpoints and commands
Actual task workspace.base from get_task T-2307 and measured disposable source HEAD:
1e40bc75ac8961c8f5174e39a0794acd00ea228a.
Clean local source clone at /tmp/t2307-before, no product edits; sole untracked
example t2307_pair.rs is the client.rs source in this bundle.
Installed, unmodified native reference: pkg-config 3.0.17, runtime
ModSecurity v3.0.17 (Linux). Environment allowlist in environment.txt.
Tarball hash verified as the task's supplied expected hash.

Compiled source, never archived executables:
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native
CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example t2307_pair --manifest-path /tmp/t2307-before/Cargo.toml
Both builds succeeded. Full bounded build logs retained.
Run each compiled client with identical physical /tmp/t2307-evidence/VARIANT root;
native and Rust read that root's rules.conf and inputs.tsv, not client-generated
or copied rules. See reproduce.sh for portable commands (source-owned target
directory there). This is a client build/measurement, not product test/Clippy/fmt.
No product regression suite or original section 2.1 disruptive example was run.

## Public provenance and exact scope
Read all #1098 discussion items through next_offset=null with read_discussion.
Full public comment #7802548330 is public-comment.md. Public fenced
rules.conf and inputs.tsv bytes extracted directly from that complete body and
verified by deterministic extraction in setup.py:
rules fc5569fc5c83466ba97f0bc6824d08f8c1ffd628d2f71ba360fcfee6bdb8e979
inputs 69297ec6341aa5ff6e3de66b8eca6c26785d2d3d40295f19174bc2b4ca5d3934
These identify extracted public fences, not absent historical physical bytes.

To remain inside request-only assignment scope, executed a disclosed projection:
retain exact public request single-positive selector lines 780205/780207 and
effect snapshots 780244/780246, resets, method, bare-value/bare-name,
literal and no-match literal controls; remove response lines, body directives,
and mixed-selector reset/rule/effect 780210/780211/780250.
The full original public rules are preserved but NOT executed. Accordingly this
does not claim to reproduce the full prior response/mixed observation.
The nine public input rows are unchanged in nested and flat. Flat replaces only
((Salak)) with Salak in the same projected configuration, as publicly specified.
Altered uses flat with Salak/salak/SaLaK -> Durian/durian/DuRiAn,
Sapote/sapote -> Rambutan/rambutan and Feijoa/feijoa -> Pear/pear.
The final altered fixture was refined before preservation to avoid colliding
with the public no-match literal X-Lychee. Final altered was remeasured on both.
Every other rule ID, message label and phase is unchanged.
No unspecified historical native log IDs or historical inode continuity asserted.

GET /fruit-conformance HTTP/1.1. Connection 127.0.0.1:1234 -> 127.0.0.1:80.
Process connection, process URI (native uri,method,version order), request headers,
stop after phase 1. No bodies or response data; fresh transaction for each row,
one reused ruleset per configuration/client. Read public Rust tx.messages(),
tx.tx_get and C++ tx.m_rulesMessages. Every method-control retained message is
/fruit-conformance|GET, discriminating native argument order.
No intervention querying, private/unsafe calls, instrumentation, failure
induction, corpus, traffic, credentials or security research.

## Actual observations versus assertions
Both engines load all three configurations: native return 19; Rust succeeds.
All 27 native connection/URI/phase1 returns are 1; all 27 Rust connection/phase1
returns are Continue. These distinct API returns are preserved, not claimed
equivalent to interruption status or queried as such.
comparison.json contains every paired ordered rule ID/message/logdata record.
*.raw retains outputs; normalized JSON parses semantic fields without changing
names, values, order, or rule/transaction associations. Native stderr is preserved
unaltered; normalized.stderr replaces each native unique_id consistently with
tx-N within that configuration's run. No other raw field is rewritten.

Controls' ordered messages agree 27/27; complete ordered messages agree only 6/27
(absent and fresh in each variant). Focused selection/effects agree only 6/27.
For positive nested/flat:
native 780205 REQUEST_HEADERS:X-Salak=salak;
native 780244 seed/REQUEST_HEADERS:X-Salak:salak/REQUEST_HEADERS:x-salak:feijoa/REQUEST_HEADERS:X-Salak:salak.
Rust has no 780205 retained message and 780244 is seed.
Native 780207 REQUEST_HEADERS_NAMES:X-Salak=x-salak;
native 780246 seed/REQUEST_HEADERS_NAMES:X-Salak:x-salak/REQUEST_HEADERS_NAMES:x-salak:x-salak/REQUEST_HEADERS_NAMES:X-Salak:x-salak.
Rust has no 780207 message and 780246 is seed.
The value-negative row still matches native selected NAMES, while selected VALUES
do not match. Do not misclassify this as a negative-control failure.
Asymmetric and reversed rows preserve distinguishable paired values in native
effects. Altered labels reproduce the same missing selection/effect family.
These are observed differences, not only an assertion over return values.

## Limitations
Finite ordinary synthetic pass/log/setvar inputs only; no general compatibility,
safety or independent-verification claim. No audit-log API comparison; original
server logs retained separately. No response, mixed selectors, parser rejection,
network, original disruptive example, concurrency or uncommon byte behavior.
AFTER remains pending concrete exact-production-checkpoint request.
Physical final rules/input/client files are preserved for AFTER; setup.py is
only provenance/reconstruction, and must not be rerun between paired endpoints.
