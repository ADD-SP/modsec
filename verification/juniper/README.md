# Juniper grammar-based case generator

Juniper emits the v1 batch transport, one compact JSON case per line. It is a standalone tool and does not depend on or link to the engine. Rules use ModSecurity SecLang directives and synthetic, local-only transactions.

```sh
cargo run --release -- --seed 17 --count 100 --mode mixed --offset 0
```

Modes: `grammar`, `combination`, `mutation`, `mixed`, and `foundation`. `--seed` and `--count` are required; offset defaults to zero. The global case index controls selection, so adjacent shards with one seed reproduce the unsharded stream. Mutation mode retains a synthetic transaction even for malformed candidates, so a reference acceptance remains executable and rejection still has input context. Foundation is a focused subset: method/URI/ARGS/header conditions, basic transformations, TX updates/readback, pass/log and deny/status actions. It is intended for early acceptance/rejection and effect checks, not broad compatibility claims.

Coverage dimensions include request variables, response status, scalar and collection operators, transformation selection, disruptive and non-disruptive actions, TX arithmetic/readback, syntactic rejection, and request header/body/URI inputs. Combination mode constrains eight target/operator pairs to matching synthetic method, URI/query, header/cookie, body, or client-IP data; it limits transforms to value-preserving forms and actions to pass/log, TX set, and deny/status. Grammar/mixed profiles remain broader and may include nonmatching combinations. Randomness changes meaningful rule selections and inputs, not cosmetic identifiers alone. IDs are opaque and not unique-case evidence.

Grammar-mode anchors in the unmodified v3.0.17 `src/parser/seclang-parser.yy` include `expression`, `variables_pre_process`, `variables_may_be_quoted`, `op`, and `actions_may_quoted`; scanner token behavior is in `src/parser/seclang-scanner.ll`. The derivation walker records visits locally while building recursive variable-list shapes with plain/excluded/counted members, variables, operators, transformations, and recursive action sequences. Action sequences combine zero to two non-disruptive `act` nodes with one terminal pass/deny node, preserving valid ordering while creating many semantic combinations. Transformation lists are likewise built from one to three distinct `t` nodes (or exclusive `t:none`) rather than selected as fixed sequences. `SecAction`, TX macro use, and chain constructs are emitted by index-selected productions around the primary rule. Two-rule chain nodes now select among four parent/child operator-target combinations and construct a matching synthetic method/URI. This remains a bounded grammar-informed sampler, not a complete grammar implementation: configuration directives are minimal, argument escaping and chain shapes are narrow, and macro/phase interactions are not comprehensive. Literal and regex dictionary selectors derive from the official `var -> VARIABLE_* DICT_ELEMENT | DICT_ELEMENT_REGEXP` family; query/header/cookie keys vary and regex selectors match populated synthetic host keys. Mutations begin from a derived parent and select among nine edits: malformed regex and unknown action, valid target/operator and ARGS changes, exclusion/count target-list forms, a changed setvar node, a changed transformation sequence, and removal of the actions node as a structural rejection mutation. All retain synthetic transactions. The latest 512-case grammar loader smoke is recorded below; generated cases must still be run through both engines for differential credit.

## Local reference smoke check (development evidence)

Against the installed, unmodified ModSecurity `3.0.17` public API (`pkg-config --modversion modsecurity`), a temporary C++ loader harness called `modsecurity::msc_rules_add` for 250 generated rules in each of `grammar`, `combination`, and `foundation` mode (`--seed 99`). All 750 returned nonnegative load results. This samples loader acceptance only; it does not establish execution equivalence, all-seed validity, or mutation rejection quality. The harness was kept outside the repository and is not a runtime dependency.

After expanding target-list derivation, the generator was sampled via the public `RulesSet::loadFromUri` loader: `--seed 99 --count 100 --mode grammar` produced **100/100 accepted** cases. This was a local diagnostic using extracted unchanged `rules` payloads and a temporary C++ loop, not a committed reference test suite. It establishes only loader acceptance for that seed/profile; no transactions were executed, and combination, mutation, or other seeds were not covered. The earlier 750-case evidence is from a predecessor sampler and must not be treated as verification of the current checkpoint.

The committed `reference-smoke.cpp` also accepts a generated rules file and expected intervention status. With the installed public API, `--seed 7 --count 3 --mode foundation` case index 2 was loaded and executed with a synthetic `GET /` transaction; the generated `REQUEST_URI @rx ^/` deny rule produced the expected host intervention status **403**. Reproduce by compiling with `g++ -std=c++17 verification/juniper/reference-smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/juniper-reference-smoke`, extracting case 2's `rules` string to `/tmp/generated.rules`, then running `/tmp/juniper-reference-smoke /tmp/generated.rules 403`. This is one public-reference effect smoke, not differential Rust-engine validation.

Earlier mutation sampler diagnostic (before the latest structural mutation addition) on the same unmodified loader: `--seed 99 --count 100 --mode mutation` yielded 50 accepted and 50 rejected. The rejection cases are divided evenly between malformed regex (`@rx [`, which fails operator initialization) and an unknown action (`invalidAction`); both retained a synthetic transaction. This is bounded evidence for those exact mutations only. An earlier unknown-operator experiment showed such tokens may be interpreted as runtime regexes, motivating the invalid-regex mutation instead.

Foundation growth was sampled with seed 123 and one million emitted cases. SHA-256 over each case's `rules` plus canonicalized `transactions` (excluding `id`) yielded 1,000,000 distinct payloads. This is a generator smoke measurement, not proof of differential-valid or distinct effective rule semantics: the profile deliberately varies query/path/body host input to support functional checks.

## Development

`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`. No third-party crates are currently used, therefore there are no direct or transitive crate versions to age-check. Cargo.lock records the dependency-free workspace.

Additional reference check on the current source: seed 7 foundation cases 0–3
all loaded and completed a synthetic GET transaction through the unmodified
installed ModSecurity 3.0.17 public API using `reference-smoke.cpp`. Case 2's
generated URI regex deny produced status 403; cases 0, 1, and 3 had no
intervention. The harness adds its own Host header. This verifies a single
intervention and three non-interventions only; it does not test TX probes,
response processing, or differential behavior.

Latest bounded official-loader check (unmodified installed v3.0.17, public `RulesSet::loadFromUri`, seed 20261213, 128 cases/profile): grammar 128/128 accepted, combination 128/128 accepted, foundation 128/128 accepted, mutation 96 accepted/32 rejected. The mutation rejects are the malformed-regex and unknown-action alternatives; valid mutation alternatives loaded. Rules were extracted from individually generated v1 JSON lines and passed to a temporary API-only loader loop. This is bounded loader evidence, not execution/differential proof. `reference-smoke.cpp` additionally confirmed the previously documented foundation case host intervention. No reference loader/effect evidence is claimed for all generated rules or transactions.

After broadening `op` alternatives and chain fixture derivation, a fresh seed 99123 grammar sample of 512 cases loaded successfully (512/512) through the unmodified installed ModSecurity 3.0.17 public RulesSet API. It exercises the currently sampled chain forms but is not a claim of complete grammar acceptance or transaction equivalence.

Latest mutation/profile loader sample (unmodified public v3.0.17 API, seed 8123, 512 rules each): grammar 512 accepted; combination 512 accepted; foundation 512 accepted; mutation 342 accepted and 170 rejected. This includes valid node edits plus rejection candidates, including action-node removal. The earlier 100-case mutation sample above predates the structural mutation and must not be conflated with these results. Loader outcomes only, not differential behavior.

A focused check of the new literal/regex `DICT_ELEMENT` selector derivation used seed 7171, 512 grammar cases, and the unmodified v3.0.17 public loader; all 512 loaded successfully. Selector regexes are paired with host keys that they match. This remains loader-only evidence.

After composing action sequences from independently derived action nodes, seed 5522 yielded 256/256 loader-accepted cases in grammar, combination, and foundation modes; mutation produced 172 accepted/84 rejected, using the unmodified installed v3.0.17 RulesSet API. This checks loader parsing/initialization only, not action effects.

After recursive transformation-node composition, seed 3344 generated 256 cases/profile checked with the unmodified installed reference loader: grammar 256/256 accepted, combination 256/256, foundation 256/256, mutation 172 accepted/84 rejected. This samples loader initialization only and does not assess transformation results.

Recursive target-list growth and modifier propagation were sampled against the unmodified v3.0.17 public loader with seed 4162 (256 cases/profile): grammar, combination, and foundation each loaded 256/256; mutation loaded 172 and rejected 84. Unit reachability tests independently establish depths 1–4 and all three modifier categories; loader evidence does not establish target runtime semantics.
