# T2838-COUNT-TARGET-UPDATE-001

- Category: missing functionality; status OPEN.
- Observed repair checkpoint: `67448a131d21fb960dfb8f6996001227701e7f84`.
- Scope: original T-2794 ARGS/ARGS_GET/ARGS_POST count fixtures with a ByMsg
  appended target. Once the earlier @rx count-admission error is removed,
  compilation still rejects the count target update: `message target update
  matched a rule with unsupported target form`. Pristine v3.0.17 accepts.
- Not a regression of an accepted rule: baseline rejected earlier at operator
  admission. Root cause is separate target-update lowering, not @rx admission.
  No target-update arm is changed by T-2838; standalone original count admission
  is repaired. Related T-2816 target-update work may need coordination.
- Exact unmodified original example copied to
  `verification/regex-count-admission/exploratory/updated-count.conf` with both
  raw observations. Run the ordinary clients with URI `/?fruit=one`.
- Full replay job `job-0000000000004932`: 48 prior pairs / 12 differences,
  all count-update cases; artifact `77297205-4f53-404a-bcf2-7162868639ad`.
  Other 36 prior fixture pairs show zero differences. Original fixtures are not
  edited or removed; the failure is retained, not declared passing.
- Fix, permanent passing regression and independent verification: HELD.
