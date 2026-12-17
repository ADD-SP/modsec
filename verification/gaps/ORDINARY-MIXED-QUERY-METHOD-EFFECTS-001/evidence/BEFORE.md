# T-2238 participating-author BEFORE evidence

This is author-side participating Engineering Designer evidence, **not independent verification**, approval, safety work, a corpus/suite run, or acceptance. Product source was untouched. Actual task `workspace.base` and clean disposable source origin are `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`; this was checked from get_task and `git rev-parse HEAD`, not inferred from moving PR metadata. Disposable clone `/tmp/T2238-before` was clean before adding the public Rust consumer example only. The shared physical input root is `/tmp/T2238-pairs`; keep it intact for AFTER. Existing configurations/inputs were not rewritten after measurement. `input-inventory-before.tsv` and `input-inventory-all-before.tsv` include filesystem device/inode/size/SHA256, with continuity asserted for the original files. Run scripts consume existing files; do **not** rerun make.py on preserved inputs.

## Source/public provenance and measured scope

Read public PR #1059 discussion through `next_offset=null`, including full comment #7799402950; read #1042 through null including full #7794921185. Both cited full bodies are preserved. The reported mixed-selector transaction is reconstructed faithfully with the disclosed selector, labels, URI and ordered TX assignments; the historical full fixture bytes were not present in the comment, so it is not claimed byte-identical to historical private evidence. The new reduced configuration removes path/pair assignments. Public #1042's complete scalar quince/QUINCE fixture is reproduced literally in `public_scalar.conf` with its exact positive/miss/positive order. Extra named, no-capture, reverse-selector, altered Sapodilla/Tamarind/Ugli, existing multiMatch and target-added controls distinguish action multiplicity, capture/RHS order, method/URI binding, unchanged behavior and preexisting residuals.

Both newly compiled public clients read one identical physical configuration and identical ordered TSV for each configuration. Native uses installed unmodified public ModSecurity v3.0.17 through pkg-config, `processURI(uri, method, "1.1")`, and public `tx.m_rulesMessages`/`rule_message.h`. Rust uses `Engine.load`, `Request::with_uri` and public `tx.messages()`. Rulesets reused, fresh transaction each input. No intervention calls, instrumentation, product edits, network requests, real policy, credentials, security/adversarial tests or scenario/corpus execution. All inputs are fixed finite synthetic ordinary fruit pass/log rules.

Native calls connection with 127.0.0.1:12345 ->127.0.0.1:80, URI binding, request headers/body, response headers200 HTTP/1.1, response body and logging. Rust constructs the request with method/URI/HTTP/1.1, response200/HTTP/1.1 and calls request headers/body, response headers/body, logging. Rust connection is not separately invoked; no connection variables are selected. Both have empty headers/bodies and audit disabled. Connection values do not participate in selected observations. Known-answer rules223890/223891/223892 assert method, full URI and response status on both clients. Raw native adapter integers and stage integers, and Rust stage outcomes, are retained **separately**, not declared equivalent just because both progressed.

Each message snapshot preserves ordered rule IDs, message text and expanded logdata including immediate TX n/path/pairs/capture and later witnesses. Snapshots at phase calls1–5 are cumulative, not independent transactions or extra effective cases. Later witness rules actually execute at phases1/2/3/5; request has empty response and response-body access is off, so no phase4 witness is retained on either side. This is an explicit coverage limit, not a passing phase4 assertion.

## Actual findings and assertion results

Main matrix: **12 configurations ×15 ordered transactions =180 paired transactions, 900 cumulative snapshots; 660/900 snapshots agree BEFORE.** These are not random or unique-case acceptance counts. Five snapshots per complete transaction yield132/180 complete transaction agreements. Per configuration (snapshots /75):

- public mixed capture40; mixed no-capture40; reverse40; reverse no-capture40; reduced40;
- single named capture75; single named no-capture75;
- mixed multiMatch60; altered65; altered reverse65; altered no-capture65; target-added55.

Separately, the exact public scalar fixture: **3 transactions,15/15 snapshots agree**; positive and fresh method quince each give n1/quince -> n2/QUINCE -> n3/quince, final n3/quince. Plum gives final n0/empty. This protects the repaired scalar return-round behavior; it does not establish all multiMatch behavior.

Public mixed positive: method Mulberry, `/grove?parcel=Persimmon&parcel=Persimmon`:

- Native: one retained223810 event, `n=3;path=seed/Persimmon/Persimmon/Mulberry;pairs=start[1:Persimmon][2:Persimmon][3:Mulberry];c=Mulberry`.
- Rust BEFORE: one retained223810 event, `n=1;path=seed/Persimmon;pairs=start[1:Persimmon];c=Persimmon`.
- Mixed no-capture: native `n=3;path=seed///;pairs=start[1:][2:][3:];c=` versus Rust n1/one path separator/one pair. Same retained multiplicity is **not** equal observable effects.

Selector declaration order is genuinely observable. With two distinct query values Persimmon then Rambutan and method Mulberry, native query-first has path `seed/Rambutan/Persimmon/Mulberry`; reversed selector declaration has `seed/Mulberry/Rambutan/Persimmon`. Altered input basket=Tamarind&basket=Ugli, method Sapodilla gives native query-first `seed/Ugli/Tamarind/Sapodilla`, reverse `seed/Sapodilla/Ugli/Tamarind`. These are measured order, not assumptions based on URI insertion order. Equal repeats count as separate successes. Miss/absent/empty are event-free with initial TX; positive/miss/fresh sequence demonstrates transaction independence. Known-answer controls and ordinary retained multiplicity <=1 assertions passed on each side independently, even when equivalence assertions differ.

Preexisting out-of-repair residuals are **retained, not passed**:

- target-added: added row native n2/path seed/Persimmon/Mulberry, BEFORE Rust n2/path seed/Persimmon/Persimmon; capture differs despite equal n/message count. Other target-added differences remain listed in normalized records.
- mixed multiMatch has15/75 unequal snapshots. This comparison does not relabel these as introduced by T-2238; BEFORE already differs.

`comparison-summary.json` enumerates unequal snapshot identifiers; `normalized-before.json` retains decoded observations on both sides in exact order. `check-scalar.py` separately retains decoded scalar records. Normalization only decodes lossless hex strings from clients; it does not reorder, deduplicate, rewrite capture or drop messages. Native error stderr retains engine wording and native unique IDs unnormalized, but is not included in ordered-rule-message equality. Audit/error-sink equivalence is not claimed.

## Build, commands, configuration and execution

Allowlisted versions and archive SHA are in versions.txt: rustc/cargo1.100.1, g++14.2.0, pkg-config and runtime ModSecurity3.0.17 /usr/local; official archive SHA256 matches AppendixA. Installed native reused, not independently rebuilt; no assertion about every optional build feature. No full process environment or caches were collected. Rust uses locked dependencies and RUSTFLAGS=-D warnings, local dedicated CARGO_TARGET_DIR=/tmp/T2238-target; g++ uses -std=c++17 -Wall -Wextra with pkg-config flags.

From the extracted source-only evidence folder:

```sh
# Clean disposable source, not any product working tree:
git clone --no-hardlinks /path/to/repository /tmp/new2238-before
git -C /tmp/new2238-before checkout --detach 7d86a62ff85ae688d389ff7f2fa8720cda1e6959
bash run-native.sh
bash reproduce.sh /tmp/new2238-before 7d86a62ff85ae688d389ff7f2fa8720cda1e6959 before
python3 compare.py before
python3 check-scalar.py before
python3 screen.py
# AFTER: same preserved root, exact requested production SHA, new disposable clone;
# run reproduce.sh ... <exact-SHA> after, then compare.py before after.
```

Build status (not test status): Rust locked warning-denied public client build PASS, native public client build PASS, runtime/version client build PASS. All disclosed configurations loaded and all180+3 transactions actually executed. Raw successful per-build logs retained. No Cargo tests, workspace tests, Clippy, formatting, safety or independent acceptance checks were run by this Designer. They are not inferred from these builds. Author owns production edits and tests.

Adapter development failures are explicit: initial native compile used pointer member syntax on value-type RuleMessage, failed compilation, then fixed before any counted native execution (initial compiler log retained). An initial comparator expected URI insertion order for altered fruits; it failed against actual native output. Measured native order Ugli/Tamarind was then encoded as the known-answer assertion; trial assertion failure retained. No product change or fixture manipulation was made to convert these adapter failures to passes.

## Limitations

Finite selected fruit-label scope only. No chains (#1056 excluded), arbitrary other variable families/counts, arbitrary transformations, persistent/concurrent state, full target-update correctness, audit/error-sink comparison, official suites, corpus or random coverage. Public host TX observations are expanded rule logdata, not native private storage. Phase4 witness not exercised. No separate Rust connection call. No proof of complete compatibility. Request exact production-checkpoint AFTER from the author; reuse native and BEFORE records and the same physical files, do not repeat measurements merely for packaging.
