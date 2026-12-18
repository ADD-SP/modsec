# REQUEST-BODY-REJECT-PHASE-001

- Category/status: semantic difference; open, producer scope held outside T-2772.
- Found on: `379b3ee767946ed2289452350cab37f154405961`; retained on `e56e5d7eefebe74884a8fb70e0e43fbd7370b61e`.
- Input: body `apple`, request-body limit 3, Reject, engine On, access On. `verification/body-projection/reject.conf` and `reject-enabled.conf` include P2 empty-scalar predicates, standalone and grouped.
- Native v3.0.17: append reports 403 intervention; explicit subsequent `processRequestBody()` returns 1 and executes empty-body predicates.
- Rust: `process_request_body()` returns `RequestBodyRejected { status: 403 }`, omitting P2 evaluation; cumulative later message lists consequently differ. Request-body scalar readback remains empty; original host bytes remain attached.
- Reproduction/raw evidence: body projection README and artifact `6b76d6a0-597d-4d80-83a1-304ca7dc7adc`; baseline raw transcripts checked in.
- Relationship: not the same root cause as `REQUEST-BODY-ACCESS-LIMIT-001` (which protects rejection even with Access Off). Do not close either based on scalar-only tests. T2766 producer behavior is explicitly not modified by T2772.
- Regression retention: synthetic config and baseline transcripts are permanent; the existing Rust Reject regression continues to assert 403. No passing compatibility assertion is claimed for native's post-Reject P2 evaluation.
