# RULE-MSG-DIRECT-001: dynamic current-rule message predicates

**Status:** fixed for direct predicates; ordinary `setvar` RHS expansion remains unsupported and is tracked separately. This check does not alter tag-update behavior or external logging.

## Reproduction and evidence

The unmodified ModSecurity 3.0.17 installation and the Rust engine were run against the exact same physical `RULE-MSG-DIRECT-001/fruit.conf` file. Native client is the checked-in C++17 public-API client; Rust client is `crates/modsec/examples/t1445_measure.rs`. The native build uses `pkg-config modsecurity`; the Rust run uses the locked workspace dependencies.

```sh
c++ -std=c++17 verification/gaps/RULE-MSG-DIRECT-001/native.cpp \
  -o /tmp/t1445-native $(pkg-config --cflags --libs modsecurity)
/tmp/t1445-native verification/gaps/RULE-MSG-DIRECT-001/fruit.conf
cargo run --locked -p modsec --example t1445_measure -- \
  verification/gaps/RULE-MSG-DIRECT-001/fruit.conf
cargo test --locked -p modsec --test rule_msg
```

The checked-in `prechange-*.raw.txt` are original participant outputs (baseline source revision 91d51f6e); `native.raw.txt` and `rust.raw.txt` are post-change outputs captured by rerunning both public clients on this workspace. The only normalized output difference is native's engine-internal header return representation (`connection=1 uri=1 headers=1` versus Rust's `Ok(Continue)`); message order, identifiers, expanded message/logdata and four GET/POST transaction sequence agree. Native output uses the native logger callbacks and Rust uses `Transaction::messages()`; no inserted instrumentation.

The fixture covers TX-backed own message in both selector and operator operand (144520/144521), a literal own message (144523), TX-backed own logdata control (144522), literal logdata control (144524), an absent-TX macro (GET: `fruit-`) and fresh transactions. `RULE:msg` is resolved from the evaluating rule's declared message template against current TX state; a prior rule's message is not selected as current metadata. The paired pre-change output demonstrates the mismatch (the Rust client omitted 144520/144521 while native matched); post-change outputs match the native result. The broader original participant matrix, including nolog, missing metadata, earlier-rule metadata and ordering, is preserved by source artifact `0c83e0d6-87e2-4b1c-9f8e-fd682bfc2879`; its scoped direct-rule evidence is also represented in this fixture. This PR does not implement or claim `setvar` RHS support for `%{RULE:msg}` / `%{RULE:logdata}`.

The permanent integration test additionally retains absent-message behavior, case-insensitive selector behavior, no prior-rule leakage, and a matching literal control. `RULE:logdata` remains a parity control, not modified here.
