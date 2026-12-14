# REQUEST_METHOD macro context in rule expressions

- Category: semantic difference; **open**.
- Scope: generic `%{REQUEST_METHOD}` expansion in supported `setvar` values and dynamic operator RHS during request-header evaluation. This record covers two paired probes and does not infer unrelated macro support.
- Discovered against Engine SHA `3a51e5270c5f53eef86824d360106f9a13197e77` (reported as merged PR #79 main revision; corrected comparison baseline/base is `235711c8400178df841519ff84a57de566c1f511`).
- Paired public reports: PR #79 comments 7704971205 and correction 7705060055. The correction is authoritative for the comparison SHA and reproducer below. The earlier report records the initial paired synthetic PUT/GET probe and evidence artifacts.

## Exact original input

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq PUT" "id:56001,phase:1,pass,setvar:tx.probe=%{REQUEST_METHOD}"
SecRule TX:probe "@streq %{REQUEST_METHOD}" "id:56002,phase:1,deny,status:418,msg:'dynamic RHS matched'"
```

Requests, in order, are synthetic `PUT` then `GET`. The first rule assigns `PUT` only in the PUT transaction. The second compares the TX value to a dynamic method RHS.

## Minimized permanent public regression

`crates/modsec/tests/phase1.rs::request_method_macro_expands_in_setvar_and_dynamic_rhs_for_both_transactions` retains both requests and checks the intermediate TX value and observable outcome. It uses the exact original rules. This is minimal for covering both macro sites plus the nonmatching transaction control: one rule writes the method into TX and another consumes it in a dynamic RHS.

## Paired observations

- Rust public Engine (reported command: `cargo run --locked -p modsec --example tx_compare_probe`): load succeeded. PUT and GET each failed header evaluation with `invalid macro REQUEST_METHOD`; no messages, and `tx.probe` was absent. The public report's earlier phrasing described no execution; this correction states the exact error and outcomes.
- Unmodified native v3.0.17 (reported command: `g++ -std=c++17 /tmp/native_probe.cc -o /tmp/native_probe $(pkg-config --cflags --libs modsecurity) && /tmp/native_probe`): PUT executed both rules and intervened with 418; GET had no intervention. Native reported `load_errors=2`; treat the paired observation as execution evidence only, not a clean load-success claim.
- Evidence provenance / limits: comments 7704971205 and 7705060055 cite paired source, exact rules, commands and raw outputs in artifacts `b1242adf-11ad-480e-8433-7db2f8f1f4c2`, `c44fe81b-e2a6-4fd6-9bf0-6b995e65c62d`, `ff7392a2-48f3-4213-a642-955b9d44eb5c`, `7f4b42f8-dc9f-4e03-9267-f458402367a6`, and `6780f4fa-d72c-41d7-8180-1c2ca30fa4ff`. Earlier paired report noted a server-log-callback warning. These are benign local synthetic inputs; no external target.

## Resolution tracking

- Implementation: generic request-method macro context is supplied by existing transaction request state for both setvar expansion and dynamic RHS expansion; no rule ID or fixture detection.
- Permanent regression: the public Engine test above.
- Independent post-merge confirmation: **pending** under §5.1. Keep this gap open until an independent fixed-main paired confirmation records its SHA, commands, and both outcomes. Do not treat implementation self-tests as independent confirmation.
