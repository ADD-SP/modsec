# T-2283 author paired comparison (participating Designer)

This is author evidence measured by agent-5395, not independent review or independent verification. All transactions are finite local ordinary synthetic fruit-label pass/log inputs. No product edits, instrumentation, traffic, intervention calls, policy corpus, or security research were used.

## Endpoints and public provenance

BEFORE: task workspace.base **b89c4ee1e33350d22af48f2ccbdb6458f06709fb**, verified from get_task(T-2283) and `git rev-parse HEAD` in a fresh disposable local shared clone `/tmp/t2283-before`. Primary `/workspace` remains untouched. The example client is placed only in the disposable clone. Rust is built from source, with locked dependencies, never from archived executables.

Reference: installed unmodified public v3.0.17 through pkg-config; runtime whoAmI and tarball checksum retained. No reference source changes. The native executable is compiled from `native.cpp` using `c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2283-native`.

Read `read_discussion(pr=1090)` to exhaustion (`next_offset=null`), using full item.body. `public-comment.md` is public issue comment **7801547453** associated with merged PR head 05dc833057451cb188f1df37ad76c50bcbadf6d0. Its two Apache fenced blocks are extracted verbatim into `rules/public-get.conf` and `rules/public-post.conf`. `public-verification.json` records SHA256 and equality against the fetched fenced content. Exact specified method/URI/body bytes are recorded in the two public TSVs. GET uses Guava `/orchard?basket=Lychee` then Guava `/orchard?basket=Lychee&extra=Guava`, both with `seed=Stone`. POST uses POST `/orchard` and `basket=Guava&basket=Lychee`, followed by specified Stone miss. Public GET negative request details were unspecified: reconstructed as GET `/orchard?basket=Stone`, body `seed=Stone` and explicitly not claimed as historical exact bytes.

Unspecified public host facts use fixed form Content-Type, HTTP/1.1, no response headers/body, response status 200; native connection initialization is 127.0.0.1:4242 to 127.0.0.1:8080 and corresponding Rust metadata is passed in Request. Native processURI receives `(uri,method,"1.1")`; Rust protocol is `HTTP/1.1`. These are compatibility spellings of the public APIs, not different transaction protocols. No rule references connection metadata. We do not possess original historical physical input files and make no inode-continuity claim with the earlier public measurement.

## Inputs and observations

Both clients consume **the same physical rule file and TSV path** per invocation, not copies or similar rules. Three-column TSV holds method, URI, body; strings have no embedded tabs/newlines. `*-physical.json` records SHA256/device/inode. The actual BEFORE files remain untouched for AFTER. Every run uses a reused ruleset and fresh independent transactions in TSV order, then five ordered phase calls.

Expanded inputs use new Rambutan/Persimmon labels and ordinary finite controls: positive method, missing third key, present additional key, reversed selector order, repeated names, successful/missing mixtures, method-only, added-key-only, all misses, and final miss after positives. Both capture settings are measured. GET/POST single-key controls retain capture coverage; two-selector GET controls preserve the earlier pair behavior. Single-key control means named collection source only, not a public TX scalar behavior claim. The 16 expanded configurations, two public examples and explicit known-answer method/query control total 19 configurations, 151 transactions, **755 cumulative snapshots**. Snapshot repetition is not a random-case count.

Raw `.out` records ordered cumulative public messages at every phase; `.err` retains actual load/phase returns, Rust typed messages, native original m_match diagnostics, and runtime version. `native.cpp` reads `tx.m_rulesMessages` with `rule_message.h`; Rust reads `tx.messages()`. Hex is a reversible byte encoding. `compare.py` decodes message/logdata and compares ordered rule-ID/message/data records at matching transaction/phase. No timestamps/IDs/addresses are present in normalized records; no nondeterministic normalization is necessary. Diagnostic wording and native internal m_match are not compared. Native integer phase results and Rust typed Outcome are retained separately, not asserted as equivalent integers or inferred intervention status.

TX count/path/capture are observed through actual logged witnesses at the rule phase and every later phase. They are not private native collection inspection. The retained target message contains ordered expanded logdata and last metadata; witnesses expose final action state even when retained metadata differs. `assertions.py` separately checks structural behavior (one retained message per ID, persistent ordered message prefix, unchanged later TX/capture witnesses), known-answer method/URI controls, and exact public native observations. This distinguishes assertion results from Rust/native behavioral equality.

## BEFORE results

All 19 native invocations and all 19 Rust invocations exited 0, loading all fixtures. **521/755 snapshots equal; 234 different.** `before-summary.json`, `before-differences.json`, and `before-normalized.json` retain every paired observation. **3015/3015 structural/known-answer assertions passed** on both clients; this is not a compatibility pass.

Exact cited observations reproduced:

| Fixture/request | Native actual | Rust BEFORE actual |
|---|---|---|
| public-get missing extra | ID 227941, fruit=Guava;name=REQUEST_METHOD, n=2 | ID 227941, fruit=Lychee;name=ARGS_GET:basket, n=1 |
| public-get present matching extra | ID 227941, fruit=Guava;name=ARGS_GET:extra, n=3 | ID 227941, fruit=Lychee;name=ARGS_GET:basket, n=1 |
| public-post repeated basket | ID 227941, fruit=Guava;name=ARGS_POST:basket, n=2 | same ID/msg, n=1 |

All public negative controls agree with no message. Expanded GET three-selector cases differ in both orders/capture settings (20/45 equal each), while GET pair and GET single controls agree (45/45 each). Expanded POST pair and three-selector cases differ (25/45 equal each); POST single controls agree (45/45 each). Known-answer method/URI control: 10/10 equal, with ordered IDs [228390,228391] for GET `/fruit?basket=Persimmon` and no messages for POST `/fruit?basket=Stone`.

Example additional native observable: get-qm-c1 tx0 retains fruit=Rambutan;name=REQUEST_METHOD with `n=2;path=seed/Persimmon/Rambutan;name=REQUEST_METHOD;mv=Rambutan;cap=Rambutan`; BEFORE retains Persimmon/ARGS_GET:basket with `n=1;path=seed/Persimmon;...;cap=Persimmon`. Later witnesses repeat the corresponding actual state.

## Reproduction and checks (separate scopes)

Use a clean disposable source checkout of the desired exact endpoint, leave primary product untouched. For BEFORE:

```sh
git clone --shared --no-checkout /workspace /tmp/t2283-repro
git -C /tmp/t2283-repro checkout --detach b89c4ee1e33350d22af48f2ccbdb6458f06709fb
sh /ABSOLUTE/EVIDENCE/reproduce.sh /tmp/t2283-repro reproduced-before
```

`reproduce.sh` copies only the client into the disposable source checkout, builds Rust, compiles native, runs both on the shared physical inputs, normalizes, and executes assertions. It writes new labeled outputs; preserve originals before reproducing. The submitted source clients are final corrected source. An initial client build failed on the adapter header slice type; corrected to public `modsec::Header`, then `cargo build --locked -p modsec --example t2283_paired --manifest-path /tmp/t2283-before/Cargo.toml` succeeded. Initial and final build logs are retained, not counted as transaction observations.

- Rust dev build, BEFORE exact endpoint, locked dependencies: passed after adapter fix; normal dev profile, no product edit.
- Native C++17 source build with installed pkg-config flags: passed.
- Comparison invocations, BEFORE and native: all exit 0; actual differences retained, not a failing command hidden by command chains.
- Tests/Clippy/formatting/workspace/coverage: not run by this evidence-only Designer. Product author owns production tests and checks. Comparison assertions are not Cargo regressions.

Only allowlisted compiler/Cargo/native versions, pkg-config flags, OS/architecture, source endpoint/path and official tarball checksum are collected in `versions.txt`. No environment dump, credentials, cache settings or archived executable is included.

## Limitations

Finite ordinary nonchain/non-multiMatch named request-key/method behavior only. No whole-engine compatibility, acceptance, audit-file, error-log callback, intervention/status, host override, TX scalar/ByMsg, NAMES, chain, multiMatch, official suite, or safety claim. Native original rule-message metadata diagnostics are retained without requiring byte-identical engine wording. Installed optional components were not exhaustively inventoried; local regex/form inputs loaded and executed on this reference. No causality/regression attribution to earlier PRs without historical measurements. Author's integration tests separately protect out-of-scope controls.

## AFTER: first requested production checkpoint

Rust source endpoint **44b137f46b166767570656da2eac45f6fe15dc0e** (`Generalize ordinary query method candidate effects`), not a final PR-head claim. Dedicated job **job-0000000000004302** asserted Git HEAD equals that endpoint, exported its source into a disposable clean tree, added only the public client example, and built `cargo build --locked --manifest-path /tmp/t2283-after/Cargo.toml -p modsec --example t2283_paired`. All 19 Rust invocations exited zero. Build passed; no Cargo regression/Clippy/formatting claim. AFTER structural/known-answer assertions: **3015/3015 passed**. Paired observable equality: **533/755**, with **222 differing snapshots**. This is NOT a compatibility pass and does not close either public example.

- Public GET missing-extra and present-extra observations are unchanged from BEFORE: native n=2/3, Rust n=1/1; retained native method/extra metadata versus Rust basket metadata.
- Public POST repeated basket remains native n=2 versus Rust n=1. Its negative control still agrees.
- Expanded GET three-selector configurations remain 20/45 equal each. Expanded POST pair and three-selector configurations are 25/45 without capture and 29/45 with capture. GET pair, GET single and POST single controls remain 45/45 each; known-answer controls remain 10/10.
- Example get-mq-c0 tx0 phase1: native target and witness have n=2,path=seed/Rambutan/Persimmon, retained Persimmon/ARGS_GET:basket; Rust AFTER has n=1,path=seed/Rambutan, retained Rambutan/REQUEST_METHOD. Later witnesses preserve each engine's divergent state. This is observable state, not merely diagnostic wording.

### Physical-file provenance correction and paired rerun

The previous turn's `/tmp` files were unavailable in this turn. Inputs and all raw records were restored from the source-only immutable artifact; original historical inodes cannot be preserved or claimed. The job also restored the same artifact in its isolated filesystem. `before-physical.json` and `native-physical.json` agree on actual paths/device/inode/hash for the original BEFORE pair. `after-physical.json` records the job restoration, with identical hashes but different inodes. Thus the initial job comparison alone pairs identical bytes, not original physical inodes.

To avoid claiming a physical pair from that restoration, both source clients are freshly compiled and run locally on the **same restored physical rule and TSV files**. Native rerun label `native-after` retains raw results separately: all 19 output files are byte-identical to original `native` ordered outputs. Rust rerun label `after-local` uses an unmodified source export of exact endpoint 44b137f46b166767570656da2eac45f6fe15dc0e with only the client added. Original native/BEFORE/job outputs are retained, not overwritten. `physical-integrity.json` records full input hash equality across all pairs and physical identity for the restored pair; device/inode identity across separate containers/turns is explicitly NOT claimed.

### AFTER reproduction

Extract the evidence to `/tmp/t2283-evidence` (Python clients intentionally use this fixed path). Export/checkout exact source commit 44b137f46b166767570656da2eac45f6fe15dc0e into a disposable clean tree, then:

```sh
sh /tmp/t2283-evidence/reproduce.sh /ABSOLUTE/DISPOSABLE/SOURCE reproduced-after
```

This recompiles both clients and uses the same physical input paths for both. Comparison/assertions commands and raw sources are retained. No archived executable or whole repository is included. Differences above were immediately reported to the author; further AFTER measurement requires a concrete request at a newer production checkpoint. Evidence remains participating-author evidence, not an independent result.

Paired local rerun completed: Rust build passed, all19 invocations exited0, 3015/3015 assertions passed, 533/755 snapshots equal; every Rust ordered output byte-identical to the job AFTER output. Native/Rust local physical manifests are identical for all23 inputs. All original/AFTER input hashes match.
