# Author paired evidence: corrected shared no-space fixtures

Participating Designer agent-5258 measured these new fixtures only; NOT independent evidence. Earlier 13 configurations were not replayed. Original public fixture remained unavailable; this is the author's disclosed reconstruction, not its recovery.

Endpoints: BEFORE actual task workspace.base 42f2c8a8056f3a69dced3375b68fd8c13b395bfe; AFTER requested checkpoint 5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6. Disposable detached local worktrees, cleanliness checked. Product /workspace untouched. Measurements consume exactly one shared physical inputs directory for all three clients, with hashes retained. Paths /tmp/t2224-5c361-paired; archival preserves bytes, not inode continuity if workspace recreated.

## Observed behavior, not assertions

Native installed unmodified v3.0.17 accepts both files. Rust BEFORE rejects both with Unsupported. Rust AFTER accepts ordinary rules.conf, rejects multimatch.conf with explicit Unsupported. This is a remaining load difference, not multiMatch parity.

Ordinary rules.conf: seven transactions. Six equal ordered message projections (ID/message/logdata/tags), including original-only, added-only, neither, multiple-added, absent-added and unrelated count-control. BOTH is different: native logdata `ARGS_GET:added=pear|TX:fruit=pear`; Rust `ARGS_GET:added=pear|ARGS_GET:added=pear`. Both have one message 31982, message quince-ledger, tag orchard-target. This proves current ordered MATCHED_VARS round-trip is not compatible in this case. These are actual public messages, not an internal ordering claim.

Native multiMatch: four transactions, counts 1/1/2/0 in file order. Rust does not execute them because it rejects their complete ruleset. No transaction parity inferred.

Native all stage returns connection/URI/headers/body=1; Rust ordinary headers/body=Continue. Their public APIs differ; values are retained, not compared as literal equal numbers. All messages kept in emitted order. Rust version/revision available (orchard-v1/7), native client does not extract those fields; no cross-engine equality claim for them. No intervention API calls, network, instrumentation, safety or security work. Only finite ordinary fruit pass/log.

## Reproduction and checks

`REPO=/path/to/source sh reproduce.sh` from extraction directory (needs two absent worktree directories). It compiles both Rust clients from preserved source with path dependencies in detached clean source checkouts; same shared physical rules and TSV inputs; C++ pkg-config modsecurity and public processURI(uri,method,version)/tx.m_rulesMessages, Rust tx.messages(). `python3 compare.py` regenerates normalized.json/comparison.json from saved raw records without re-execution. Only normalization: Rust Option/string/byte arrays become equivalent text/list; ordered records remain. Raw outputs preserved. No nondeterministic fields collected.

Build: BEFORE `cargo build --locked -p modsec --lib` succeeded. Initial direct-rustc client linkage failed because exposed target lacked dependency artifacts; failure log retained and not treated as engine failure. Fixed by external standalone Cargo path client, `cargo run --offline` succeeded at each endpoint. External client locks retained; reproduction first resolves their own manifests from copied source lock, offline. These are measurement client build+execution checks, not regression tests. No tests, Clippy or fmt executed in this assignment. Version allowlist only in versions.txt: rustc/cargo, C++ compiler, pkg-config version/flags, official archive SHA256, runtime whoAmI. No environment dump.

Source-only archive contains sources, fixtures, endpoint/build/client/raw logs, normalized/comparison JSON, version records and commands; no tools/binaries, caches or product edits. Exact inputs limited to requested new files; changed-label and broader controls from earlier evidence not rerun, not claimed here. Finite projections do not establish general compatibility.
