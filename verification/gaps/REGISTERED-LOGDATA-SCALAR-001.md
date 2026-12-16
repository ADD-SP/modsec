# REGISTERED-LOGDATA-SCALAR-001

- Category: missing extension capability
- Status: implemented; independent paired stock control remains post-merge
- Scope: Rust API only, direct registered bare scalar macro in retained logdata of a non-chain matching method rule, with the variable not a target.
- Discovery: T-1752; prior evidence and distinction from direct-target composition are recorded in #871 (public #7765496843) and #873 (`LOGDATA-MACRO-ADMISSION-001`). #888 covers direct-target composition only and does not cover this macro route.
- Expected: registered scalar value is resolved at transaction logdata expansion; unknown/native macros keep native resolution; provider failure remains a typed failure and must not yield a fabricated message.
- Implementation evidence: `crates/modsec/tests/registered_variable_logdata.rs`; `crates/modsec/examples/registered_variable_logdata.rs`; `docs/extensions.md` and its Chinese counterpart.
- Limits: no chain, response or assignment consumer; multiple and keyed provider results are explicit typed errors. No native extension equivalent. Independent v3.0.17 paired stock control has not been run.
- Verification: run `cargo test -p modsec --test registered_variable_logdata --locked` on the PR SHA; extend here with independent paired evidence after merge.
