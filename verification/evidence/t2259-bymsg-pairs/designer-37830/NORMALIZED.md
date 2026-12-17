# T-2259 requested target identity normalization AFTER

Measured by agent-5339, participating Engineering Designer, NOT independent.
Latest measured endpoint: cdc5f37546c4a664975da0373c4e46ad89512a11.
Prior requested endpoint: 04cfd41ecb239bd920034a161ada9fec6e5da1de.
Original BEFORE actual task workspace.base: d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.
Earlier records retain their original provenance. This report supersedes the
message-identity residuals in FIXED.md only; it does not erase the load residual.

## Observed results

24 preserved ordinary fruit pass/log configurations, six ordered transactions
per accepted configuration and five public phase snapshots per transaction.
Native accepts18/Rust19; both accept18. All 540 common-accept snapshots now agree
in ordered rule ID, message text and logdata. Prior04cfd41 had510 equal/30different.
All expected message and API-specific phase-return assertions pass on both.
These assertion outcomes are distinct from the load comparison: upper-single
still disagrees (Rust accepts; installed v3.0.17 rejects).
Exact residual directive: `SECRULEUPDATETARGETBYMSG 'BeRrY' 'ARGS_GET:tray'`.
Native rejection says expecting a variable at the single-quoted target.

The previous key-case-miss (`ARGS_GET:TRAY`) and collection-lower (`args_get:tray`)
now both expose native canonical identity `ARGS_GET:tray`, including subsequent
TX readback witness messages. Added-transaction phase1 updated rule83502 has
logdata `1|ARGS_GET:tray|empty/ARGS_GET:tray` on both. The preserved mixed/upper/
lower directive/family/selector variants and message-case/no-hit controls remain
in metadata.json and fixtures; none were regenerated or changed for this run.
Native normalized records exactly equal those at04cfd41 for all24 configurations.
No complete-compatibility claim, and no claim that successful assertions excuse
upper-single loading disagreement.

## Method, commands and preservation

Fresh disposable detached source checkout /tmp/t2259-normalized at exact endpoint;
only public consumer client.rs added there as an example. Primary product checkout
untouched and clean. Fresh Rust consumer build `RUSTFLAGS='-D warnings' cargo build
--locked -p modsec --example t2259_pairs` PASS. Fresh native C++17 build with
`-Wall -Wextra -Werror` and `pkg-config --cflags --libs modsecurity` PASS.
No product tests, Clippy, formatting or coverage run by this designer.

Host reset removed earlier scratch; restored source-only artifact
 d962357f-07bd-4435-afaa-0ad6721915bc unchanged, then verified inputs.sha256.
No cross-turn inode continuity claimed. Both clients read the SAME physical
fixture .conf and .tsv paths in this run, listed in physical-normalized.txt.
Preserved original BEFORE and intermediate records are included without reruns.
No archived executable used. Runtime reports installed public v3.0.17; this is
not independent binary certification. Only nonsensitive allowlisted versions,
commands and paths collected. No instrumentation, intervention calls, network
traffic, security research, corpus, Safety work or product edits.

From extracted evidence directory, without regenerating fixtures:

```sh
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-normalized cdc5f37546c4a664975da0373c4e46ad89512a11
bash run.sh /tmp/t2259-normalized normalized /tmp/t2259-normalized-bins
python3 compare.py normalized
```

Raw ordered observations and build logs: raw/normalized; exact endpoint printed
in raw/normalized/endpoint.txt. Normalized comparison: comparison-normalized.json;
summary-normalized.json separates load and message comparisons. compare.py exit0
means report generation succeeded, not compatibility. Public API observations
use Rust tx.messages(), native tx.m_rulesMessages and processURI(uri,method,version).
Normalization preserves transaction, phase, message ordering and association;
return conventions have separate assertions. All public-example provenance from
prior reports remains preserved; no public discussion or historical measurements
repeated solely for this delta. Scope limited to these fixed benign synthetic
inputs; no general compatibility proof.
