## Independent post-merge fixed-main comparison (T-2102)

**Measured positive-chain scope confirmed; separate excluded controls still differ. This is not acceptance.**

I verified the actual primary and scratch product checkout with `git rev-parse HEAD`: **b23289e6502afcd9ecd9aa56220e2dfe5964bd8d**, equal to this comparison task's workspace.base. It is the merge commit containing verified merged PR head **0283665a0917c4b3eb06f7bc415bc21edb584bd7**. This reports the integrated main product, not a rerun of the historical PR checkout.

I compiled and actually ran paired Rust and C++ source consumers now against installed unmodified public **ModSecurity v3.0.17**. Both read **the same physical rule files and ordered inputs.tsv**, not separately generated rules. GET/HTTP1.1, URI bytes, empty request/response headers and bodies, connection fields, response200, and connection → request headers/body → response headers/body → logging calls match. Native uses `processURI(uri,"GET","1.1")`. An explicit known-answer control observes ID210290 only for /known-answer, not /other, and ID210291 for response200 on both clients.

### Actual paired observations
- Original six checked-in Off/On configuration bytes and original ordered URIs: **60/60 identical** ordered header/retained rule ID/message/expanded-logdata observations.
- Independently chosen kiwi/mango/fig cases: **60/60 identical**, covering starter/middle/later-miss chains, both body-access settings, three successes, repeated/mixed values, misses/absence and fresh transactions.
- Known-answer controls: **2/2 identical**.
- Separate **negative-chain controls: 4/10 differ**.
- Separate **nonchain multiMatch controls: 6/10 differ**.
- Overall: **132/142 exact ordered-message agreements**, not a blanket compatibility pass. All 15 configurations load on both. All actual native stage returns are1 and Rust returns Continue; stage integers alone are not used as match/outcome evidence.

For the NEW middle-chain later-miss case `/basket?fruit=kiwi&fruit=mango&gate=closed`, both independent witness ID210202 logs contain:
```
hits=2;children=1;labels=root>mango>kiwi;previous=root>mango;pairs=zero[root/mango][root>mango/kiwi];childlabel=kiwi;capture=kiwi;finished=0
```
No chain ID210201 appears after the later gate miss, but prior effects remain. Reversing kiwi/mango reverses the pair-label sequence on both. For `kiwi,skip,fig,fig`, both observe hits3, children1, labels `root>fig>fig>kiwi`, and pairs `zero[root/fig][root>fig/fig][root>fig>fig/kiwi]`. This observes per-candidate capture RHS expansion and sequential assignment dependencies, not merely the final capture. Opening the gate emits ID210201 and finished1 on both; fresh /basket resets hits/children to0 and pairs to zero. On configurations also agree at phase2 ID210203.

### Actionable residuals, explicitly outside this PR's declared positive-chain scope
1. **Negative chain effect multiplicity:** shared negative.conf uses `ARGS_GET:fruit "!@streq kiwi"`, `setvar:tx.hits=+1,chain`, then a GET child incrementing children. For `/basket?fruit=skip&fruit=skip`, native observed witness ID210202 hits2/children1; Rust observed hits1/children1, retained at phase2. All-kiwi and absent controls increment neither. Four input rows differ. This is not a claim that negation truth is wrong, nor a demonstrated regression introduced by #1023.
2. **Nonchain multiMatch capture/effect/message behavior:** same new positive regex and sequential assignments, but without chain and with multiMatch. For kiwi,mango, native actually emits TWO ID210201 messages (hits1/root>mango, then hits2/root>mango>kiwi); Rust emits ONE (hits2/root>kiwi>kiwi). Independent witness210202 pairs are native `zero[root/mango][root>mango/kiwi]` versus Rust `zero[root/kiwi][root>kiwi/kiwi]`. Both final capture=kiwi, which alone conceals the assignment discrepancy. Six rows differ; equal repeated values also differ in message count. No shared root cause or regression attribution is inferred.

### Evidence and reproducibility
Immutable local evidence artifact **0192d4b0-30d9-4398-acd4-79c34ecf15ea** (`T2102-independent-1023-full-evidence.tar.gz`, SHA256 `4495780130b07384f2f96ba082d49e8f50c47c7339061be9ec20553c52fa9c36`) retains BOTH final executable source files, all shared rule/input files and hashes, raw stdout/stderr, paired.json, comparator, build/test logs, versions/origin and REPORT.md with clean reproduction commands. No binaries included. Original source-fixture byte identity was checked; native observations were freshly executed, not inferred or copied from previous runs.

Separate checks on the fixed main:
- C++ `g++ -std=c++17 -Wall -Wextra ... $(pkg-config --cflags --libs modsecurity)`: build success.
- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example probe1023`: success in fresh scratch target with normal Cargo resolution, not offline.
- `RUSTFLAGS='-D warnings' cargo test -p modsec --test chained_rules query_candidate_effects --locked`: **2 passed**,33 filtered; both intended tests actually ran.
- Clippy/format/full-workspace regression: not run for this read-only comparison.

No product edits, instrumentation, intervention API, security testing, live traffic, real corpus, credentials or external interactions. Native direct TX storage was not read: paired TX evidence is independently expanded witness logs; Rust direct TXGET is retained separately. Native library was supplied prebuilt and not independently rebuilt; runtime/pkg-config report3.0.17 and the supplied release archive matches the mission SHA256. Unrelated native log wording/metadata, audit, arbitrary transformations/selectors, persistence, concurrency and whole-engine compatibility remain outside the claim. Existing NEG-002 concerns header-negation truth, not this measured query-chain multiplicity; these two residuals need separately scoped follow-up, not expansion of #1023's conclusion.

<!-- kon-swarm:6b3312799405c5b3245a5adfdbd9f653430213880cf620690abfb1d306eaa47c -->
