# T-2363 participating author paired evidence — BEFORE

This is participating Engineering Designer evidence, NOT independent verification, Safety evidence or review approval.

## Endpoints and provenance
- Rust task workspace.base and clean detached source checkout: `19b83067a44942d5eef2a3ae6096c769fc1c2b11` (`/tmp/t2363-before`). Product checkout untouched. A temporary example was added only to disposable source after checkout. Normal warmed Cargo/cache reuse; not an uncached build claim.
- Native installed public unmodified ModSecurity v3.0.17, pkg-config + runtime `whoAmI`; source-built C++17 consumer. Reference was not rebuilt or independently byte-certified. Appendix A tar checksum verified; versions.txt records narrow allowlisted environment only.
- Read #1111 discussion completely (next_offset=null), full comment #7805666379 saved. Exact fenced `header-order-minimal.conf` extracted from full comment body; SHA256 `0f24fb5cd635b5cc2a91c810ec433289a2073f0edb8f1e4d0064b26927192eaf`. POST /grove and ordered X-QUINCE/X-Quince=rambutan follow public prose. HTTP version1.1, all later rows/variants and empty bodies are explicit local choices; no unavailable historical bytes claimed.
- BOTH clients read the same physical config and TSV files under inputs/. Before/after SHA256 and inode receipts match; files stay physically preserved for AFTER. No copied/similar per-engine rules.

## Actual BEFORE findings
Both accept8/8 configs. Each runs18 fresh ordered transactions per config, 144 transactions per engine, 288 cumulative phase1/2 message snapshots:228 equal,60 different. This is finite characterization, NOT random-case count.

Exact public upper-first input gives native phase2 IDs954002,954003 versus Rust954002,954004. Native trace `start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE`; Rust reverse. Reversed input also differs, and the public downstream rule observes the difference. Count2 agrees. Same phenomenon for Peach/Plum, bare/quoted operands, original+added coexistence, three case-distinct occurrences and mixed hit/miss. No inference about generic internal traversal/root cause is made.

Single hits preserve actual header spelling on both. Repeated same casing and mixed hit/miss pairs count correctly; missing/nonmatching/empty, original-only, message-case-mismatch and final fresh-transaction controls agree. Original+added count includes initial scalar match and retains TX:kernel first. Later phase2 TX witness exposes count/path. Public method and URI witnesses confirm processURI argument order. Every cumulative record includes ordered rule ID, message, logdata and numeric severity; no message text normalization. Phase return records preserved separately and NOT equated to HTTP/intervention outcomes. No intervention calls.

## Observations versus assertions
`before/summary.json` and `differences.json` compare actual ordered messages. Raw `.raw` records hex-encode message/logdata losslessly; `.normalized.json` decodes the known synthetic text; no nondeterministic fields are collected. `assert_controls.py` separately checks finite characterization invariants (count, message retention, severity, method/URI, fresh reuse); passing those assertions does NOT mean all behavior agrees. Native public m_rulesMessages and Rust tx.messages() are actual host observations, not internal instrumentation.

## Reproduction and scope
Run `bash reproduce.sh /path/to/repo 19b83067a44942d5eef2a3ae6096c769fc1c2b11 before-repro` from this extracted directory. This compiles both clients from sources and preserves new raw/normalized output. Build command, endpoint, physical receipts, source clients, locked Cargo dependency list and raw outputs are retained. `prepare.py` documents initial generation ONLY: do not rerun it on preserved final inputs because extra discriminating rows were added after generation. Inputs themselves are authoritative.

No official suites, CRS, corpus, network, unsafe testing, instrumentation, credentials, real policies, audit/error-sink equivalence, interception or intervention evaluated. Only local ordinary synthetic fruit pass/log data. Native full collection readback, response phases, persistence, concurrency, broad selectors and separate #1108 query residual are outside measured scope. No production edits or test changes here. AFTER will only run upon concrete exact production checkpoint request, reusing preserved files.

# AFTER and combined result (2026-12-17)

Requested exact production checkpoint: `012d0555bdeef618d4fee5231ad2e57694a198af`. A clean detached source worktree `/tmp/t2363-source.3IxseY` was created from this commit, verified by git, with only the unchanged temporary public client added under examples. The actual generated checkout path is recorded below. Primary product files were untouched. No instrumentation, test-suite edits, intervention calls or implementation commits.

## Physical restoration disclosure
The prior turn's `/tmp/t2363-paired` directory did NOT survive the workspace replacement. The BEFORE source-only immutable archive `da69f134-b6a4-4d77-a7c0-a73bf951843c` (SHA256 `df6bbc77eb2172743a294d60f803c3b60572e5f8df91ffcfb61a71e2b2f1ba1f`) was restored without running prepare.py. All input SHA256 receipts match BEFORE byte-for-byte. Both AFTER clients read the exact same restored physical config/TSV files, whose inode and hash receipts remain unchanged across AFTER execution. Cross-turn inode continuity is NOT claimed; the earlier statement that files would stay preserved describes the intention, not the actual resumed environment. Identical historical bytes and within-run physical sharing are verified.

## Measured AFTER
Both engines accepted all 8 configs. 18 transactions per config per engine (144 transactions each), two cumulative phase snapshots per transaction: **288/288 ordered message snapshots agree**. Previously 60 differed; now all 60 agree. Native `.raw` records are exactly byte-identical to BEFORE, independently checked by compare_endpoints.py; stderr contains nondeterministic native unique IDs/times and is retained raw, not used for equivalence. All 3344 finite control assertions pass separately; this is not the compatibility assertion itself.

Exact public upper-first case now retains phase2 IDs 954002,954003 and trace `start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE` on both. Altered Peach/Plum labels, bare/quoted operands, reversed input ordering, three mixed-case occurrences, same-case repetitions, mixed hit/miss, original scalar plus added header, missing/nonmatch and fresh/later-TX witnesses agree in all measured records. Message identity, ordered ID, message text, logdata bytes and numeric severity are compared. Load status and phase-return records remain in raw files; Rust typed phase results and native integer return values are not asserted numerically equal, and no HTTP/intervention result is inferred.

## Check ledger and reproduction
- Rust BEFORE build: `cargo build -p modsec --example t2363_paired --locked --manifest-path /tmp/t2363-before/Cargo.toml`, base `19b83067a44942d5eef2a3ae6096c769fc1c2b11`, dev profile; successful prior-turn execution, raw observations retained. The original build log was not in BEFORE archive; no claim of preserved log.
- Rust AFTER build: same command through reproduce.sh against exact checkpoint detached worktree, dev profile; PASS, after-rust-build.log. Cargo settings inherited; normal warmed/shared cache reuse, NOT an uncached build.
- Native AFTER build: `c++ -std=c++17 clients/native.cpp $(pkg-config --cflags --libs modsecurity) -o native` (absolute paths supplied by script); PASS, after-native-build.log. Runtime `whoAmI` confirms installed v3.0.17. Unmodified installed public library, not a rebuilt or independently byte-certified installation.
- Measurement/controls AFTER: `bash run.sh <checkout> after; python3 analyze.py after; python3 assert_controls.py after`; PASS for collection and finite controls; actual comparison 288/288. `python3 compare_endpoints.py`; PASS for endpoint, preserved byte inputs, within-stage physical continuity and unchanged native observations.
- Product unit/integration tests, Clippy, rustfmt and §2.1 original regression: NOT RUN by this Designer; owned by author/independent roles. This evidence does not substitute for them or independent verification.
- Reproduce from extracted directory: `bash reproduce.sh /path/to/repo 012d0555bdeef618d4fee5231ad2e57694a198af after-repro`. No preparation/regeneration is necessary. Keep BEFORE/AFTER evidence directories intact. Native links via pkg-config, Rust source is compiled locally from the supplied client; no archived executable or target artifacts included.
- after-versions.txt records only compiler versions, pkg-config version/flags, kernel architecture and official source tar hash; matches prior narrow versions.txt exactly. No full environment, credentials, cache settings or secret values collected.

Limitations remain the BEFORE scope. This participating author evidence establishes agreement only for these finite ordinary synthetic pass/log inputs; not broad compatibility, independent review, unsafe/Safety evidence, audit/error-log equivalence, query residual closure or acceptance. No corpus/network/security work performed.
