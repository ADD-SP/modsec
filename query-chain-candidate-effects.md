# Query-chain candidate effects (FAST, measured scope)

This note records a narrow compatibility observation for ordinary positive `ARGS_GET:fruit` chain members. It is not a claim about other selectors, negative operators, `multiMatch`, transformed captures, persistent/custom actions, or general capture timing.

## Result

With repeated query parameters `fruit=pears&fruit=plums`, an anchored capture rule in a pass/log chain observes both matching candidates. The baseline Rust implementation produced one scalar increment and one assignment using only `plums`; the unmodified ModSecurity 3.0.17 reference produced two increments and appended both captured values in reverse occurrence order (`seed-plums-pears`). The child ran once, received the capture corresponding to the first processed match (`pears`), and a later child miss did not undo already-observed candidate effects. A no-match case leaves the seeded values unchanged. The regression also checks phase-two visibility when body access is on, retained earlier messages, and transaction isolation.

The paired BEFORE and implementation-head AFTER measurements, inspectable reproduction inputs, clients, commands, version records and raw output are in [`verification/gaps/T2079-query-chain-candidate-effects/evidence/`](verification/gaps/T2079-query-chain-candidate-effects/evidence/). The AFTER report binds the product implementation to published `f3167537aba2a7fc9caed3f4aa7bb59bb730467d`: 0/60 differing ordered transactions against unchanged native observations, versus 36/60 BEFORE. Subsequent commits only add tests, documentation/evidence, and formatting; production source is unchanged. These measurements are participating-designer evidence, not independent verification. The implementation adds a shared integration-test module at `crates/modsec/tests/chained_rules/query_candidate_effects.rs`.

## Reproduction and boundaries

`evidence/reproduce.sh` accepts repository path and evidence root; it builds a temporary Rust client from the recorded baseline and a C++ client against installed `pkg-config modsecurity` and runs both against identical fixture paths and ordered inputs. See `evidence/REPORT.md` for versions, exact commands, SHA-256 values, raw-output mapping, and limitations. The report gives the AFTER head, command, configuration, versions and explicit limitation that native observations were validly reused from the paired BEFORE run rather than rebuilt/rerun. This is implementation-head evidence, not independent verification or a claim about unrelated later main changes.

Synthetic benign fruit labels only. No real policy, corpus, traffic, intervention APIs, instrumentation, security or vulnerability testing was used. No FFI, unsafe code or dependency changes are part of the implementation.
