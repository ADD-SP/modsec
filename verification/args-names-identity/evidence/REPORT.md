# T-2250 participating Designer paired public observations — BEFORE

Author-support evidence by agent-5325, not independent review, verification or gap closure.
Measured actual task workspace.base **0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9**, clean disposable shared source clone `/tmp/t2250-before-5325`. Primary product checkout untouched; only scratch example client was added to the clone. Full PR #1074 discussion read via read_discussion through next_offset=null; public #7800033119 retained in `public1074-discussion.json`. `public.conf` reproduces exact three rules 224700–2 and setup from that public counterexample, with its exact positive and negative transactions.

## Actual findings

* Public example: native final IDs **224700,224701**, Rust **224700,224702**. Native `ARGS_NAMES:RamBuTan=rambutan`, Rust `ARGS_NAMES:rambutan=rambutan`; later TX witness changes, not an assertion about internals. Negative has no events in either.
* Independent newly executed author-support inputs: two fixed ordinary synthetic matrices, Rambutan and altered Lychee labels, each 12 ordered transactions. Same physical files for both consumers. Three name families × bare/mixed-case literal/lowercase literal × phases 1 and 2 × no-transform/lowercase. Exact phase-3 TX identity witnesses and phase-5 saved-value witnesses, separate ordinary argument-value controls. Query/body opposite case order, mirrored orders, equal duplicates, query-only, body-only, cross-source and reversed cross-source, values-only and later fresh negatives.
* Each matrix has **1680 native / 1646 Rust cumulative message records**, **796 keyed record differences**, of which **576 are final**. These include absent/present later witness events; not 796 distinct cases. Raw cumulative snapshots intentionally repeat earlier messages; final snapshots avoid that repetition. `summary.json` and detailed comparisons preserve every mismatch; no full parity claim.
* Native bare lowercase names select **last successful original spelling**; literal lowercase names select **first successful original spelling**. Upper,mixed,lower query gives bare `rambutan`, literal `RAMBUTAN`; mirrored query flips both. Body intentionally opposite query: phase2 combined and POST bare last follows body, combined literal first follows query, POST literal first follows body. Exact subsequent TX events support each identity, with transformed value unchanged lowercase. Explicit assertion program checks these native outcomes and actual later witnesses on both label sets.
* No-transform literal `@streq RamBuTan` skips uppercase/lowercase nonmatches and reports **middle RamBuTan**, not blindly first selected spelling. First means first *successful candidate*. Equivalent LyChEe control executed.
* POST names absent phase1; query/body/fresh negatives controlled. Method and URI known-answer messages verify native `processURI(uri,method,version)` ordering.
* Ordinary ARGS_GET value-control identity is already different: native `ARGS_GET:RamBuTan=ROSE`, Rust `RamBuTan=ROSE` (and transformed `rose`). Retained as unrelated pre-existing explicit-source observable, not an instruction to broaden this fix. All differences remain visible in combined reporting.

## Reproduction

Extract source-only archive at `/tmp/t2250-pairs-5325` and supply a clean disposable repository at the exact endpoint:

```
git clone --shared --no-checkout /path/to/repository /tmp/t2250-before-5325
git -C /tmp/t2250-before-5325 checkout --detach 0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9
bash /tmp/t2250-pairs-5325/reproduce.sh /tmp/t2250-before-5325 0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9 before
python3 /tmp/t2250-pairs-5325/compare.py
python3 /tmp/t2250-pairs-5325/assert_controls.py
```

Native raw files are intentionally immutable within this paired run: remove `*.native.raw` in a separate reproduction copy to execute native anew. `generate.py` documents fixture generation; do not rerun against preserved physical inputs. `physical-inputs.before.json` records devices/inodes/hashes for same-file AFTER continuity. Sources adapted from existing checked-in T2220 clients, compiled fresh here, no archived executable. `Cargo.lock` retained. Build settings and allowlisted versions in `provenance.json`; native public runtime and pkg-config 3.0.17, required official archive hash verified, 481 source/header files match archive, installed library equals build-tree library hash. C++17; Rust stable 1.100.1; warnings-denied targeted example build passed. Native build passed; all processes exit 0, phases native 1 / Rust Ok(Continue), load succeeds. No product test suites, Clippy, fmt or coverage run or claimed.

## Normalization and limits

Raw stdout/stderr retained, screened for finite synthetic data and expected compiler/library diagnostics. Normalized MSG records decode hex message/logdata bytes; preserve transaction label, snapshot, rule ID, message, logdata and order. No message/logdata content discarded. Compare full ordered record equality separately from keyed detailed mismatch categorization. Snapshot labels p1, p2, final refer to cumulative retained messages, not source message phases. Status representations retained, not claimed identical numeric APIs. Native standard stderr contains native rule logs including generated time/IDs; normalized comparison targets public m_rulesMessages vs tx.messages(), not full stderr/audit-log parity. No credentials/full environment, network traffic, intervention calls, instrumentation, security or vulnerability work.

Same URI/method/version/headers/body, response 200 with no headers/body. Rust borrows body at construction and exposes it in phase2; native appends just before phase2, an explicit API timing distinction. No connection stage in either. No captures/chains/multiMatch, regex selectors, persistence, concurrency, alternative body processors, other transforms, unsafe or acceptance coverage. Finite targeted evidence only; assertion pass is distinct from compatibility comparison. Native assertion PASS does not imply Rust parity. AFTER pending concrete exact-production-checkpoint request, using these preserved physical inputs.
