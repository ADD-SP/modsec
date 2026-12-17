# T-2305 participating-author paired evidence: BEFORE

Measured by agent-5449, participating Engineering Designer, not independent review or independent conformance evidence. Product checkout untouched; no implementation commits.

## Endpoint and provenance
Task workspace.base and detached executing /tmp/t2305-before HEAD both equal 0bbfc0947bb4e63380303825fe3de875236be4b3. /workspace is not used for edits or measurement. Git detached worktree created from that exact task fork, not moving default metadata.

Public origin #1091 comment 7802410229 was read via read_discussion through next_offset=null; full body retained in public-comment.txt (SHA256 8ee7b8f8fbaedaacdd6b7e77096228fd52d61d0e374b0cd68d8b7b1712f40b00). prepare.py verifies all three exact public case-reduction directive lines occur in that body. public-lines.txt preserves those bytes. case-reduction.conf adds only SecRuleEngine On before the exact three lines. GET /orchard?CRATE=apricot is reproduced exactly. The public comment did not supply the complete historical file bytes; no claim of byte identity for unspecified surrounding configuration is made. Other public reduction transactions are separately labelled controls.

## Conditions
Each configuration and input list is a single physical file, read directly by both consumers. input-hashes.txt records SHA256, size, device and inode; these physical files will remain in /tmp/t2305-pairs/fixtures for AFTER, without regeneration. Shared cases execute in listed order, each in a fresh transaction on the reused configuration. Five configurations, ten transactions each. No network traffic, corpus, policies, interventions, security testing, instrumentation, credentials or persistent collections.

Native consumes URI via processURI(uri,"GET","1.1"); Rust consumes Request::with_uri(b"GET", uri). Both receive Host localhost, empty request/response bodies, response status200/HTTP/1.1, Content-Type text/plain. Native loopback connection endpoints127.0.0.1:12000 ->127.0.0.1:8080 are synthetic input only, not actual connections. Those endpoints are not selected by any rule. Rust process_connection is called using its default connection inputs. Phases1–5 are processed; snapshot after every phase. No body bytes are appended on either side. Rust response metadata is attached at construction; native immediately before response phase3.

Native uses unmodified installed public m_rulesMessages; Rust uses messages(). Ordered ID/message/logdata/tags are hex-encoded losslessly in raw TSV. Normalization only hex-decodes fields, preserving order, multiplicity, case and phase association. No nondeterministic fields are observed, so no timestamps/IDs are discarded. Native returns1 and Rust Continue are kept separately, not called equal HTTP statuses or intervention outcomes. Compiler/runtime versions and narrowly allowlisted build settings are in versions.txt; installed runtime identifies ModSecurity v3.0.17 (Linux), pkg-config3.0.17; source tar hash matches mission. Installed library reused, not independently rebuilt or byte-certified against release source.

## BEFORE actual observations
Both engines accept all five final configurations. Across250 paired cumulative message snapshots,145 equal and105 differ; snapshots are not distinct random cases or compatibility guarantees.

- Exact public uppercase: native86230 logdata ARGS_GET:CRATE, then86231. Rust86230 logdata ARGS_GET:crate;86231 absent. Lowercase positive: both86230 with ARGS_GET:crate. Nonmatch and fresh miss: no public-case messages.
- New labels CuRaNt, original stem, mixed actual CrAtE: native later phase2 witness87304 matches ARGS_GET:CrAtE; Rust has canonicalized crate and witness absent. Both unquoted uppercase keyword and lowercase keyword/quoted target reproduce it.
- Both hits: both perform2 actions in original-then-added order despite reversed query order. Trace native empty/ARGS_GET:stem/ARGS_GET:CrAtE vs Rust empty/ARGS_GET:stem/ARGS_GET:crate. Later87305 count2 confirms multiplicity, independently of the one retained87302 message.
- Duplicate added CrAtE arguments apricot/quince: both perform2 actions; physical spelling differs in last/trace/plural projection. Original plural case stem=apricot&stem=quince plus lowercase crate=apricot: both count3 and retain plural original stem/quince, while scalar last is crate. This is observable projection, not a claim about internal scheduling.
- Message-selector curant vs CuRaNt negative control agrees50/50 snapshots, so matching remains case-sensitive. Original-only and fresh transactions agree.
- ByTag uppercase-selector control has a separate pre-existing discrepancy: native preserves physical spelling, Rust retains selector ARGS_GET:CRATE.20/50 snapshots equal; do not attribute that to this future fix or broaden this scope.

30 assertion checks passed, including explicit checks that the known BEFORE discrepancy exists; assertion success is not compatibility success. Complete counts in before/comparison.json, decoded actual observations before/normalized.json, raw records before/*.tsv. No unit/integration tests, Clippy, formatting, full workspace or §2.1 intervention example were executed by this measurement client. Author owns product checks.

## Reproduce
From a disposable source checkout at the exact endpoint:

    bash /path/to/t2305-pairs/run.sh /path/to/checkout 0bbfc0947bb4e63380303825fe3de875236be4b3 /tmp/new-before

The script asserts HEAD, copies the retained Rust client into the disposable examples directory, compiles both clients from source, reads unchanged physical fixtures, and removes the temporary example. It does not execute archived binaries. For analysis, place results at <package>/before and run python3 analyze.py before. Do not regenerate fixtures when measuring AFTER; use the preserved files. prepare.py documents initial preparation and public-line verification only.

One preliminary ByTag fixture used an unquoted selector and Rust rejected syntax while native accepted. The final control uses quoted orchard, permitted by both existing APIs. Preliminary input and actual raw records retained under adapter-correction, excluded from final comparison counts. No production adjustment was made. Final sources built successfully and all final measurements completed. Build logs are distinct from assertions and comparisons.

## Limits
Only finite ordinary literal named ARGS_GET value pass/log behavior and recorded message fields are covered. No scalar-TX original replay, NAMES targets, RESOURCE, chains, captures, syntax-admission repair, external traffic, persistent state, error/audit sinks, bodies, concurrency, intervention or safety claim. No internal state is inferred except as explicitly observed through later rule messages. This is author evidence, not an independent acceptance/review decision.
