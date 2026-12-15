# T1091 — RESOURCE assignment while binding is pending

- Category: semantic difference (fixed narrowly; residual readback macro limitations remain)
- Status: partial; ordinary bound literal scalar RESOURCE members in retained logdata are implemented; not closed
- Discovery revision: `ef8f09ce4ef99cb985c7c887c3a3d0b6f5b9eebf`
- Related public evidence: #589 comments #7745837220, #7745921023, and exact-fixture supplement #7745959057
- Synthetic labels only; no real identifiers, sessions, data, or traffic.

## Exact observed fixture

```apache
SecRuleEngine On
SecAction "id:78101,phase:1,pass,log,initcol:resource=fruit,setvar:resource.fruit=plum"
SecAction "id:78105,phase:1,pass,log,msg:'readback',logdata:'fruit=%{RESOURCE:fruit}'"
SecRule RESOURCE:fruit "@streq plum" "id:78102,phase:1,pass,log,msg:'fruit readback plum'"
SecRule RESOURCE:fruit "@streq mango" "id:78103,phase:1,pass,log,msg:'fruit readback mango'"
```

Native v3.0.17 result (public C++ API, unmodified installed library): load succeeds and native processing completes; readback log data is `fruit=`, with neither selector rule reported matched. Raw output and native source/command are preserved in public discussion evidence #7745837220 (artifacts `6760cd75-cf12-4f77-840d-04c42c01806e`, `da890c69-cb4c-4e97-b386-de218d271eee`); fixture bytes `a990118b-9ab3-4587-9a19-a9a516321c4d`. Exact commands and pkg-config v3.0.17 environment are in that comment. The subsequent exact byte supplement is #7745959057.

I independently reran the fixture locally on the assigned checkout. Native command:
```sh
g++ -std=c++17 -Wall -Wextra $(pkg-config --cflags modsecurity) /tmp/native1091.cpp $(pkg-config --libs modsecurity) -o /tmp/native1091
/tmp/native1091 /tmp/same1091.rules
```
The isolated local client source is artifact `fca389d8-7c76-4130-93b6-8a1816c18d44`; raw output and normalized observation are artifact `6e41d78f-1dba-43df-9a45-0bdb13380d32`. The local fixture is `/tmp/same1091.rules`; pkg-config reports `3.0.17`. Raw output: `load=4`; connection and URI processing each return `1`; request headers return `1`; callback emits the `78105` readback message with `[data "fruit="]`. The only nondeterministic field is the callback unique ID. Normalized observation: load accepted all 5 directives; phase completed; readback was empty; neither 78102 nor 78103 matched. This is a benign in-process fixture only.

On Rust checkout `ef8f09ce4ef99cb985c7c887c3a3d0b6f5b9eebf`, the same fixture loads but fails during processing with `State(InvalidSetVar("setvar:resource.fruit=plum"))` before observable readback. Raw Rust output: `c117fb2e-e84c-4c2b-ae44-66e581375008`. These are retained raw observations; no normalization was needed. Public evidence supplies exact independent-client commands.

After the assignment fix, the exact-fixture probe reached logdata and returned `InvalidMacro("RESOURCE:fruit")`. This increment adds retained-logdata projection for valid literal scalar members (`RESOURCE:member`): it reads only from the transaction's committed resource key and shared collection store, maps an absent key/member to empty, and leaves pending binding semantics untouched. Public-API regressions cover the full original same-action fixture (empty readback), a committed positive value over separate actions and fresh transactions, absent members, and a changed synthetic value. Invalid member syntax remains a typed `InvalidMacro`; there is no arbitrary lookup or store lifecycle change.

Native comparison for the exact original fixture is the independently recorded v3.0.17 result above: `fruit=` and neither selector matches. Native v3.0.17 public-API comparisons were subsequently run independently against the shared original and discriminating logdata controls (agent report artifact `5fcfe3eb-da0c-4242-a1c9-7b738dd7d067`; complete reproducible client/fixtures/commands/raw output bundle `f10ed10f-3d39-45ce-8ae6-03893db1fc45`). The unchanged installed library was v3.0.17, called through `tx.m_rulesMessages` and each `m_rule.m_ruleId`, `m_message`, and `m_data`; conclusions below are based on actual logdata, not selector outcomes. Loads accepted and completed request processing. The exact original same-action fixture retained rule 78105 with raw `fruit=`. In the separate-action positive+absent fixture, each of two sequential fresh transactions retained rule 78203 with `fruit=plum;absent=`. In the changed-value control, rule 78213 retained `fruit=mango`. A separate selector control had only 79204 match in each of two transactions; original selectors 78102/78103 did not match. Connection, URI and headers each processed once. Thus the measured public macro outputs agree with the regression expectations for these controls. This does not cover read-only persistence (each positive transaction repeats the binding/write), LMDB-enabled behavior, reversed action order, or same-action writes against a previously committed key. The implementation and compatibility claim remain limited to ordinary retained logdata with bound literal scalar members and these synthetic controls.

## Distinguishing control and scope

Separate actions (`initcol:resource=fruit`, then `setvar:resource.fruit=plum`) were independently compared against native using the same literal `RESOURCE:fruit` selectors in two sequential GET transactions. Both sides matched plum only; mango and empty-value controls did not match. Raw native/Rust outputs `ef887279-1b2e-4fbe-b1d5-f61a9c2eaa25` / `9712fa04-9981-46c1-88d9-443292d6067e`; fixture `1f49caaf-1a5c-40a4-98c6-d5acdb88a335`; reproducible commands in #7745921023. This control establishes that separately committed binding permits the write; it does not establish same-action writes to an already-bound key or reversed directive order.

## Root cause and implementation

The Rust executor deferred committing `initcol` until action-list completion, while the RESOURCE assignment path treated absence of the currently committed key as an invalid assignment. Native observation shows this specific same-action pending-binding assignment completes without making `plum` readable. Rust now treats it as a no-op only when there is no committed key and this same action list has a pending RESOURCE binding. Truly unbound RESOURCE assignments retain their error path; malformed member/value errors remain errors. Regression: `crates/modsec/tests/resource_binding_action.rs` preserves the same-action rule selectors plus the distinct two-action/two-transaction positive and fruit controls.

The exact fixture's `logdata:'fruit=%{RESOURCE:fruit}'` could not be directly exercised in the Rust regression: current Rust macro expansion reports `InvalidMacro("RESOURCE:fruit")`. That is a separate unsupported macro-readback gap, not converted to empty or swallowed. The permanent regression tests selector readback and the observed native empty/no-match behavior; original exact bytes and raw outcomes remain recorded above. Reversed action order and same-action write with an already-committed prior key are not claimed.
