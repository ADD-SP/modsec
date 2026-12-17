# T-2406 participating-author A/Z checkpoint measurement

Author-team measurement/design only, not independent verification or approval.

Exact source verified before build and after execution: `10dce0ad7455d13a64d7257d7d9e52291377a302`.
Concrete author request limits this AFTER to original A/Z apple and mango. Native/BEFORE were NOT rerun. Original native v3.0.17 raw/normalized records, source, exact fixtures and provenance remain retained. BEFORE Rust source was `499c38247b7d8630c73548439b1f9694ecc49d76`; earlier AFTER report is preserved separately as historical, not a description of this checkpoint.

## Actual result

Both A/Z observations match retained native parsed structure, exact scalar types and deterministic values after documented nondeterminism normalization. No observed remaining A/Z difference in these two cases. transaction envelope, mandatory request/response fields, numeric ports/status, boolean is_interrupted and original unique_id/URI association match. Each transaction emitted one record after logging, and serialization before request headers returned Ok(None). No selected body fields were emitted despite nonempty body attachments. Both transactions returned Continue in each of five phases, no messages/rules. Shared immutable ruleset, independent fresh transactions, original ordering retained.

Only time_stamp/server_id are mapped to equality-preserving first-occurrence tokens on each side. Native raw values remain available; native two selected records share both values in this retained run. Rust receives explicit stable synthetic timestamp and server ID through AuditTextContext, not generated native-like values. Equalities across the observed records match; native wall-clock/random spellings and their general stability are not claimed. No transaction IDs, field names, types, key sets or other values are altered. Comparator rejects duplicate JSON keys and recursively compares exact JSON scalar/container types (including bool vs number), not spelling. Differences list is empty for this bounded pair.

## Reproduction

Copy this source-only directory to private disposable scratch. At the exact source checkout above run `bash reproduce-after.sh /path/to/checkout`. It asserts HEAD, verifies all 13 unchanged physical fixture files, builds only the public Rust client offline/locked, runs only the two original A/Z rows, and compares to retained native records by observed unique_id. It does NOT execute native/BEFORE. `fixtures/cases.tsv` and original AZ.conf are read directly; no independently generated substitute fixture. The existing native destination configuration is inert metadata for Rust; no file writer is used. All five phase calls and body attachment timing match the original native schedule; native explicit hostname equals the Rust Host header.

Commands/checks, separately tracked:
* Build: `cargo build --offline --locked --manifest-path <disposable-client>/Cargo.toml` passed, exact checkpoint above; client source and lock retained. Inherited Cargo settings, no RUSTFLAGS override, no cargo clean or target-directory deletion. Routine measurement, not independent clean admission build.
* Measurement: client exit 0, intended 2/2 A/Z transactions actually executed; raw stdout/stderr retained.
* Comparison: `python3 compare-after.py` completed, 2 native vs 2 Rust records, 0 differences, compatible_after_normalization true. Script exit alone is not the compatibility criterion.
* Fixture identity: sha256sum -c fixtures.sha256 passed all 13 files.
* Tests including section 2.1 / Clippy / formatting / coverage / clean build: not run or claimed by this measurement; author owns applicable checks.

No C/E, empty/absent-selected-body, H, unsupported-part, malformed-byte or other new case executed. Earlier retained ACEZ findings remain historical; no claim of C/E support or current independent validation is made. Literal quote/backslash body text occurs in the retained selected-body native observations but this A/Z rerun does not serialize those fields. Metadata escaping coverage belongs to author tests, not this pair. This is not proof of general native compatibility.

## Scope / safety / handoff

No repository modification, Git commit, GitHub post or production libmodsecurity use. This source-only archive is for author integration into Git under section 5.5; task explicitly forbids this designer from repository edits, overriding the request to commit evidence. Only temporary client files were modified in private disposable scratch. No network, real request data, interventions, policies, adversarial work, instrumentation, binaries, objects, full environment or credentials collected.

Current serializer uses safe fact reads, String/Vec and standard formatting. No added unsafe or FFI call observed in serializer. Existing Engine paths may indirectly reach pre-existing FFI through compiled rules/extensions, whereas these fixtures have no rules and cannot assess those objects. This measurement is not Safety evidence. Author/reviewer must reconcile actual indirect affected-object reachability at current head and arrange required independent per-object evidence before merge where applicable.

Standing guidance: group related integration modules in shared binaries; targeted changed-scope tests first; preserve coverage/isolation/individual selection; record build/tests/Clippy/fmt separately by revision/configuration/command/outcome; reuse unaffected valid results; formatting-only failures do not invalidate earlier tests; no routine clean or repeated workspace runs.
