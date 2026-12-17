# T-2128 mixed query/method multiMatch evidence

These source-only archives retain the reproducible §5.5 evidence, not merely artifact-service IDs. Both include raw ordered Rust/native observations, normalized comparisons, physical synthetic rules and inputs, probe/comparator sources, versions, build/run commands and reports. The later archive contains the paired BEFORE/AFTER run for the exact repair head; the initial archive retains the earlier baseline bundle.

## Provenance and endpoints

- Paired archive: `paired-after.tar.gz`, SHA-256 `452c30ac877e8d345936a1069c2aa98deaaf097e25d706ef582341f2e898334b`, originally artifact `50ec7ee6-7c69-457e-8332-e31a1953c98f`.
- Initial archive: `paired-initial.tar.gz`, SHA-256 `35044031f03df7535d739c99ea2c78e5a6ea101236d3a81ebd9fb67677f0a6c7`, originally artifact `f7e80a06-5a7e-4b86-ac63-216b30db4a1e`.
- Exact AFTER Rust source endpoint: `26ca84fe5a56c293089bb31e2ff9f9c5e5411845`.
- BEFORE endpoint: task fork `742a5d8ac11230b035b4814e9613b3b0b97b757d` (the earlier archive also includes the first pre-fix comparison).
- Reference: installed, unmodified public ModSecurity v3.0.17. The bundles record reported versions and commands; see their `evidence/REPORT.md`, `evidence/AFTER.md`, and `evidence/reproduce.sh`.

The paired report describes identical physical rule/input bytes, ordered observations, versions, command invocation, two-round mixed query capture/message result, scalar-method controls, and residual differences. It reports message agreement rising 95/144 to 127/144 and explicitly leaves 17 preexisting ordering/final-only residuals out of scope. This is participating-author/Designer evidence, not independent reproduction. The independent reviewer could not access the artifact service at review time; checked-in archives now make the underlying materials inspectable. No claim of general compatibility is made.

To inspect: `tar -tzf paired-after.tar.gz`; unpack into a temporary directory and follow its `evidence/reproduce.sh` and report. Reproduction requires the recorded public v3.0.17 environment and clean source checkout at the exact endpoint; do not execute anything beyond these benign finite synthetic fixtures.
