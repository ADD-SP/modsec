# MM-ARGS-DYNAMIC-TX-001: dynamic TX numeric operand with ARGS cardinality

- Status: open; retain pending independent mainline retest. Scope is the paired `&ARGS` cardinality probe below, not general dynamic numeric operands.
- Prior observed implementation SHA: `084c5a02f117fc9b96bf50a7f1c84d82dddcfebe` (report artifact `6b15c936-3674-41c1-8d95-a4751977d99f`). The artifact attributes observations to an earlier author, but does not establish independent authorship/verification or root cause.
- Attribution limit: Rust supplied `Argument` values explicitly; native received URI and host headers and parsed request arguments itself. These are not fully equivalent host inputs. The URI-only Rust control proves query text alone did not populate explicit Rust ARGS in that probe. Do not propagate the native URI's `a=1&b=2&c=3` as the Rust values; its Rust values were `a=1,b=1,c=1`.
- Common URI: `/p?a=1&b=2&c=3`; Rust supplied respectively `[a=1]`, `[a=1,b=1]`, `[a=1,b=1,c=1]`. Native had URI query cardinality 1/2/3. Rules:

```apache
SecRuleEngine On
SecAction "id:910001,phase:1,pass,nolog,setvar:tx.limit=2"
SecRule &ARGS "@gt %{tx.limit}" "id:910002,phase:1,deny,status:403,log"
```

  `@eq %{tx.limit}` substituted for the operator in equality cases; literal controls used `@gt 2` without the SecAction. Reported outcomes: native dynamic GT cardinalities 1/2/3 = Continue/Continue/Deny; EQ 2/3 = Deny/Continue; literal GT 2/3 = Continue/Deny. Rust with explicit arguments: dynamic GT 1/2/3 = Deny/Deny/Deny; EQ 2/3 = Continue/Continue; literal GT 2/3 = Continue/Deny. Thus literal controls agreed; dynamic TX mismatch persisted. This evidence does not establish cause.
- Reproduction recorded by artifact: scratch Rust project depending on `modsec={path="/workspace/crates/modsec"}`; `cargo run --manifest-path /tmp/paired/Cargo.toml`. Native evidence is artifact `b99004e8-ab01-4f13-8f20-25f33afa87dc`; native exact compile invocation is not in the report. No independent rerun claimed here.
- This numeric expansion does not by itself resolve the distinct dynamic-TX cardinality discrepancy. Scope remains open until independent comparison on mainline.

## Independent controlled observation (#179)

- Independent report: PR #179 comment `7713450914`, tested revision `ed857a7d6f53fbaff90db2c3c9cb6898baf4ad3a`; source evidence artifact `fb2056f8-a8b7-4eaa-94c5-ee50f6fde728`.
- Exact shared public inputs were query-only URIs (no host arguments supplied): positive `/x?fruit=pear&color=blue` and negative `/x?fruit=pear`. The same rules in both APIs initialize `TX:limit=2` with `SecAction "id:1,phase:1,pass,nolog,setvar:tx.limit=2"`, then test `&ARGS "@eq %{tx.limit}"` with rule id 2/status 451. Native load returned 2 with an empty parser error; its positive input intervened with 451 and negative did not. Rust's public API test returned `Continue` for both. The native command was `g++ -std=c++17 /tmp/tx.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/tx && /tmp/tx`; Rust command was `cargo test -p modsec --test tmp_dynamic -- --nocapture` (temporary test removed after run). Artifact contains source and raw observations.
- A separate control replaced the dynamic-count rule with `SecRule TX:limit "@streq 2" "id:2,phase:1,deny,status:451"`, retaining the SecAction. Both APIs intervened for both inputs (native status 451; Rust `Deny { status: 451, rule_id: 2 }`), confirming TX initialization/readability and isolating the observed discrepancy to dynamic operand evaluation in this probe. This is query-parsed input with no explicit host arguments; it is distinct from the earlier `/p?a=1&b=2&c=3` report, where Rust supplied `Argument` values explicitly and native parsed URI arguments. Do not conflate their inputs or attribute the earlier report's explicit-args behavior to #179.
- Keep the discrepancy open: the controlled report still found native positive/Rust negative both `Continue` for the dynamic rule. This single observation does not establish a complete root cause or general behavior, nor does it resolve uncertainty in the earlier explicit-argument probe. Preserve both records and their separate limitations.
