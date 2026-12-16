# Registered scalar in ordinary rule messages

- Category: feature increment / compatibility evidence
- Status: implemented, author self-test; independent native comparison and review pending
- Scope: Rust registered bare scalar expansion in matched, ordinary non-chain `msg` templates, including updated message templates and retained observer byte metadata.
- Not in scope: provider values in TX assignment expressions, keyed projection, chain continuation, native registered-provider behavior.
- Source: ModSecurity v3.0.17 (mission Appendix A archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`); local Rust source at the task base and current implementation checkpoint.
- Rust regression command: `cargo test -p modsec --test registered_variable_logdata --locked`.
- Native control: use the same literal rule text in `ordinary_builtin_literal_control_uses_same_rule_files`; `TX.fruit` is supplied through the Rust transaction API. This checks only the built-in literal macro, not native provider registration.
- Results and detailed command/revision ledger are recorded in the PR evidence comment. The case suite distinguishes absent from explicit empty, lazy nonmatch, unknown syntax, typed provider error, retained message, and updated template. Observer byte equivalence is covered by message byte metadata tests for retained bytes; this does not assert native provider parity.
- §6.4: no FFI, unsafe block, unsafe impl, or changed unsafe-dependent contract identified in this increment; no project-authored unsafe object is indirectly affected.
