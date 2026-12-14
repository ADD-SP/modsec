# Juniper grammar-based case generator

Juniper emits the v1 batch transport, one compact JSON case per line. It is a standalone tool and does not depend on or link to the engine. Rules use ModSecurity SecLang directives and synthetic, local-only transactions.

```sh
cargo run --release -- --seed 17 --count 100 --mode mixed --offset 0
```

Modes: `grammar`, `combination`, `mutation`, `mixed`, `foundation`, and `stateful`. `--seed` and `--count` are required; offset defaults to zero. The global case index controls selection, so adjacent shards with one seed reproduce the unsharded stream. Mutation mode retains a synthetic transaction even for malformed candidates, so a reference acceptance remains executable and rejection still has input context. Foundation is a focused subset: method/URI/ARGS/header conditions, basic transformations, TX updates/readback, pass/log and deny/status actions. The stateful profile emits two ordered requests using a shared rule set, with per-transaction TX mutation/readback and a persistent IP collection update/read condition. Reference self-test validates generated cases against the unmodified v3.0.17 public API. Persistent collection backend behavior must be interpreted from those observed outputs; it is not assumed from generated expectations.

Generator package version: `0.1.0`; transport version: `v:1`. The rule source
baseline is ModSecurity v3.0.17, from `/opt/modsecurity-v3.0.17.tar.gz` with
SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
the public reference library reports `3.0.17`. The RNG is a SplitMix64 stream
seeded per global case index. The committed workspace is dependency-free.

Coverage dimensions include request variables, response status, scalar and collection operators, transformation selection, disruptive and non-disruptive actions, TX arithmetic/readback, syntactic rejection, and request header/body/URI inputs. Combination mode constrains eight target/operator pairs to matching synthetic method, URI/query, header/cookie, body, or client-IP data; it limits transforms to value-preserving forms and actions to pass/log, TX set, and deny/status. Grammar/mixed profiles remain broader and may include nonmatching combinations. Randomness changes meaningful rule selections and inputs, not cosmetic identifiers alone. IDs are opaque and not unique-case evidence.

Dictionary selectors use case-seeded dynamic argument/header/cookie keys;
regex-selector forms use `.*` and are paired with populated collections.
Combination-mode query literals include a case-seeded 64-bit token generated
per case and threaded into both the `ARGS_GET` operator argument and matching
query value. An executable test asserts many distinct keys and checks their
rule/input linkage rather than treating IDs or unrelated fixture variation as
meaningful entropy.

Grammar-mode anchors in the unmodified v3.0.17 `src/parser/seclang-parser.yy` include `expression`, `variables_pre_process`, `variables_may_be_quoted`, `op`, and `actions_may_quoted`; scanner token behavior is in `src/parser/seclang-scanner.ll`. The derivation walker records visits locally while building recursive variable-list shapes with plain/excluded/counted members, variables, operators, transformations, and recursive action sequences. It additionally chooses among 21 safe configuration directive spellings: the former eight plus argument and JSON-depth limits, PCRE limits, XML settings, argument separator, cookie format 0, status-engine setting, response MIME types/clear, and collection timeout. Values are fixed to harmless legal forms; no external-file, upload-path, remote-rule, or other resource-loading directives are generated. Directive configuration is orthogonal to candidate-specific rules and synthetic transactions; it does not claim those settings affect every transaction. This remains a bounded grammar-informed sampler, not a complete grammar implementation; argument escaping and chain shapes are narrow, and macro/phase interactions are not comprehensive. The terminal sampler includes 93 implemented scanner variable spellings (including `REQBODY_*`) and excludes `WEBSERVER_ERROR_LOG`, whose v3.0.17 parser explicitly reports unsupported. Count modifiers are attribute-constrained to collection variables; scalar targets can only be plain or excluded. Literal and regex dictionary selectors derive from official variable productions; selectors vary and regex selectors match populated synthetic host keys. Mutations retain synthetic transactions.

## Local reference smoke check (development evidence)

### Repeatable multi-seed grammar self-test

From the repository root, run `cd verification/juniper` followed by
`./reference-check.sh`. It requires pkg-config ModSecurity 3.0.17, C++17,
YAJL, Python 3 and Cargo. The script runs the locked grammar generator for
seeds 62912, 99123 and 20261214, exactly 1,024 cases per seed; compiles
`reference-batch.cpp` using
`g++ -std=c++17 reference-batch.cpp $(pkg-config --cflags --libs modsecurity yajl) -o /tmp/jb`;
then checks both loader totals and batch output record/load counts are exactly
1,024 accepted for each seed. Cases without expectations are categorized as
`observed-only, no expected field`, never a pass; a file with no checked
expectations exits 3. A case is `checked-fail` if any transaction fails, and
cannot be `checked-pass` unless every transaction has passing expectations.
The script includes ordered pass/fail/unobserved regression cases, and tests
malformed assertions and an intentional mismatch. Structured JSONL preserves ordered stage/transaction typed
RuleMessage IDs and ordinals, actual host return values, executed and omitted
phases, and intervention fields. It never extracts authoritative IDs from free
form diagnostics. This is a generator self-test against the unmodified local
3.0.17 API, not a formal comparator or Rust-engine differential evidence.
For the fixed combination seed (24301, 512), the harness now requires all
cases to satisfy their predeclared expectations, and exits nonzero otherwise.
It reports callback IDs, structured audit IDs and interventions per
transaction. Inspection identified one generator pairing defect: a positive
expectation was assigned to `setvar:tx.juniper=+1,pass`, but this action does
not emit the RuleMessage required by the independent callback/audit witness.
Combination generation now adds `log` to that branch so the expectation is
independently observable. Prior 400/112 classification observations were
captured before the current witness correction and are not current pass-rate
evidence. Review individual JSONL
observations before treating any disagreement as a ModSecurity behavior
finding. Callback and audit IDs have different scopes: callback IDs are
RuleMessage callback events, while audit IDs are messages retained in H audit
JSON. Disruptive actions can interrupt phase execution and host intervention
queries consume/reset evidence, so neither channel is interchangeable.

### Semantic coverage map (official v3.0.17 parser)

| Implemented generator alternative | Official source production / lines | Omission / cause / next action |
|---|---|---|
| Rule expression, SecAction, variables, operator and action envelope | `seclang-parser.yy:1116` (`expression`); `:887-911` (`actions`, `actions_may_quoted`); `:914-953` (`op`) | Grammar is sampled, not exhaustive; expand only with reference-loader checks. |
| Variable lists, pipe members, exclusion/count modifiers, quoted form | `:1853-1901` (`variables`, preprocessing and list); `:1941+` (`var`) | Scalar count forms constrained away because modifiers are collection-specific; preserve legal attribute constraints and add targeted fixtures. |
| Recursive action sequence; transformation nodes | `:898-911` (`actions_may_quoted`); `:2716+` (`act`); scanner `seclang-scanner.ll` transformation tokens | Parameter escaping and complete action/value grammar not modeled; add alternatives with per-case loader validation. |
| 93 variable spellings; 30 operator forms; 36 transformation names | `:1941+` (`var`); `:914+` (`op`); `:2716+` (`act`) plus scanner token rules | `WEBSERVER_ERROR_LOG` explicitly unsupported by parser; omitted as unsupported. File-check operators omitted because local reference lacks required file-check configuration; next action is safe fixture/config support, not external files. |
| 21 safe configuration directive spellings | Parser configuration productions in `seclang-parser.yy` (configuration section before `expression`); selected fixed harmless values | Resource-loading / external-file / upload-path / remote-rule directives omitted to prevent external effects; remain omitted unless safe isolated synthetic semantics can be demonstrated. Config is orthogonal and not claimed to affect each transaction. |
| Chained rules, runtime macros, synthetic request inputs | `:1116+` expression alternatives and scanner macro/variable tokens | Chain shapes and macro/phase interactions are narrow; broaden with isolated public-loader and effect fixtures. |

The line references identify the unmodified source at
`/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`; exact alternatives
remain bounded sampler coverage, not a claim of full grammar compatibility.

Current reproducible profile parameters and bounded public-reference outcomes
(`reference-check.sh`, installed unmodified v3.0.17): grammar seed 62912, 512
cases, 512 accepted; combination seed 24301, 512 semantically paired cases,
512 accepted; mutation seed 991737, 512 parent-derived candidates, 342
accepted / 170 rejected; foundation seed 7, four cases with two asserted host
interventions (418 and 403). Grammar sampler categories include 93 implemented
variable spellings, 30 operator forms, all 36 transformation grammar tokens,
20 non-disruptive action-node choices plus eight tails, recursive target lists,
SecAction, macros, chains, quoting, and eight selected configuration directives.
These counts describe sampled/modelled coverage and loader/effect smoke only;
they are not formal differential case credit or a completeness claim.
The script also classifies mutation outcomes: each malformed-regex and
unknown-action mutation must be rejected by the reference loader, while
accepted parent-derived node edits must load successfully. The actionless
structural alternative is recorded separately because its loader result is
version behavior rather than assumed from its syntax label.

Against the installed, unmodified ModSecurity `3.0.17` public API (`pkg-config --modversion modsecurity`), a temporary C++ loader harness called `modsecurity::msc_rules_add` for 250 generated rules in each of `grammar`, `combination`, and `foundation` mode (`--seed 99`). All 750 returned nonnegative load results. This samples loader acceptance only; it does not establish execution equivalence, all-seed validity, or mutation rejection quality. The harness was kept outside the repository and is not a runtime dependency.

After expanding target-list derivation, the generator was sampled via the public `RulesSet::loadFromUri` loader: `--seed 99 --count 100 --mode grammar` produced **100/100 accepted** cases. This was a local diagnostic using extracted unchanged `rules` payloads and a temporary C++ loop, not a committed reference test suite. It establishes only loader acceptance for that seed/profile; no transactions were executed, and combination, mutation, or other seeds were not covered. The earlier 750-case evidence is from a predecessor sampler and must not be treated as verification of the current checkpoint.

The committed `reference-smoke.cpp` also accepts a generated rules file and expected intervention status. With the installed public API, `--seed 7 --count 3 --mode foundation` case index 2 was loaded and executed with a synthetic `GET /` transaction; the generated `REQUEST_URI @rx ^/` deny rule produced the expected host intervention status **403**. Reproduce by compiling with `g++ -std=c++17 verification/juniper/reference-smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/juniper-reference-smoke`, extracting case 2's `rules` string to `/tmp/generated.rules`, then running `/tmp/juniper-reference-smoke /tmp/generated.rules 403`. This is one public-reference effect smoke, not differential Rust-engine validation.

`reference-loader-check.cpp` provides a public-API batch loader check for
acceptance/rejection candidates. Compile with
`g++ -std=c++17 -Wall -Wextra -Werror verification/juniper/reference-loader-check.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/juniper-reference-loader`
and pass extracted rules files as arguments; it reports per-file acceptance and
summary counts. A mutation sample using seed 991737 and 512 cases gave 342
accepted / 170 rejected on installed unmodified ModSecurity 3.0.17. This is
bounded loader evidence only, not an assertion about every mutation or
transaction behavior.

Run `verification/juniper/reference-check.sh` from the repository root to
reproduce 512-case grammar and semantically paired combination loader samples,
the pinned mutation loader sample, and two foundation host-effect assertions.
It requires the locally installed
ModSecurity 3.0.17 development package, `pkg-config`, a C++17 compiler, Python 3,
and Cargo. It uses temporary files under `/tmp`, no network, and synthetic
transactions only. The mutation count is a version/build-specific smoke
expectation, not a universal API guarantee.

Earlier mutation sampler diagnostic (before the latest structural mutation addition) on the same unmodified loader: `--seed 99 --count 100 --mode mutation` yielded 50 accepted and 50 rejected. The rejection cases are divided evenly between malformed regex (`@rx [`, which fails operator initialization) and an unknown action (`invalidAction`); both retained a synthetic transaction. This is bounded evidence for those exact mutations only. An earlier unknown-operator experiment showed such tokens may be interpreted as runtime regexes, motivating the invalid-regex mutation instead.

Foundation growth was sampled with seed 123 and one million emitted cases. SHA-256 over each case's `rules` plus canonicalized `transactions` (excluding `id`) yielded 1,000,000 distinct payloads. This is a generator smoke measurement, not proof of differential-valid or distinct effective rule semantics: the profile deliberately varies query/path/body host input to support functional checks.

## Development

Run `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, `cargo llvm-cov --summary-only`, `cargo audit`, and `cargo deny check advisories bans sources licenses` from this directory. The workspace currently has no third-party crates, so there are no direct/transitive crate versions requiring the 336-hour pubtime check; `Cargo.lock` contains only the workspace package. Latest local checks: 25 tests passed, Clippy/fmt passed, LLVM coverage 95.62% lines, audit clean, deny advisories/bans/licenses/sources clean.

Additional reference check on the current source: seed 7 foundation cases 0–3
all loaded and completed a synthetic GET transaction through the unmodified
installed ModSecurity 3.0.17 public API using `reference-smoke.cpp`. Case 2's
generated URI regex deny produced status 403; cases 0, 1, and 3 had no
intervention. The harness does not inject a Host header absent from the case.
This verifies a single
intervention and three non-interventions only; it does not test TX probes,
response processing, or differential behavior.

Latest bounded official-loader check (unmodified installed v3.0.17, public `RulesSet::loadFromUri`, seed 20261213, 128 cases/profile): grammar 128/128 accepted, combination 128/128 accepted, foundation 128/128 accepted, mutation 96 accepted/32 rejected. The mutation rejects are the malformed-regex and unknown-action alternatives; valid mutation alternatives loaded. Rules were extracted from individually generated v1 JSON lines and passed to a temporary API-only loader loop. This is bounded loader evidence, not execution/differential proof. `reference-smoke.cpp` additionally confirmed the previously documented foundation case host intervention. No reference loader/effect evidence is claimed for all generated rules or transactions.

After broadening `op` alternatives and chain fixture derivation, a fresh seed 99123 grammar sample of 512 cases loaded successfully (512/512) through the unmodified installed ModSecurity 3.0.17 public RulesSet API. It exercises the currently sampled chain forms but is not a claim of complete grammar acceptance or transaction equivalence.

Latest mutation/profile loader sample (unmodified public v3.0.17 API, seed 8123, 512 rules each): grammar 512 accepted; combination 512 accepted; foundation 512 accepted; mutation 342 accepted and 170 rejected. This includes valid node edits plus rejection candidates, including action-node removal. The earlier 100-case mutation sample above predates the structural mutation and must not be conflated with these results. Loader outcomes only, not differential behavior.

A focused check of the new literal/regex `DICT_ELEMENT` selector derivation used seed 7171, 512 grammar cases, and the unmodified v3.0.17 public loader; all 512 loaded successfully. Selector regexes are paired with host keys that they match. This remains loader-only evidence.

After composing action sequences from independently derived action nodes, seed 5522 yielded 256/256 loader-accepted cases in grammar, combination, and foundation modes; mutation produced 172 accepted/84 rejected, using the unmodified installed v3.0.17 RulesSet API. This checks loader parsing/initialization only, not action effects.

After recursive transformation-node composition, seed 3344 generated 256 cases/profile checked with the unmodified installed reference loader: grammar 256/256 accepted, combination 256/256, foundation 256/256, mutation 172 accepted/84 rejected. This samples loader initialization only and does not assess transformation results.

Recursive target-list growth and modifier propagation were sampled against the unmodified v3.0.17 public loader with seed 4162 (256 cases/profile): grammar, combination, and foundation each loaded 256/256; mutation loaded 172 and rejected 84. Unit reachability tests independently establish depths 1–4 and all three modifier categories; loader evidence does not establish target runtime semantics.

The committed C++ public-API smoke executable can also verify a generated TX write/read host effect. For seed 7, foundation index 1 generates `ARGS @contains hit` with `setvar:tx.juniper=1`, followed by a `TX.juniper @streq 1` deny rule. Extract that case's rules and run `/tmp/juniper-reference-smoke /tmp/generated.rules 418 '/?x=hit&case=1' POST`; with ModSecurity 3.0.17 this produces the expected host intervention status **418**. The test exercises a generated transaction fixture; it remains a single bounded reference effect check, not differential validation.

The runtime-string variable alternatives were checked with seed 991 and 256 grammar cases through the unmodified v3.0.17 public loader; all 256 loaded. This is syntax/initialization evidence only; macro expansion values and transaction results are not comprehensively checked.

Quoted and unquoted action forms were tested against the v3.0.17 public loader after the scanner rejected unquoted comma-separated action text. The generator now uses either a quoted recursive action list or unquoted standalone `id:<n>`. With seed 555, 512 grammar cases loaded 512/512. This is sampled parser/initializer evidence, not comprehensive syntax proof.

Rule IDs use non-overlapping per-expression ranges for primary rules, SecAction, chains, runtime-macro rules, generic TX probes, and the foundation TX effect rule. Unit tests exercise representative overlapping-index cases to ensure each complete generated rule file has unique IDs (required for v3.0.17 loader acceptance).

The expanded variable-terminal/collection-attribute sampler was checked on seed 8080, 1,024 grammar cases, using the unmodified installed v3.0.17 public loader: 1,024/1,024 accepted. This follows alias spellings in `seclang-parser.yy` / `seclang-scanner.ll`; one explicitly unsupported variable terminal is intentionally omitted. The sample is not full variable behavior coverage.

Current-checkout reference effect rerun: built `reference-smoke.cpp` against `pkg-config modsecurity` (3.0.17), generated seed 7 foundation indices 1 and 2, and passed the unchanged rules payloads to the public transaction API. Index 1 (`POST /?x=hit&case=1`) exercised ARGS matching, `setvar:tx.juniper=1`, and the following TX rule's 418 intervention; index 2 (`POST /needle.txt?x=hit&case=2`) exercised the URI regex deny and 403 intervention. Both exited successfully. The harness supplies method/URI and connection details but does not replay request headers, request/response body, response phase, ordered multi-transaction state, or probe snapshots. This is two targeted reference effects, not broad transaction or differential validation.

Action-node breadth includes TX mutation (case-varying arithmetic), expiration, capture, message/logdata, tag/severity, log/nolog, rev/ver/accuracy/maturity metadata, synthetic setenv, auditlog controls, multiMatch, and ctl engine mode. Recursive derivations preserve action order and finish with a selected pass/deny/allow/redirect tail. Reachability tests assert these categories; the current grammar profile is checked with the reference loader through the reproducible script. Metadata/log/setenv/control effects are not fully host-observed.

The grammar-mode operator derivation now covers 30 alternative operator forms
from the official parser's `op` production, including argumentless validation
and detection operators, numeric comparisons, string comparisons, IP match,
and negated forms, including card/identity verification and global regex.
Optional file-inspection operators are omitted because the
local reference build rejects them without external inspection setup. A
deterministic reachability test exercises the emitted alternatives. This is
still a finite modeled subset, not the entire operator production or semantic
compatibility guarantee.

The recursive transformation-node sampler has also been widened from 10 to 36
names drawn from the v3.0.17 `act` transformation alternatives. A fresh
512-rule grammar sample (seed 883401) loaded in full through the unmodified
installed reference `RulesSet::loadFromUri` API. This bounded parser check does
not verify transformation results; the sampler continues to compose one to
three distinct nodes (or exclusive `t:none`).

Current-checkout repeatable reference effect check (seed 7, foundation indices
1 and 2): the public API harness compiled against `pkg-config modsecurity`
3.0.17 and executed both generated rule files. Index 1 matches `ARGS:x`, sets
`TX.juniper`, and the subsequent TX condition causes the expected 418
intervention. Index 2 matches the URI and produces the expected 403
intervention. Reproduce with the documented extraction procedure above and
`/tmp/juniper-reference-smoke /tmp/juniper-1.rules 418 '/?x=hit&case=1' POST`,
then `/tmp/juniper-reference-smoke /tmp/juniper-2.rules 403
'/needle.txt?x=hit&case=2' POST`. The first case emitted a reference warning
callback because no logger callback is installed; the observed intervention
assertions succeeded. This remains a narrow self-test, not an engine differential
run or comprehensive generated-transaction validation.
