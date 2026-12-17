# Native audit B/F repeated-header ordering study

## Scope and result

This is a bounded Phase 1 comparison of ordinary synthetic fruit-label request/response headers against installed, unmodified ModSecurity v3.0.17 on the recorded Linux/GCC 14/libstdc++ setup. It does not claim portable `unordered_multimap` order or compatibility for arbitrary header names, sizes, environments, audit parts, or formats. No real policies, sensitive values, traffic, interventions, or security tests were used. The only native output sink was the controlled temporary local Serial file.

The public counterexample from ModSecurity PR #1054 comment 7797773785, refined by comment 7797961356, is retained in the `public_minimal` fixtures. B input is `X-Quince: golden`, `X-Lime: green`, `X-Quince: ripe`; F similarly interleaves Plum and Fig repeats with Date. On the measured Native setup repeats are grouped while original value association and spelling remain intact. The result also depends on distinct-key collisions and rehash; it is not a general first-seen-name sort. The corresponding source explanation and controls are in `BEFORE.md`; all raw ordered observations, exact shared physical `.conf`/`.tsv` fixtures, source clients, selected environment/version details and reproduction recipe are in `paired-before-source-raw.tgz`.

The Rust change applies the measured ASCII lowercase-sum hash, case-insensitive key equivalence, GCC 14/libstdc++ bucket insertion/rehash sequence and reverse-resolution behavior at the bounded initial-reserve and one-rehash sizes measured here. Request and response sections use this same order helper, with serializer framing, section order, absent-fact typed errors and borrowed header lifetimes unchanged. This is an environment-specific model, not a promise that other standard libraries use the same order.

## Provenance and verification boundary

Participating Designer BEFORE: source artifact `8f3bff70-645d-4943-bb07-7eaf28955630`, SHA-256 `5e74f4aba6603c871d00a6b160e5a8109c909c20425d14977b2ab232db470162`, source endpoint `a683a0b49b3d601966665d8231bdf4dd13059903`. It contains 48 fixed pairs (12 inputs × ABZ/AFZ/ABFZ/AZ): 23 whole Serial byte matches, 23 order differences, and 2 typed missing-F restrictions (not matches). Native in-memory output and local physical Serial output agreed in these 48 cases. See the source report for the exact case matrix and normalization limits. The BEFORE is author-side evidence, not an independent review.

After-evidence is requested from the paired Designer for the exact implementation checkpoint. Until that is retained, this report does not claim paired AFTER confirmation. Permanent tests in `crates/modsec/src/lib.rs` exercise the observed repeated, case-changed, no-repeat collision, and twelve-name rehash orders. Existing `audit_text` tests continue to cover both B/F serializers and typed missing facts.

No unsafe or FFI code was added or modified; no §6.4 objects are affected. No query/evaluator/readback, audit channel, rule behavior, or external sink changed.

## Paired AFTER at the exact checkpoint

Participating Designer measured `9106747003a9bbd928d825d3a48e2490a566612d` using the existing restored, byte-verified fixed fixtures: 46 whole Serial records equal, 0 different, and 2 unchanged typed missing-F restrictions. Ordered B/F text payload counts agree (not whole-text framing parity). All public rule-message lists and prelogging counts matched. The three twelve-distinct differences in intermediate checkpoint b313 are resolved. Native original measurements were not rerun for packaging; `/tmp` loss and SHA-verified input restoration mean uninterrupted inode continuity is not claimed. The participating report and full source/raw evidence are retained in `AFTER910.md` and `paired-evidence-after910-source-raw.tgz` (SHA-256 `eb6c18957f6e29988578010d72ee35948f4fa1b5b6a9148524ce6437a4a8987d`). These are participating author-side measurements, not independent verification or a broad compatibility claim.
