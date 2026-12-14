# DYNAMIC-INITCOL-SAME-ACTION-WRITE-001

- **Category:** Observed collection visibility/lifecycle behavior.
- **Status:** The newly recorded prebound-key ordering case is compared against native v3.0.17; the original same-action case below remains a distinct, unresolved case.
- **Observed input:**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:912050,phase:1,initcol:ip=%{REMOTE_ADDR},setvar:IP.marker=green,pass,nolog"
  SecRule IP:marker "@streq green" "id:912052,phase:1,deny,status:422,nolog"
  ```

- **Distinguishing transaction:** `POST`, remote address `192.0.2.81`.
- **Observed Rust trace:** `process_request_headers()` returned `Continue`; `ip_collection_key()` was `Some("192.0.2.81")`. The following IP reader did not deny. This distinguishes a value visible through the dynamic IP key from no value visible there; the behavior of the empty-key namespace was not used to infer native behavior.
- **Investigation:** `initcol` binding is deferred to the end of the matched rule's action list. Existing lifecycle regression `same_rule_initcol_is_not_visible_to_setvar_until_the_next_rule` explicitly asserts same-action setvar is not written into the newly selected key. The feature regression therefore tests the supported ordered case (conditional initcol, then setvar in a later rule), and verifies readback/isolation across distinct addresses.
- **Resolution boundary:** No v3.0.17 oracle result is recorded here. Preserve this exact trace and input for the independent native comparison; resolve only after that comparison. Do not change the existing deferred-binding lifecycle based solely on this observation.

## Prebound key-change ordering case (separate input)

The exact public-API C++ source used against unmodified ModSecurity v3.0.17 is preserved as artifact `71b00b26-84bf-4a94-9425-1febc1b23b24` (SHA-256 `dac3196facc708b578e64f2e35125dcccd417cc451b555d1929d42ed58528b9f`); raw output is artifact `1fb2c0a3-c649-443d-86e5-ff11bb2c1bb0`. Native `RulesSet::load` accepted 8 rules. In order, GET bound `.41`, wrote `IP.fruit=apple`, bound `.42`, then the immediate reader did not deny (`hit=0`); POST subsequently bound `.41` and denied with status 441; PUT bound `.42` and did not deny. These are the observed outputs, not a generalized semantic claim.

Permanent Rust public API regression: `crates/modsec/tests/dynamic_initcol.rs::prebound_key_change_preserves_write_in_old_key_and_reader_order` uses the identical rules, order, methods and addresses. It loads successfully; GET returns `Continue`, POST returns `Deny { status: 441, rule_id: 920006 }`, PUT returns `Continue`. Thus the recorded observations agree for this exact case. Reproduce with `cargo test -p modsec --test dynamic_initcol prebound_key_change_preserves_write_in_old_key_and_reader_order --locked`.

This does not resolve the original same-action fixture, nor provide general initcol parity.

### Narrow load/error comparisons requested by review

Unmodified native v3.0.17 public API (`RulesSet::load`, then a synthetic transaction when loading succeeded) was tested with these exact cases. Command: `g++ -std=c++17 /tmp/loadprobe.cpp -o /tmp/loadprobe $(pkg-config --cflags --libs modsecurity) && /tmp/loadprobe`; no CRS rules/transactions or external traffic.

| Rule action | Native observation | Rust public API observation | Limit |
|---|---|---|---|
| `initcol:ip=%{REMOTE_ADDR}` with no request remote address | Load `1`; connection, URI and request-header calls each returned `1` | Initially the public Rust regression observed an error. The implementation now treats only a missing expansion variable as no binding; the permanent regression asserts `Continue` and no bound key. | The observed discrepancy has a targeted fix and regression; native call return values are not treated as full intervention/log parity. |
| malformed action `initcol:ip` (missing assignment) | Load `-1`, parser reports “Expecting an action” at line 2, column 52 | Existing `repeated_dynamic_initcol_uses_ordered_last_binding_and_malformed_nonempty_rejects` asserts load error | Agreement on rejection only; diagnostics need not match. |
| `initcol:ip=192.0.2.256` | Load `1`; synthetic transaction phase methods each returned `1` | No paired Rust assertion for this exact nonempty address is claimed here | Native only; malformed address acceptance/runtime semantics remain unpaired and open. |

Native output, in table order: `load=1 error=` / `run=1,1,1`; `load=-1 error=Rules error...Expecting an action...`; `load=1 error=` / `run=1,1,1`. The missing-source result is an observed divergence, not parity evidence. The comparison is strictly these three rule texts and one transaction each.
