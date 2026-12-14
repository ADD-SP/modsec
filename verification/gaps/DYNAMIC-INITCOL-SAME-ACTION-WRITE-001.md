# DYNAMIC-INITCOL-SAME-ACTION-WRITE-001

- **Category:** Observed collection visibility/lifecycle behavior.
- **Status:** The original same-action fixture now has a bounded matching native v3.0.17 observation and Rust regression. This establishes only the observed non-intervention result for this exact input, not immediate collection visibility or general parity. The separate prebound-key ordering case is also compared below.
- **Observed input:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:912050,phase:1,initcol:ip=%{REMOTE_ADDR},setvar:IP.marker=green,pass,nolog"
  SecRule IP:marker "@streq green" "id:912052,phase:1,deny,status:422,nolog"
  ```

- **Distinguishing transaction:** `POST`, remote address `192.0.2.81`.
- **Observed Rust trace:** `process_request_headers()` returned `Continue`; `ip_collection_key()` was `Some("192.0.2.81")`. The following IP reader did not deny. This distinguishes a value visible through the dynamic IP key from no value visible there; the behavior of the empty-key namespace was not used to infer native behavior.
- **Native v3.0.17 observation:** Reviewer agent-763 reproduced this exact two-rule input and POST `/probe` from `192.0.2.81` against the unmodified local 3.0.17 public API. The RulesSet loaded 2 rules; connection, URI and request-header calls returned success; final intervention was 0 (status 0, non-disruptive). Source artifact `d0fe6cf9-c743-4ebd-a0c2-f02c1a70f4ca` (SHA-256 `93aa3a023abc75caf3d88836a9e9e7020894c06b5c6418e6481f7d958f5ef385`); raw output/environment artifact `b0d4b0c1-4186-4685-9edb-bbfeea882213` (SHA-256 `26510f4320c8794bd7e90d26781214285b99bad4c1b2c5f8bfe0c72934520895`). Native command: `g++ -std=c++17 -O0 -g /tmp/original-same-action.cpp -o /tmp/original-same-action $(pkg-config --cflags --libs modsecurity) && /tmp/original-same-action`; `pkg-config --modversion modsecurity` returned `3.0.17`.
- **Matched Rust regression:** `crates/modsec/tests/dynamic_initcol.rs::original_same_action_write_matches_native_non_intervention` loads the same rule text and submits POST `/probe` at `192.0.2.81`. Rust returns `Outcome::Continue` and exposes key `192.0.2.81`, matching the native non-intervention result. The native API observation does not provide an equivalent Rust-style key inspection; this is not evidence about native key contents or internal binding lifecycle.
- **Interpretation / boundary:** The prior Rust trace also observed no denial from the following IP reader. Both engines therefore exhibit no intervention for this exact same-action fixture. This does not demonstrate that the newly selected collection received the setvar, explain visibility timing, establish that the later read found no value rather than another lifecycle effect, or imply broad initializer compatibility. Preserve existing lifecycle assertions and keep other pending scopes open; do not alter binding semantics based on this one observation.

## Prebound key-change ordering case (separate input)

The exact public-API C++ source used against unmodified ModSecurity v3.0.17 is preserved as artifact `71b00b26-84bf-4a94-9425-1febc1b23b24` (SHA-256 `dac3196facc708b578e64f2e35125dcccd417cc451b555d1929d42ed58528b9f`); raw output is artifact `1fb2c0a3-c649-443d-86e5-ff11bb2c1bb0`. Native `RulesSet::load` accepted 8 rules. In order, GET bound `.41`, wrote `IP.fruit=apple`, bound `.42`, then the immediate reader did not deny (`hit=0`); POST subsequently bound `.41` and denied with status 441; PUT bound `.42` and did not deny. These are the observed outputs, not a generalized semantic claim.

Permanent Rust public API regression: `crates/modsec/tests/dynamic_initcol.rs::prebound_key_change_preserves_write_in_old_key_and_reader_order` uses the identical rules, order, methods and addresses. It loads successfully; GET returns `Continue` (no intervention), POST returns `Deny { status: 441, rule_id: 920006 }`, PUT returns `Continue` (no intervention). The targeted regression was run at this revision and passed (1 passed, 0 failed). These outputs agree with the native observations for this exact case. Reproduce with `cargo test -p modsec --test dynamic_initcol --locked prebound_key_change_preserves_write_in_old_key_and_reader_order -- --nocapture`.

This does not resolve the original same-action fixture, nor provide general initcol parity.

### Narrow load/error comparisons requested by review

Unmodified native v3.0.17 public API (`RulesSet::load`, then a synthetic transaction when loading succeeded) was tested with these exact cases. Command: `g++ -std=c++17 /tmp/loadprobe.cpp -o /tmp/loadprobe $(pkg-config --cflags --libs modsecurity) && /tmp/loadprobe`; no CRS rules/transactions or external traffic.

| Rule action | Native observation | Rust public API observation | Limit |
|---|---|---|---|
| `initcol:ip=%{REMOTE_ADDR}` with no request remote address | Load `1`; connection, URI and request-header calls each returned `1`; no intervention, status `0`, non-disruptive | `Engine::load` succeeds; request-header phase returns `Continue`; `ip_collection_key()` is `None`. | Both continue without an intervention/bound key at the exposed Rust API; native has no equivalent key-inspection assertion. |
| noncanonical dotted text `initcol:ip=192.0.2.256` | Load `1`; connection, URI and request-header calls each returned `1`; no intervention, status `0`, non-disruptive | `Engine::load` succeeds; request-header phase returns `Continue`; `ip_collection_key()` is `Some("192.0.2.256")`. | Both accept this initializer and complete without intervention. Rust exposes the key; native API observation here does not inspect collection key contents. |
| malformed action syntax `initcol:ip` (missing `=`) | Load `-1`, parser reports “Expecting an action” at line 2, column 52 | `Engine::load` rejects the same rule in `repeated_dynamic_initcol_uses_ordered_last_binding_and_malformed_nonempty_rejects`. | Agreement on rejection only; diagnostics need not match. |

Native output, in table order:

```text
missing load=1 error=
conn=1 uri=1 headers=1 intervention=0 status=0 disruptive=0
malformed load=1 error=
conn=1 uri=1 headers=1 intervention=0 status=0 disruptive=0
bad syntax load=-1 error=Rules error. File: <<reference missing or not informed>>. Line: 2. Column: 52. Expecting an action, got:  initcol:ip,pass,nolog"
```

The equivalent Rust public-API assertions are in `crates/modsec/tests/dynamic_initcol.rs::dynamic_initcol_missing_input_does_not_bind_and_malformed_keys_reject` and `::malformed_ipv4_text_is_accepted_as_a_nonempty_collection_key`. They establish a bounded matched result for `Continue`/no binding on absent source, acceptance and exposed key for the noncanonical dotted text, and load rejection for missing `=`. They do not establish byte-for-byte log equivalence or native collection-key introspection. Native harness source/command and full output are retained in `verification/gaps/evidence/dynamic-initcol-load-cases.md`. No CRS rules/transactions or external traffic were used.
