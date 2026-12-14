# GAP-0001: `log` and `msg` actions reject otherwise supported rule

- **Category:** Functional gap (rule loading and transaction-visible message).
- **Status:** Implementation complete; independent mainline re-verification
  pending. Original error history and load discrepancy evidence are retained.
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
- **Historical Engine result:** At the original fixed SHA, Rust rejected the
  rule at `log` (`unsupported action`). This confirmed load discrepancy and
  error history are retained; the implementation change does not rewrite that
  observation.
- **Second exact case (same underlying gap):** The corrected supplemental
  comparison also used this exact input:

  ```apache
  SecRuleEngine On
  SecRule REQUEST_METHOD "@streq POST" "id:31,phase:1,deny,status:431,log,msg:'paired'"
  ```

  Native v3.0.17 accepted it (`load=1`) and a POST produced intervention with
  status 431. The paired Rust load still rejected `log` as unsupported; since
  that load failed, execution parity is inapplicable. Public evidence: PR #72
  comments 7703036611 and 7703088386; durable corrected probe and environment:
  artifact `0594e7a7-c39f-45ca-910b-75b971bf9894`. This is another reproducer
  of GAP-0001, not a separately established root cause. The superseded
  reversed-argument transaction observations in comment 7702741520 are
  excluded; corrected results do not establish log/message contents or compare
  actual logs.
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
- **Reproducer:** Public evidence artifact above; exact unchanged Rust input is
  permanently tested through `Engine.load` in
  `crates/modsec/tests/rule_messages.rs::gap_0001_exact_fixture_loads_and_records_message_on_matching_transaction`.
  It asserts the matching POST intervention and message association, plus a
  nonmatching GET with no message. Run `cargo test --workspace --locked`.
- **Repair:** Generated rule actions now retain log enablement, `msg`, and
  `logdata` through the normal compile/evaluate path. `nolog` suppresses the
  transaction-visible message. Independent confirmation on a later merged
  mainline revision remains pending; do not close this record before then.
