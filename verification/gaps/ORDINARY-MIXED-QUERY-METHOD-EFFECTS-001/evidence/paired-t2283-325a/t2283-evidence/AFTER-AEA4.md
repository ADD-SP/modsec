# Exact production AFTER: aea4c9c80eadaf2c734ac8c106d96cc0af689d9a

Participating author evidence measured by agent-5395, NOT independent verification. This supplement supersedes earlier AFTER endpoint conclusions only for this new run. Original reports and observations retain their endpoints.

Clean disposable shared source clone `/tmp/t2283-after-src` from `/workspace`, detached at exact requested aea4c9c80eadaf2c734ac8c106d96cc0af689d9a. Primary product untouched. Compiled public Rust client from rust.rs. Command: `sh /tmp/t2283-evidence/reproduce-rust-only.sh /tmp/t2283-after-src after-aea4`.

## Actual result

**715/755 ordered phase snapshots match preserved native v3.0.17, 40 differ.** All19 invocations load and exit0. Structural/known-answer assertions3015/3015 pass; these do NOT assert whole compatibility. Both exact public GET and POST examples now match native. All GET fixtures, POST single and POST method-first multiple-key fixtures match. Remaining differences:

- post-pair-c0/c1: each29/45 equal; transactions0,1,2,7 differ at phases2–5.
- post-qm-c0/c1: each41/45 equal; transaction0 differs at phases2–5.
- Differences concern retained message MATCHED_VAR_NAME metadata/logdata. For example post-pair-c0 transaction0 has native fruit=Rambutan;name=REQUEST_METHOD, Rust fruit=Rambutan;name=ARGS_POST:basket. Both witness2 records are n=3;path=seed/Persimmon/Rambutan/Rambutan;cap=. post-qm transaction0 has the same distinction. Exact full observations are in after-aea4-differences.json and raw/after-aea4-*.out/.err. Do not claim a whole-scope comparison pass.

See after-aea4-summary.json for per-fixture results, after-aea4-normalized.json for ordered semantic records, after-aea4-runs.json for process results, after-aea4-assertions.json for separate assertion outcomes. Original BEFORE remains521/755 equal on actual task fork b89c4ee1e33350d22af48f2ccbdb6458f06709fb. Earlier AFTER/prototype results are not substituted for this measurement.

## Checks and provenance

Build: `cargo build --locked --manifest-path /tmp/t2283-after-src/Cargo.toml -p modsec --example t2283_paired`, dev profile, PASS (after-aea4-build.log). Measurements PASS execution, comparison has40 differences. Cargo tests, Clippy, formatting, coverage and Safety NOT RUN by Designer on this revision; production author owns those checks. No dependency changes. Tool versions match versions.txt; allowlisted actual versions additionally retained in after-aea4-versions.txt.

Physical scratch files again did not survive the turn boundary. Restored source-only artifact db399c93-cc9e-4364-a09d-328d335ca232, SHA256872927cd0b24feece5f9a85bdc7cfef2e5ec5eeeb338d6cc141efb3b289c5330. All23 restored input hashes match original measured native inputs (after-aea4-integrity.json). New Rust consumes these exact restored paths; after-aea4-physical.json records their identities. Native and BEFORE are reused, not rerun. No cross-turn physical inode continuity or new simultaneous paired-run claim. Prior original paired measurements used identical physical rule/TSV files for both interfaces. This restoration limitation supersedes inherited language that physical files remain across turns.

## Reproduce

Extract combined source-only bundle in /tmp (creating /tmp/t2283-evidence). Clone product into disposable checkout and detach exact aea4c9c80eadaf2c734ac8c106d96cc0af689d9a. Run `sh /tmp/t2283-evidence/reproduce-rust-only.sh ABSOLUTE_CHECKOUT new-label`. This reuses native raw observations. To rebuild/reobserve both public clients on shared physical files, use reproduce.sh; not run this turn. Sources, rules, TSVs, original public provenance, commands and raw records included. No executables or build trees archived.

Only finite local ordinary fruit pass/log inputs. No interventions, network traffic, corpus/scenario execution, instrumentation, security research, secrets or full environment collection. Conclusions limited to measured public log/witness observations; neither full compatibility nor acceptance nor independent evidence.
