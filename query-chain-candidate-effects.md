# Query-chain candidate effects (FAST, measured scope)

This note records a narrow compatibility observation for ordinary positive `ARGS_GET:fruit` chain members. It is not a claim about other selectors, negative operators, `multiMatch`, transformed captures, persistent/custom actions, or general capture timing.

## Result

With repeated query parameters `fruit=pears&fruit=plums`, an anchored capture rule in a pass/log chain observes both matching candidates. The baseline Rust implementation produced one scalar increment and one assignment using only `plums`; the unmodified ModSecurity 3.0.17 reference produced two increments and appended both captured values in reverse occurrence order (`seed-plums-pears`). The child ran once, received the capture corresponding to the first processed match (`pears`), and a later child miss did not undo already-observed candidate effects. A no-match case leaves the seeded values unchanged. The regression also checks phase-two visibility when body access is on, retained earlier messages, and transaction isolation.

The native-before/source-Rust-before measurements and inspectable reproduction inputs, clients, commands, version record and unmodified raw output are in [`verification/gaps/T2079-query-chain-candidate-effects/evidence/`](verification/gaps/T2079-query-chain-candidate-effects/evidence/). It was participating designer evidence, not independent review. The implementation commit adds a shared integration-test module at `crates/modsec/tests/chained_rules/query_candidate_effects.rs`.

## Reproduction and boundaries

`evidence/reproduce.sh` accepts repository path and evidence root; it builds a temporary Rust client from the recorded baseline and a C++ client against installed `pkg-config modsecurity` and runs both against identical fixture paths and ordered inputs. See `evidence/REPORT.md` for versions, exact commands, SHA-256 values, raw-output mapping, and limitations. Current-head AFTER comparison is separately recorded in the PR / evidence update; baseline measurements must not be mistaken for post-change confirmation.

Synthetic benign fruit labels only. No real policy, corpus, traffic, intervention APIs, instrumentation, security or vulnerability testing was used. No FFI, unsafe code or dependency changes are part of the implementation.
