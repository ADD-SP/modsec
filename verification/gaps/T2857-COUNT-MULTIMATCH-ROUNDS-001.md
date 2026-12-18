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
