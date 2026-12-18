# T2857-COUNT-MULTIMATCH-ROUNDS-001

- Category: semantic difference; status OPEN.
- Observed main: `76eb179f4bd72b3ab0df65c68835918d9baace9c`.
- Scope: &ARGS_GET:mango, @rx ^([0-9]+)$, capture,multiMatch,t:length.
  Native count=2 emits two callbacks/retained records: 2|2|2 then 1|1|1.
  Rust emits only the final 1|1|1 record. Final snap/downstream TX value agrees.
- Fixture and raw results: verification/request-count-capture/exploratory/multi.*.
  Run its paired clients with /?mango=a and /?mango=a&mango=b, no FORM variable.
- Distinct from alleged ordinary non-multi capture loss, which is not reproduced.
  No round scheduler production change made by T-2857. Root cause/repair and
  permanent passing regression pending; overlapping scheduler author agent-6905
  notified. Not counted among the passing ordinary matrix.

## T-2863 author repair (OPEN; no self-closure)

- Reproduced independently on assigned main `24d73d9730f3d96bb6293a319bbc9e3005220505`.
- Original public fixture/observations preserved verbatim in
  `verification/count-multimatch-rounds/original/`; reduced paired counterexample
  and commands in that parent directory's `inputs/`, `before/`, `after/`.
- Root cause: RequestCount only collected positive string successes; regex and
  numeric rounds fell back to one final context, losing round-time captures,
  actions and records. Negation was applied after aggregation. Earlier string
  deduplication also suppressed a non-adjacent return to an earlier subject.
- Repair reuses the existing standalone successful-round dispatcher, collecting
  owned capture/subject pairs per success and applying negation per operator
  invocation. Byte-preserving case transforms do not add invocations; length always applies,
  including equal input/output bytes.
- Scope: already-admitted standalone ARGS_GET/ARGS_POST count conditions.
  Ordinary TX setvar/log/capture and built-in transforms are tested. No load
  admission change; chains, updated targets (#1381), other count families and
  TX-count admission are excluded. No claim of full shared multiMatch support.
- Related five TX fixtures (#1379) preserved in `related-tx/`: native accepts,
  Rust rejects before runtime. Their immediate root cause is admission, not this
  RequestCount runtime loss; they remain OPEN and separately scoped.
- Permanent regressions grouped under `request_count::standalone_count_rounds`.
  Exact tested revisions, commands and limits are in the paired report/check ledger.
- Independent confirmation, merge and closure remain pending.
