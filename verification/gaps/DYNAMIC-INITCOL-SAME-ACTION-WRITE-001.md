# DYNAMIC-INITCOL-SAME-ACTION-WRITE-001

- **Category:** Observed collection visibility/lifecycle difference; native comparison pending.
- **Status:** Open, observed in Rust public API during PR #191 work. Do not treat this observation as confirmed native incompatibility.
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
