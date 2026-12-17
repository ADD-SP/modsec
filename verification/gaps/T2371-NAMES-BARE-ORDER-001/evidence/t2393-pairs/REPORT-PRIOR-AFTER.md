# T-2393 paired BEFORE / AFTER public-API evidence

Participating Designer agent-5665 measured this author evidence; **not independent verification, review or Safety evidence**. Product primary checkout untouched; no implementation commits or product test modifications.

## Exact endpoints and results

- BEFORE actual task workspace.base: `6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21`.
- Requested production checkpoint AFTER: `7daae54923213d09fc2936d68e6f03193726ec07`.
- AFTER measured from new local disposable shared-object source clone `/tmp/t2393-after`, verified clean at exact SHA before adding saved public-API example. Inherited Cargo/cache settings retained; source-clean, not cache-free.
- Each endpoint: 15 configurations, 249 ordered fresh transactions. Both public consumers compiled from preserved source; identical shared physical `.conf` / `.tsv` files read by both clients within the paired measurement.
- BEFORE: 179/249 complete ordered projected transaction streams equal, **70 different**. AFTER: **249/249 equal, zero different**. All native BEFORE vs AFTER normalized ordered snapshots also equal.
- Each endpoint passed **2339 explicit assertions**. These controls check loading, successful phase returns, method/URI witnesses, public exact examples, independently calculated hit counts, message cardinality and fresh negatives. BEFORE explicitly expected its measured 179 equal transactions; AFTER additionally requires all transaction projections equal. Assertion success and observable parity are separate findings.
- All rules accepted; 1245 native phase returns 1, 249 native processURI returns 1, 1245 Rust phase returns Ok(Continue), per endpoint. No intervention API called.

## Representative measured AFTER observations (both engines)

Public #1105 minimal forward: fruit data `ARGS_NAMES:nashi=nashi`; later data `3|ARGS_NAMES:nashi|seed/ARGS_NAMES:nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi`. Mirror: `ARGS_NAMES:nectarine=nectarine`; later `3|ARGS_NAMES:nectarine|seed/ARGS_NAMES:nashi/ARGS_NAMES:nashi/ARGS_NAMES:nectarine`.

Combined query/form phase2 forward: hits6, retained nashi, later trace nectarine four times then nashi twice. Mirror retains nectarine, trace nashi four times then nectarine twice. Mixed-case combined preserves physical spellings: `NECTARINE/Nectarine/NECTARINE/Nectarine/Nashi/Nashi`, retaining Nashi. Altered apricot/apple labels, all three bare families, phase1/2, GET/query, POST/form and combined, duplicate, nonmatch and fresh controls agree. Earlier exact public #1084 duplicate/literal/reverse/negative observations remain equal. Full raw observations, snapshots, statuses and per-transaction comparisons are retained, not inferred from summaries.

## Provenance, physical preservation and reproduction

`REPORT-BEFORE.md` retains the original historical BEFORE report, exact public citations, controls and limitations. Its statements about awaiting AFTER / original physical continuity are historical, superseded here. Original scratch files were lost across workspace restarts; the verified BEFORE source-only archive was recovered (SHA256 `9bbd93aeb918fbdb92609d48e26faeeb7d8f39fbbc8049bb03b2cb4b08ce4567`). **Original inode continuity across BEFORE/AFTER is not claimed.** All 30 recovered physical inputs hash-identical to measured BEFORE, verified before AFTER, shared unchanged by both clients and identity-asserted after AFTER. `recovered-input-identity.json`, `before/identity.json`, `after/identity.json` make that distinction explicit. The recovered files remain at `/tmp/t2393-pairs`; no rules or transactions regenerated.

Native pkg-config and runtime identify installed v3.0.17. AFTER archive hash matches mission reference; installed library hash equals original build-tree library and BEFORE; 1449 archive C/C++ source/header files freshly compared with zero differences. `after/versions.txt` contains allowlisted versions, flags and hashes only. No instrumentation or native modifications. Rust/Cargo 1.100.1; Debian C++14.2.0. Locked Cargo.lock hash unchanged.

Reproduce in a fresh disposable checkout of the endpoint, with the unpacked bundle directory substituted below if needed:

```sh
PRODUCT=/path/to/disposable/exact-checkout LABEL=after bash /tmp/t2393-pairs/reproduce.sh
python3 /tmp/t2393-pairs/compare.py after
python3 /tmp/t2393-pairs/assertions.py after
```

For BEFORE use its exact SHA and LABEL=before; do not overwrite retained original records when reproducing. Scripts compile saved client sources and never regenerate fixtures. `combined-summary.json` joins the original measured BEFORE and requested AFTER, without claiming a new BEFORE run. Build diagnostics are retained separately; both consumer builds succeeded. No Designer product tests, Clippy, formatting, coverage or official suites run; author owns those checks.

## Interpretation and limits

The 70 observed bare-name retained-context/action-trace differences no longer reproduce on this checkpoint within this fixed scope. No general parity, independent acceptance or gap-closure claim. Ordinary local finite fruit pass/log only; no network, corpus, security testing, interventions, instrumentation or credentials. Public tx.messages()/m_rulesMessages and native log() used; TX state witnessed by later rules. Normalization decodes hex and projects transaction/phase/rule/message/logdata preserving order and payloads; cumulative p1/p2/final snapshots are not distinct events. Full native wording/metadata, audit/error sinks, slash selectors, request count, ByMsg, response selection, method-target combinations, chain/multiMatch, persistence, JSON/multipart, concurrency, Safety and performance remain outside scope. Earlier separate slash residual is not superseded.
