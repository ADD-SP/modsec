# T2148 participating-author BEFORE evidence

This is participating Engineering Designer evidence, **not independent verification**. No product edits, test suites, intervention/status/deny controls, security testing, instrumentation or traffic. Fixed benign local fruit pass/log rules only.

## Provenance and reconstruction

Task `get_task(T-2148).workspace.base` and actual clean disposable checkout `/tmp/T2148-before` both equal `8add7255a0cc919a39e4868d66d2e26d39859593`. Primary product remained untouched. Rust consumer was source-built against this base in a fresh target directory. C++ consumer was freshly source-built using `pkg-config modsecurity`, installed unmodified 3.0.17. Runtime reports `ModSecurity v3.0.17 (Linux)`; release archive SHA matches mission. No reference rebuild or instrumentation.

Read #1029 discussion through `next_offset:null`, including full public comments 7794713336 and 7793501680 (saved verbatim under source). These comments disclose observations, not full original rule bytes. **All fixtures here are reconstructions from public observations plus changed-name/value controls; not an exact historical artifact rerun.** No private artifact used.

## Measured inputs and observations

24 physical rule files, two shared URI files with 16 ordered fresh transactions each: **384 paired records, 360 distinct configuration/input-byte pairs**. One deliberate repeated URI per configuration detects fresh-transaction reset. This is not random or acceptance coverage.

Core matrix: key `harvest`, values Guava/guava/Lime/lime, plus changed key `orchard`, Apricot/apricot/Melon/melon; multiMatch on/off × capture on/off × lowercase on/off =16 configurations. Eight additional configurations cover repeated lowercase, unchanged identity trim, only lowercase success followed by failing uppercase, and return-to-lowercase nonadjacent success. Inputs include reversals, identical repeats, three/six occurrences, interspersed other key, single, absent, empty, nonmatching values, mixed-case values and differently cased key.

Every rule/input file is read by BOTH clients at the identical absolute path, not regenerated/copied between engines. SHA256 and device/inode snapshots in `results/{native,before}-physical-files.json` establish same physical files. `hashes.json` fixes preserved bytes; runner validates them before executing. Original physical files remain preserved for AFTER.

Fresh transactions share one loaded ruleset per configuration. GET, HTTP/1.1, loopback local host metadata, empty headers/bodies, response200; connection -> request headers/body -> response headers/body -> logging. Native URI call explicitly `processURI(uri,"GET","1.1")`. No host intervention API calls. Native has a separate URI stage (all seven raw stage values1), Rust six Continue values; do not conflate these APIs or integers with compatibility assertions.

Retained native `tx.m_rulesMessages` (not callback or private vector), Rust `tx.messages()`; ordered rule IDs, message text and expanded logdata retained raw as lossless hex then decoded. Native phase from `getPhase()`; Rust RuleMessage has no public phase field, explicitly unavailable. Witness IDs214811/12/15 or214911/12/15 encode declared phases1/2/5. Rule214801/214901 events preserve MATCHED_VAR, n, sequential path, RHS-dependent pairs, TX.0/1 capture snapshots; witness logs preserve final state. Rust also reads final TX through public tx_get. Native final captures are observed via public expanded witness logs, not private TX storage.

## BEFORE findings

**240/384 exact ordered-message matches; 144 differences. Event counts equal in all384 pairs.** Core non-multiMatch128/128 agree; core multiMatch56/128 agree. Each extra configuration7/16 agrees. Equality uses ordered `(rule_id,message,logdata)`, not sorting/deduplication/multiset comparison; raw phase/stage values remain separately saved, not declared equal.

For `/basket?harvest=Guava&harvest=Lime`, multiMatch+capture+lowercase:

- native214801 events: **Lime,lime,Guava,guava**, final capture guava;
- Rust214801 events: **Guava,guava,Lime,lime**, final capture lime.
- native pairs `start[seed/Lime][seed>Lime/lime][seed>Lime>lime/Guava][seed>Lime>lime>Guava/guava]`;
- Rust pairs `start[seed/Guava][seed>Guava/guava][seed>Guava>guava/Lime][seed>Guava>guava>Lime/lime]`.

These are real observable state/log/capture failures, not internal ordering. Native reverse physical occurrences with forward transformation rounds matches the public observation. Changed orchard key yields native Melon,melon,Apricot,apricot versus Rust Apricot,apricot,Melon,melon. No lowercase: native Lime,Guava versus Rust Guava,Lime. No multiMatch: both final log guava and sequential pairs `start[seed/lime][seed>lime/guava]`, final capture guava.

Identical duplicate physical Guava preserves four lowercasing successes on both; identity/no-change rounds do not add successes. Miss/absent/empty controls preserve initialized state; successful lowercase capture survives later failed uppercase attempt. Raw full records are in `results/`, decoded normalized per-row comparison in `comparison.json`.

`assertions.json` separates assertion results from compatibility: expected public native ordering PASS, expected Rust native-equivalent ordering FAIL on BEFORE; all final phase witnesses, direct Rust TX/witness readbacks, and sequential multiMatch RHS self-consistency assertions PASS. This does not recast ordered engine differences as assertion passes.

## Reproduction and checks separately

```
git clone --no-hardlinks /path/to/repository /tmp/T2148-repro-before
git -C /tmp/T2148-repro-before checkout --detach 8add7255a0cc919a39e4868d66d2e26d39859593
bash source/reproduce.sh /tmp/T2148-repro-before reproduced 8add7255a0cc919a39e4868d66d2e26d39859593
```

Build: `RUSTC_WRAPPER= RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/T2148-build-before cargo build --locked -p modsec` PASS. Initial library build26.20s; standalone rustc initially failed because this Cargo installation stores dependency artifacts under build/*/out, not debug/deps. Initial log retained; added actual dependency search paths, standalone `rustc --edition=2024 -D warnings` then PASS. C++ `g++ -std=c++17 -Wall -Wextra source/client.cpp $(pkg-config --cflags --libs modsecurity)` PASS. Paired fixed inputs executed successfully. Build/run scripts retain exact commands.

Tests: no existing/general suites run (purpose-built clients/assertions only). Clippy: not run. Formatting: not run. No implementation commits or safety evidence. Scoped nonsensitive versions/build settings in environment.txt; no full process environment/cache/credentials collected. Source-only archive excludes binaries, Cargo targets and disposable checkout.

## Limits and next step

Installed library reused, not independently rebuilt. Partial optional-feature inventory only. Findings scoped to exact installed library/toolchain/platform, finite positive single ordinary named-query nonchain rules, transformations and inputs here. No arbitrary selector unions, chains, mixed families, providers, persistence, concurrency, large collections, audit sink or complete compatibility claims. Await concrete production checkpoint request, then rebuild Rust in a clean disposable checkout of that exact SHA against these same preserved physical fixture bytes and compare with retained native/BEFORE records.

### Native diagnostic log screening

Native default server-log callback is unset, so installed library also writes expected synthetic Warning messages to stderr. These are preserved raw, not process failures or additional retained events. `source/screen.py` checked their fixed fruit/witness IDs, loopback host and fixture-only paths. `.normalized-stderr` replaces each nondeterministic native unique_id consistently with tx0..tx15 within its named configuration; corresponding transaction-map JSON preserves one-to-one association, and original stderr remains untouched. Retained-message equality above uses actual public m_rulesMessages, not diagnostic log formatting or m_match prose. No stderr line is omitted from raw/normalized records. Initial overly strict empty-stderr screening assertion failed on these ordinary native logs; replaced by structural allowlist screening and reran successfully, with no product/input changes.
