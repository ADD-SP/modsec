# GAP-0002: SecRule literal `initcol:ip` action-list loading

- **Category:** Functional gap (rule loading; SecRule action compilation).
- **Status:** Fixed and directly exercised on PR #111 head `28ef7177d714ff3a27215231e4061df347fa22bf`; `Engine.load` accepts the exact rule and public transactions produce the native v3.0.17 outcomes. Independent post-merge mainline confirmation remains pending.
- **Found at:** `69ddb1866abe2f23a6e541ee49e172efa246d58e`.
- **Exact reproducer:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:73301,phase:1,initcol:ip=198.51.100.81,setvar:IP.marker=green,pass,nolog"
  SecRule IP:marker "@streq green" "id:73302,phase:1,initcol:ip=198.51.100.81,deny,status:420"
  ```

- **Historical Rust result:** `Engine.load` rejected line 2 as unsupported `initcol`.
- **Native v3.0.17 result:** `RulesSet::load` accepted the exact rules (`return 2`); no transaction outcome was claimed because Rust loading failed. Evidence: PR #111 comment 7707556537; full artifact `1daca119-51a1-4527-a5db-5c2402439048`.
- **Fix under review:** PR #111 at `d0047e2c916c2f35e75207bc1899a8d8b327eec8` compiles this action for conditional SecRule as ordered `RuleAction::InitIp`.
- **Permanent regression:** exact rule retained in `crates/modsec/src/lib.rs::gap_0002_sec_rule_literal_initcol_historical_fixture_loads_and_runs`; run `cargo test --workspace --locked`.
- **Boundaries:** historical evidence establishes load acceptance only. It says nothing about lifetime, expiry, GLOBAL, or dynamic keys. Native-only transaction evidence appears in PR comment 7707610881; paired comparison and post-merge mainline confirmation remain outstanding.
