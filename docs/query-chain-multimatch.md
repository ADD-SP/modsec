# Query-chain multiMatch behavior (English)

For the ordinary positive named-query chain starter case covered by the current implementation, successful `multiMatch` candidates produce their parent-side observable effects before a later chain gate is evaluated. With the measured `t:none,t:lowercase` example, each candidate updates the parent log/TX state in order; the later child may still fail. The verified scope is limited to the finite synthetic cases and evidence described in [CHAIN-QUERY-MULTIMATCH-001](../verification/gaps/CHAIN-QUERY-MULTIMATCH-001.md).

This is not a claim that interior query members are compatible: their propagation remains an open compatibility issue. See the issue record for paired observations, raw outputs and reproduction limitations.

The exact production endpoint for the latest paired AFTER record is `1f06db46a9cc2e5a52d7368fd00d400a6e910c2d`; the later evidence-only commit does not alter production files. The archived native raw observations were reused byte-identically rather than rerun. This finite synthetic result is not a claim for query-chain interior members, which remain open.

## Later scoped evidence (2026-12-17)

The pending/excluded statements above describe this increment's historical evidence,
not the latest disposition of every related scope. See the [layered compatibility
note](ordinary-delivery-compatibility.md) for later fixed-main independent receipts,
permanent-regression links, narrowly closed records and still-open limits.
This does not expand the original measurement or claim general compatibility.
