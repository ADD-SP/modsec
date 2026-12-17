# T-2202 participating Designer paired evidence (BEFORE)

Author evidence, not independent review. All measured by agent-5211. Product untouched; local disposable source clone `/tmp/t2202-before` at actual task fork `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`. Source-built public consumers, installed unmodified v3.0.17; no instrumentation, traffic, intervention calls, suites or corpus.

## Inputs and results

Full PR #1040 discussion read with `read_discussion` through next_offset=null (34 items). Exact cited #7797524719 full body retained. `generate-public.py` extracts its exact target subsection; target_addition/noaddition/literaladdition and target.tsv are the actual public counterexample and controls, without substitutions. `prepare-altered.py` creates fixed ordinary /^crate_/ PAPAYA/supplement controls with 8 ordered transactions (empty, irrelevant, original, added, both orders, miss, fresh original). Their rules additionally expose MATCHED_VAR_NAME, MATCHED_VAR, tag, saved TX name, later hits/value/name. Each ruleset loaded once and reused across fresh transactions.

Both source clients open identical physical rules/input paths, not copied equivalents. `before/summary.json` records dev/inode/SHA256 before both consumers and checks identity afterward. Files preserved in place for AFTER. Native runs first. Both use GET, HTTP/1.1, same synthetic connection values and URI; native `processURI(uri,method,"1.1")`. Host messages observed through native tx.m_rulesMessages and Rust tx.messages(). Raw native m.log() and Rust Debug retained, plus ordered OBS (transaction, phase, rule ID, message, logdata). OBS excludes nondeterministic timestamp/engine prose, without sorting, merging transactions or rewriting payloads. Public phase returns retained separately (native 1 vs Rust Continue are different API representations, not asserted string equality). No status/intervention or comprehensive audit sink claim.

BEFORE configurations (native/Rust OBS rows, exact ordered stream assertion):
- target_addition: 10/9 FAIL. Original-only native 219341 then 219342 `1|DAMSON`, Rust just 219342 `0|empty`; both native `2|DAMSON` versus Rust `1|DAMSON`.
- target_noaddition: 8/8 PASS.
- target_literaladdition: 10/10 PASS.
- altered_addition: 13/11 FAIL. Original and final fresh original missing; both hit count 2 vs1; added-only metadata correct on both.
- altered_literaladdition: 13/13 PASS, including original vs added concrete metadata and later TX names.
- altered_noaddition: 12/12 FAIL despite equal row count. Preexisting residual: Rust emits `ARGS_GET:/^crate_/` where native emits concrete `ARGS_GET:crate_37`, in matching rule logdata and later saved TX.name. Hit count and value match. This is separately retained, not represented as new ByMsg loss or a passing control.

All 12 executions exit 0; all loads accept. 42 transactions per engine. Assertion results above compare observed behavior, not expected test-suite outcomes. No claim about arbitrary patterns, chain, multiMatch, ById, count selectors, POST, body/response inputs, persistence, full metadata or all §5.3 observables.

## Reproduction

Restore directory `/tmp/t2202-pair` from source-only archive; do NOT rerun fixture generators between consumers. Source client names and paths are in commands.json. In a new local disposable source checkout of the actual fork:

```
git clone --no-hardlinks /workspace /tmp/t2202-before
git -C /tmp/t2202-before checkout --detach 7f4af0d951bcc483472c7a8b067d15ef70ee73d9
cp /tmp/t2202-pair/client.rs /tmp/t2202-before/crates/modsec/examples/t2202_pair.rs
cd /tmp/t2202-before
cargo build --locked -p modsec --example t2202_pair
c++ -std=c++17 /tmp/t2202-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2202-pair/native
python3 /tmp/t2202-pair/run.py before /tmp/t2202-before
```

The Rust client file is the unmodified public comment source (example name only supplied by command). Builds succeeded separately: locked Rust affected-crate/source consumer and native pkg-config source consumer. Raw build logs retained. Production -D warnings build, Rust integration tests, Clippy, formatting, safety and performance checks NOT run; these measurements do not substitute for author checks. `versions.txt` allowlists source endpoint, tool versions, reference tar/library and Cargo.lock hashes and pkg-config compile settings; no full environment collected. Runtime native version in raw records. Official tar hash matches Appendix A. No binaries included.

AFTER pending concrete author request naming production checkpoint; this report does not claim an AFTER result.
