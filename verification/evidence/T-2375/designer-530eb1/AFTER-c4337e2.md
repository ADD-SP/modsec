# T-2375 paired author evidence: first AFTER

Measured directly by participating Designer agent-5623, NOT independent evidence.

Rust exact checkpoint c4337e267138c1c507d9a680ee4639b8b5da54aa, disposable `/tmp/t2375-after`, verified empty initial git status. BEFORE/reference provenance remains as documented in REPORT.md: task actual fork 4b6b4aca75ef15dcb07c9f17d38714fdceebdb67; installed unmodified ModSecurity v3.0.17 public consumer. No BEFORE or native measurements repeated for packaging.

## Results

31 original configurations rerun through Rust public API. Rust accepts 22, reference accepts 18. All 18 commonly accepted configurations have identical ordered public message records at all 360 transaction-phase snapshots. These are not 360 independent cases. Four load differences remain:

- `public-multi-single`, `altered-multi-single`, `single-tab`: Rust accepts, native rejects, unchanged from BEFORE. Multiword fix explicitly pending at this checkpoint.
- **New regression** `absent-label-double`: Rust accepts `SecRuleUpdateTargetByMsg "" ARGS_GET:hamper` with an absent-msg source rule; native rejects line7. BEFORE Rust also rejected. Raw accepted Rust messages and reference parser outcome retained. Do not call checkpoint fully compatible.

The four former empty-single admission differences now agree on load and all observed messages: `public-empty`, `absent-label-single`, `absent-original-single`, `empty-selector-near-empty`. The absent-msg original-hit discriminator still executes source rule863102 with empty message then TX readback rule863103 on all four transactions. Added-target empty-single cases do not activate these rules; method/URI controls do. Thus absence of added-target effect is observable, not assumed inert behavior.

Original analyzer fails its negative control assertion `('absent-label-double', 'rust')`; exact traceback retained in after-analysis.txt. `observe.py` extracts all normalized results without compatibility assertions, explicitly labels assertions not evaluated; no failure is suppressed or recast as passed. after-comparison.json and after-normalized.json contain full observed results, after/*.stdout and *.stderr are raw ordered records. All prior controls/limitations in REPORT.md continue to apply. Build passed separately; no product tests/Clippy/fmt/safety claims by Designer.

## Physical continuity and reproduction

Upon resuming, this workspace lacked the prior `/tmp/t2375-pairs` physical directory. Restored original source-only archive `0c7969b6-e903-477a-b73a-b61d2026e25d` (SHA256 5f271a0cf1f19cd426b4cb77e9467e16113223c1ae25cc01f6a16f9a1d01fbb5). Verified ALL 33 input/fixture hashes match historical physical-inputs.json. No historical inode continuity claimed across the workspace reset. Both original BEFORE consumers opened identical shared physical inputs; AFTER uses their exact archived bytes restored at identical paths. Retained original physical-inputs.json unchanged; recorded fresh inode/device in after-restored-physical-inputs.json. run.py checks the appropriate historical/restored manifest. No input regeneration, edits or copying into per-client variants.

Reproduction: extract archive into /tmp; create detached clean source worktree at the exact SHA above, then `bash /tmp/t2375-pairs/reproduce.sh /path/to/worktree /tmp/new-t2375-results` compiles both consumers anew against the same fixture files. To repeat only this AFTER: copy client.rs to crates/modsec/examples/probe2375.rs in the disposable worktree; run `cargo build --locked -p modsec --example probe2375`; run `python3 /tmp/t2375-pairs/run.py after /path/to/worktree/target/debug/examples/probe2375` (remove existing after outputs for intentional repetition). `python3 .../analyze.py after` reproduces the negative-control failure; `python3 .../observe.py after` regenerates observational normalized records. All sources, commands, raw logs and allowlisted version settings retained. Installed reference library hash still matches BEFORE. No product edits, instrumentation, intervention calls, traffic, credentials or binary tools archived.
