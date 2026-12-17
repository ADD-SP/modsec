# T-2317 severity evidence

- `before/` retains the Designer's BEFORE source, shared input hashes, raw ordered observations, clients, commands, versions, public-comment extraction, assertions, and limitations.
- `raw/final/` retains the Designer's final-checkpoint AFTER observations and physical-input manifest. `REPORT.md` records endpoint provenance, commands, versions, results, and limitations. `AFTER.md` summarizes this material.
- `REPRODUCE.sh` and the checked-in clients, comparator, and fixtures provide the replay path; see `REPORT.md` for exact endpoint and native-reference qualifications.

These are participating-author/Designer observations, not independent verification. All examples are finite, benign synthetic fruit-label pass/log cases using public APIs. No host-log or audit output compatibility is claimed.

## Versioned PR scope (PR #1113, head 90dfc4f3da99b960989deb902adf5f511b08d3bf)

Additive public `RuleMessage::message_severity()` projection: omitted message severity reads as native-compatible numeric zero, while `RuleMessage::severity` remains optional action metadata. Includes the published PATCH counterexample and finite synthetic fruit-label regressions/evidence. No changes to execution, highest/rule macros, loading, logging sinks, audit behavior, FFI, or unsafe code. Evidence is author/participating-Designer only, not independent verification or a broad compatibility claim.
