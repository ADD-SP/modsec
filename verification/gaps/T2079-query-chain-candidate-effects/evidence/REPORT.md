# T-2079 participating-design BEFORE measurement

Measured 2026-12-17; task workspace.base and primary HEAD verified as
`751899b14aaaaf97ecc4ef466eca9664d0a6e392` before building. No primary repository
edits, product edits, instrumentation, native dependency changes or AFTER run.
Rust product sources are a `git archive` of that exact base in
`/tmp/t2079-baseline`; only a temporary example client was added there.
This is participating design evidence, NOT independent review or verification.

## Scope and exact physical inputs

Both clients read `/tmp/t2079-before/fixtures/{starter,middle,later_miss}.conf`
and the same `/tmp/t2079-before/inputs.tsv`. These files remain unchanged after
both runs. The second paired configuration reads
`/tmp/t2079-before/phase2/fixtures/*.conf` and
`/tmp/t2079-before/phase2/inputs.tsv` on both sides. It differs only by explicit
`SecRequestBodyAccess On`, needed to observe phase 2. The first configuration
explicitly has Off; both engines skip phase-2 evaluation there. All input paths
are local, not destinations. No HTTP traffic or intervention API used.

Ten ordered GET transactions per config: distinct pears/plums, reversed,
pears/pears, plums/plums, two successes mixed with apple, one success mixed with
apple, only apple, absent fruit, distinct fruits with passing gate, fresh absent
fruit again. Rule sets reused for ten fresh transactions, matching on both
sides. Three chain shapes: query starter; query middle member; query middle
followed by the hits child and another gate child. Final gate misses except
input 8. All rules are ordinary pass/log; no multiMatch. Named positive
ARGS_GET:fruit, anchored `^(pears|plums)$` capture, scalar TX assignments.

## Actual outcomes

Both sides accepted every full rule file, completed all 60 transactions each,
and returned successful stage results: native integer 1 for connection, URI,
headers and body; Rust Continue for exposed connection, headers and body.
Rust URI processing is part of request preparation, with no separately exposed
return in this client. Raw outputs retain actual values, not inferred matches.

For `fruit=pears&fruit=plums` in starter and middle configurations:

| Public downstream/retained observation | Native 3.0.17 | Rust BEFORE |
|---|---|---|
| hits | 2 | 1 |
| children | 1 | 0 |
| labels | seed-plums-pears | seed-plums |
| childlabel | pears | none |
| final capture | pears | plums |
| chain retained message | once | absent |

Native concatenation contains DISTINCT captured values, not the last capture
twice. Reversed URI gives native `seed-pears-plums` and Rust `seed-pears`.
Equality controls give native `seed-pears-pears` or `seed-plums-plums`, versus
one term on Rust. This distinguishes per-candidate capture expansion from
replaying all assignments against one final capture. The measured order is
reverse URI occurrence order; no selector-order changes are proposed here.

Native mixed two-success input yields the same two increments/distinct terms.
One success yields hits=1, children=0, seed-pears on both; no-success and absent
inputs yield hits=0, children=0, labels=seed and absent capture on both. The
fresh absent input following prior success shows no cross-transaction leakage.

In later_miss, the native successful query actions AND hits-child actions
remain observable even when the final gate misses: hits=2, children=1,
seed-plums-pears, childlabel=pears. No chain retained message is emitted on
that miss; the independent after message still observes these values. Input 8
passes the final gate and has exactly one native chain retained message.
Rust BEFORE has hits=1, children=0 and never reaches the last gate in this case.
Across each 30-transaction configuration native retained 13 chain messages at
headers (6 starter + 6 middle + 1 later_miss); Rust retained zero.

With BodyAccess On, after labels persist into phase 2; exactly 30 phase2
retained messages occur on each engine. Retained phase-1 chain/after messages
stay unchanged when read again after body. BodyAccess Off yields zero phase2
messages on both engines. Native message association is public
`m_rulesMessages`, `m_rule.m_ruleId`, `m_message`, `m_data` from rule_message.h.
Rust uses public `messages()` and also records public `tx_get` values.
Native TX is observed via independent downstream rule labels, not private state.

`summary.txt` lists every header-time after label. `native.raw`, `rust.raw`, and
phase2 equivalents preserve full loads, stage returns and retained messages.
Native stderr also preserves original server logs, including nondeterministic
IDs/timestamps. No raw output was normalized; summary drops those fields and
selects only rule 207902's deterministic labels keyed by fixture/transaction.

## Build, checks, provenance

- Native client: g++ C++17, -Wall -Wextra; build exit 0; both run exits 0.
- Rust client: stable cargo, locked dependencies, `RUSTFLAGS='-D warnings'`,
  default dev configuration; build exit 0; both run exits 0. Actual logs saved.
- No test suite, Clippy or formatting command was run: this assignment only
  measures actual baseline clients, not a product change/admission.
- `versions.txt`: explicit allowlisted tools/platform, pkg-config 3.0.17,
  release tar SHA256, actual native library resolution.
- `native.stderr`: runtime `ModSecurity v3.0.17 (Linux)`.
- `native-source-check.txt`: all 481 archive src/header C/C++ files match
  supplied /opt source exactly. `native-components.txt` records optional
  components and installed library hash. No native instrumentation/patches.
- Supplied configure log labels its source description v3.0.16-70-g19257539;
  runtime/pkg-config are 3.0.17 and release tar/source comparisons match.
  Native library was the image's supplied installed build, not rebuilt here;
  both executable clients were actually compiled for these runs.

## Reproduction

Run `reproduce.sh /path/to/repository /tmp/t2079-before` from an image with the
specified Appendix A native install and Rust toolchains. The script takes the
fixed base via git archive, adds only the saved Rust client example in scratch,
compiles both clients, then reads the same physical fixture directory for each
paired run. Existing outputs are replaced; copy this evidence directory first
if preserving original raw logs. Binaries are deliberately excluded from the
artifact. `generate.py` records original fixture construction but is NOT needed
or called by reproduce.sh. The phase2 fixtures are preserved explicitly.

## Limitations

Finite benign synthetic inputs only; no claim of complete compatibility.
No real policy/corpus, attacks, vulnerabilities, network/live interaction,
audit-log configuration, log callbacks, skip/control actions, negative
selectors, nonchain multiMatch, transformed captures, persistence, concurrent
transactions, or later response/logging phases. Native pointer collections are
read only through existing public retained-message API. No cause inferred from
internal ordering: findings are exactly public outcomes for these fixtures.
Author owns implementation, permanent regressions, AFTER and merged evidence.
