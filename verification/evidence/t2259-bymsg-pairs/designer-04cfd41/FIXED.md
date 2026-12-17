# T-2259 requested 04cfd41 author comparison

Measured by agent-5339, participating Engineering Designer; NOT independent.
This is the latest endpoint report; prior endpoint records remain unmodified.
BEFORE actual task workspace.base: d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.
AFTER: 04cfd41ecb239bd920034a161ada9fec6e5da1de.
Clean disposable detached checkout: /tmp/t2259-fixed. Endpoint independently
printed in raw/fixed/endpoint.txt; build output identifies that source directory.
Primary product unchanged. Only public consumer source added in disposable copy.

## Actual result

24 preserved configurations. Native accepts18; Rust accepts19. Original BEFORE
native18/Rust5. Thirteen original load differences repaired, but upper-single
is now accepted by Rust and rejected by installed native. Exact directive:
`SECRULEUPDATETARGETBYMSG 'BeRrY' 'ARGS_GET:tray'`.
Native reports expecting a variable at single-quoted target. This is a loading
mismatch irrespective of Rust's successful transaction assertions.

Both accept18 configurations, six ordered transactions each, five public phase
snapshots per transaction. 510/540 common-accept snapshots agree,30 differ:
- key-case-miss (`SecRuleUpdateTargetByMsg BeRrY ARGS_GET:TRAY`): native
  updated rule83502 logdata `1|ARGS_GET:tray|empty/ARGS_GET:tray`, Rust
  `1|ARGS_GET:TRAY|empty/ARGS_GET:TRAY` for added transaction at phase1.
- collection-lower (`SecRuleUpdateTargetByMsg BeRrY args_get:tray`): native
  same canonical-family output; Rust `1|args_get:tray|empty/args_get:tray`.
Both differences also reach later public TX readback witness messages. Public
matching does occur; this is observable name spelling, not a hit/miss claim.
Native expected message assertions all pass. Rust expected message assertions
fail for those two configurations; all API-specific phase-return assertions pass.
Expected assertions and actual normalized behavior are separately recorded in
comparison-fixed.json. compare.py exit0 only means report generation succeeded.
No complete-compatibility claim. No product tests, Clippy, formatting or coverage
run by this designer. Fresh locked public Rust consumer build with
RUSTFLAGS=-D warnings PASS; fresh native C++17 -Wall -Wextra -Werror build PASS.

## Reproduction

From extracted evidence directory (do not regenerate fixtures):

```sh
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-fixed 04cfd41ecb239bd920034a161ada9fec6e5da1de
bash run.sh /tmp/t2259-fixed fixed /tmp/t2259-fixed-bins
python3 compare.py fixed
```

Raw ordered records and separate build logs: raw/fixed. Both clients consumed
identical physical fixture .conf/.tsv paths in this run. Host reset lost earlier
/tmp files; original archive2f202f3f-626a-45a4-8763-5b640146ddce restored unchanged,
all input hashes verified. No cross-turn inode continuity claimed. Physical file
identities: physical-fixed.txt; allowlisted versions: versions-fixed.txt.
Sources hashes: sources-fixed.sha256. All BEFORE inputs, raw and normalized
records retained; earlier intermediate measurements remain labelled with their
own endpoints. No archived executable used. Native installed unmodified public
v3.0.17 is runtime-reported, not independently byte-certified. No instrumentation,
intervention calls, security testing, corpus, network traffic or Safety work.

Public #1078 discussion reread completely (five items; next_offset null).
Full comment7800172837 equals preserved body ignoring final newline and is saved
in public-1078-fixed-verified.md. Public fenced/inline input provenance remains
in public-extraction.json; no unpublished historical full files reconstructed.
Normalization preserves rule IDs, message bytes/order, transaction and phase
association. API return conventions checked separately. Scope: these finite
ordinary synthetic fruit pass/log rules and transactions only.
