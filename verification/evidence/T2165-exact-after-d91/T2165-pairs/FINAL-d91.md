# T2165 paired author evidence: production checkpoint d91aa1c

This is participating-author evidence, NOT independent verification or review. This report supersedes the earlier failing AFTER conclusion in REPORT.md only for the new endpoint below; historical endpoint provenance is retained unchanged.

## Endpoints and reuse

BEFORE is actual task fork 07c2c0a7394430760685129bca0979c3ff36bfee. The original native observations use source-built C++ against installed unmodified public ModSecurity v3.0.17 (pkg-config and runtime identities retained). Neither was remeasured. Original artifact: 0cea834f-e0b3-4a40-9388-209c51681d56. Prior failed AFTER a4e9c7e5c65858a33ce0c11af6dc648c878ecadc remains labeled `after` in raw records, not relabeled as the passing endpoint.

New Rust AFTER label `after-d91` is exactly d91aa1cf63118d21e2bb1fc0f47aa3eec82d2638, measured in clean detached disposable source clone /tmp/T2165-after-d91. HEAD and clean status were asserted by source/build-rust.sh. No primary product edits, commits, instrumentation or native rebuilds. Source client compiled here, not an archived executable.

Preserved fixture bytes were restored from the prior screened source-only artifact dc8b8309-f4a6-40e4-99bd-c101d9f7adf3 after disposable /tmp reset. SHA256 checks pass against original inputs. Historical BEFORE/native used identical shared physical files at their measurement; this new Rust run opens the restored same shared paths. Cross-turn inode continuity is unavailable and is NOT claimed. after-d91-input-physical.txt records current physical files. Inputs were not regenerated or copied into the checkout.

## Results

Five configurations times sixteen ordered fresh transactions completed: 80 paired observations (75 distinct configuration/input pairs; repeated final negative tests isolation). Ordered public message rule ID, message text, and logdata agree with native in 80/80; message multiplicity agrees 80/80. Each of public, ordinary, altered-label, multiMatch control and no-capture control agrees 16/16. BEFORE agreed 59/80, with 21 differing ordinary/public/altered pairs. All 21 now agree. Successful stage returns, positive method/URI/status/witness controls, input order and negative fresh-transaction assertions pass. Assertion outcomes are separate from compatibility counts.

Public positive `/crate?crate=Nectarine&crate=Apricot`: native and new AFTER path `/Apricot/Nectarine`, final capture `Nectarine`; BEFORE `/Nectarine/Nectarine`. Ordinary witness: `n=2;path=seed/Apricot/Nectarine;pairs=start[1:Apricot][2:Nectarine];c=Nectarine` at phases 1, 2 and 5 on both. Altered labels: `seed/Papaya/Lychee`, final `Lychee` on both. The ordinary fruit rule retains ONE message, not one per matched candidate. Miss leaves no retained fruit message. Direct Rust TX records are retained, but equality is asserted using downstream public rule-message witnesses because no native private collection access is used.

Finite coverage: ordinary single named ARGS_GET selector with capture-dependent immediate TX assignment and intervening assignments, 1/2/3 query occurrences, misses, duplicates, altered fruit labels, scalar/single-value neighbors, multiMatch/no-capture controls and fresh transaction isolation. Original complete reduced public example from PR1050 comment7796084525 is retained with full public comment. No claim over larger historical experiment, mixed selectors, chains, pattern selectors, method transformations, general ordering or residual mixed/no-capture differences elsewhere.

## Separate checks and normalization

Build PASS: `RUSTC_WRAPPER= RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec` in exact clean AFTER clone; public client `rustc --edition=2024 -D warnings` PASS; finite observation driver and control assertions PASS. This participant ran no product tests, Clippy, formatting, workspace suite or safety verification in this turn. Shared build artifacts reused; not an uncached-environment claim. Author owns product checks and permanent regressions.

Comparison preserves message order, rule ID, text and logdata. Native phase is retained raw; Rust phase is unavailable on this public message API and is excluded, not fabricated. Different successful stage representations are checked explicitly (native 1, Rust Continue). Transaction identity is ordered index and exact URI. No timing/address/random-ID normalization was needed. Limits: no full audit/error-log equivalence or native direct TX getters; witness rules observe relevant values. Optional native component inventory is incomplete, as already disclosed in historical report.

## Reproduction

Extract source-only archive under /tmp, keeping T2165-pairs paths; use a clean source checkout at exact checkpoint, then:

```
bash /tmp/T2165-pairs/source/build-rust.sh /path/to/clean-checkout after-d91 d91aa1cf63118d21e2bb1fc0f47aa3eec82d2638
python3 /tmp/T2165-pairs/source/compare.py before after after-d91
```

Do not regenerate inputs. Native/BEFORE are reused measured raw records. For a full fresh independent paired rerun, source/reproduce.sh documents original clients and build commands; adjust checkout to intended endpoint and preserve labels/provenance. Allowlisted versions/settings are results/versions.txt and after-d91-versions.txt; raw/normalized records and comparison-d91.txt are under results. No full environment, cache, executable or credentials collected.
