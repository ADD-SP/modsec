# T2843: remaining official REG execution and observation boundaries

- ID: T2843-REG-INVENTORY-OBSERVATION
- Status: open
- Category: verification fault / pending investigation (not a merged engine root)
- Discovered engine: f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284
- Measured adapter: 2f2b743a11d6bf3b0796526d72df09b12a025a67
- Task: T-2843
- Evidence: ../modsecurity-regression/evidence/T2843/REPORT.md and cases.jsonl

776/780 originals now have actual pairs. Four remote-resource originals cannot
execute faithfully under the no-external-traffic constraint. Complete equivalent
native/Rust metadata, collections, server-error and audit semantic observations
remain unfinished. 36 Rust executions terminate through explicit client/API error
paths. Neither these nor debug predicate failures are waived as internal details.

The 780-entry case index links immutable original inputs/expectations and both raw
results in the evidence artifact; it preserves load/status/log counterexamples,
including 193 compared load-acceptance differences and 44 status differences.
These are observations, not one inferred shared engine root cause. Investigate and
split by confirmed root while preserving every association. Historical T2809 and
T2812 gaps on other revisions remain unchanged. No suite-completion/compatibility
or reference-expectation-deviation claim follows from native predicates passing.

Follow-up: equivalent public observation mapping and per-root reproduction; local
resource strategy must not replace original remote inputs or send external traffic.
Only independently reviewed/reexecuted faithful evidence can close these limits.

T2856 adds a bounded follow-up on main `76eb179f4bd72b3ab0df65c68835918d9baace9c`:
see [per-root follow-up](T2856-reg-incomplete-followup.md). All 36 IDs remain
indexed; 16 benign originals have new pairs, 20 are not reexecuted. Missing named
UTC data explained eight old jail errors; eight typed production errors remain.
The historical 36 count is not silently rewritten, and full host fidelity and
four external-resource holds are not closed.
