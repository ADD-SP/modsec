# Query-chain multiMatch behavior (English)

For the ordinary positive named-query chain starter case covered by the current implementation, successful `multiMatch` candidates produce their parent-side observable effects before a later chain gate is evaluated. With the measured `t:none,t:lowercase` example, each candidate updates the parent log/TX state in order; the later child may still fail. The verified scope is limited to the finite synthetic cases and evidence described in [CHAIN-QUERY-MULTIMATCH-001](../verification/gaps/CHAIN-QUERY-MULTIMATCH-001.md).

This is not a claim that interior query members are compatible: their propagation remains an open compatibility issue. See the issue record for paired observations, raw outputs and reproduction limitations.
