# T-2317 severity evidence

- `before/` retains the Designer's BEFORE source, shared input hashes, raw ordered observations, clients, commands, versions, public-comment extraction, assertions, and limitations.
- `raw/final/` retains the Designer's final-checkpoint AFTER observations and physical-input manifest. `REPORT.md` records endpoint provenance, commands, versions, results, and limitations. `AFTER.md` summarizes this material.
- `REPRODUCE.sh` and the checked-in clients, comparator, and fixtures provide the replay path; see `REPORT.md` for exact endpoint and native-reference qualifications.

These are participating-author/Designer observations, not independent verification. All examples are finite, benign synthetic fruit-label pass/log cases using public APIs. No host-log or audit output compatibility is claimed.
