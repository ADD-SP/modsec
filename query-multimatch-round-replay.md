# Ordinary query multiMatch success-round replay

For non-chain rules selecting ordinary `ARGS_GET` candidates, `multiMatch` now records a successful condition evaluation for every transformation round that matches. Each successful round gets its own ordered TX assignment pass and retained rule-message occurrence. Capture metadata follows the latest successful regex round, so capture macros during the round's actions refer to that round's transformed subject. Repeated equal transformed values remain separate successes; misses do not create rounds. Without `multiMatch`, ordinary query behavior is unchanged. Chained rules and `ARGS_GET` count-family behavior retain their separate existing dispatch.

The permanent `multi_match` integration target covers multiple and repeated successes, a single success, an unchanged round, complete miss, immediate TX effects and capture/logdata observations, later-rule witnesses, non-`multiMatch` control, and existing standalone/chain behavior. The synthetic fixture is local and benign.

## Measured compatibility scope

The paired BEFORE fixture measured 7 physical rule files against the same ordered 7 synthetic inputs (49 transactions) on the task base revision and unmodified v3.0.17. In the primary `fruit=Pear`, `@rx ^(Pear|pear)$`, `t:none,t:lowercase,multiMatch,capture` case, the reference retained two successes, `Pear` then `pear`; Rust previously retained one. The reference's per-success TX counter/logdata and capture projections motivated replay at each success point. The comparison also covered repeated values, no-match and non-multiMatch controls. This is a scoped result, not a claim of overall engine compatibility.
