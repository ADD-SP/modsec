# GAP-0001: `log` and `msg` actions reject otherwise supported rule

- **Category:** Functional gap (rule loading); execution/logging not yet assessed.
- **Status:** Confirmed load discrepancy; implementation and independent
  re-verification pending.
- **Found at:** `68be1725a0c820a6167d5030b95e68c39619d15d`.
- **Scope:** A `SecRule` with phase 1 `deny`, explicit status, and `log,msg`.
- **Rule input (exact):**

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:11,phase:1,deny,status:402,log,msg:'paired diagnostic'"
  ```

- **Reference result:** Unmodified ModSecurity v3.0.17 accepted the rule
  (`load=1`) in the corrected paired probe; a POST produced intervention with
  status 402. Public evidence: PR #72 comment 7702741520 and its corrective
  supplemental comment. Durable raw probe and environment: artifact
  `d23c0323-ff45-4fd8-8d0b-e435b2a9a6e6` (SHA-256
  `4b11e55320ae3d979206325345ad3aff7c108102cd0951d5d77a0859bf8b24b3`).
- **Engine result:** At the same fixed SHA, Rust rejects the rule at `log`
  (`unsupported action`). Independently reproduced by running the locked
  workspace regression suite on this checkout; the compiler action loop only
  accepts `id`, `phase`, `deny`, and `status`.
- **Correction / adapter separation:** The original native transaction result
  in comment 7702741520 is withdrawn: its `processURI` arguments were reversed.
  Corrected native known-answer and paired runs use
  `processURI(uri, method, "HTTP/1.1")`; their transaction outcomes are not
  evidence for the disputed discrepancy. The load acceptance/rejection above
  remains the confirmed discrepancy. Earlier mismatched-rule evidence
  artifacts `504928c2` / `dd3673fd` are superseded and excluded. No log contents
  were captured in the public probe, so this record makes no claim of log
  parity. Audit records and native rule-message callbacks must be compared
  separately in follow-up verification.
- **Expected behavior:** Rule loads and preserves the ordered native rule
  message/log semantics; matching and nonmatching transaction effects remain
  isolated and correctly associated with source rule and transaction.
- **Reproducer:** Public evidence artifact above; local Rust reproduction:
  `cargo test --workspace --locked`, which exercises the compiler against this
  ruleset only after adding a dedicated regression (pending).
- **Repair / independent verification:** Pending.
