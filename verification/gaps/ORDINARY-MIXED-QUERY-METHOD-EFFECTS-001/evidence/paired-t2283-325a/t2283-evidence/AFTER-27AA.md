# Exact requested production checkpoint AFTER

Agent-5395 participating author evidence, NOT independent verification. This supplement governs the new run; inherited reports retain their original endpoint provenance.

Requested and actually compiled source: **27aa31b98bfffe74bfae6d16610a016e15fad08e**, clean disposable shared clone `/tmp/t2283-after-src` of primary `/workspace`. Actual endpoint is recorded in after-27aa-endpoint.txt. Primary product was not edited or committed. Public Rust client compiled from preserved rust.rs, not an archived executable.

**Observed result: 533/755 ordered phase snapshots equal preserved native v3.0.17; 222 differ.** All 19 invocations load and exit0. Structural/known-answer assertions3015/3015 pass; they are NOT assertions of whole compatibility. Exact public GET missing extra remains native n=2 versus Rust n=1; matching extra remains native n=3 versus Rust n=1. Exact public repeated POST remains native n=2 versus Rust n=1. GET pair/single controls and POST single controls match. Expanded mixed method/multiple-key GET and POST effects, retained metadata, capture and later readback differences are enumerated in after-27aa-differences.json. Public raw records remain in raw/after-27aa-public-*.out; full paired records in after-27aa-normalized.json. This checkpoint is NOT a comparison pass. Current aggregate compatibility count equals c739, but individual records differ in 54 snapshots; see after-27aa-vs-c739.json. This is not the successful scratch prototype.

## Separate checks

- Build: `cargo build --locked --manifest-path /tmp/t2283-after-src/Cargo.toml -p modsec --example t2283_paired`, dev profile, PASS. Log after-27aa-build.log.
- Measurement: `sh /tmp/t2283-evidence/reproduce-rust-only.sh /tmp/t2283-after-src after-27aa`, PASS execution; compatibility result above. Full invocation results and assertions retained.
- Cargo tests, Clippy, formatting, workspace tests, coverage and Safety: NOT RUN on27aa by this Designer; author owns production checks. No dependencies changed.

## Restoration and reproduction

Scratch physical files did not survive the preceding turn. Restored from immutable source-only artifact3c91e9b0-4953-419f-aacc-3240d527ba85 (SHA25658f0eddf85c2c1002894d57f13016b66d98d91822e50757a205492788e74b729). All23 restored rule/TSV input bytes match original measured native hashes, verified anew in after-27aa-integrity.json. New Rust run consumes these exact restored shared files. Original native and BEFORE runs were NOT repeated. There is no cross-turn inode-continuity or new simultaneous physical-native-run claim. Original paired physical-file evidence and public provenance remain in the inherited reports and manifests. after-27aa-physical.json records actual restored physical identities. This limitation supersedes any inherited blanket statement that original physical files remain across turns.

Extract combined bundle under /tmp/t2283-evidence. Clone source into a disposable directory, checkout exact27aa31b98bfffe74bfae6d16610a016e15fad08e, run `sh /tmp/t2283-evidence/reproduce-rust-only.sh ABSOLUTE_CHECKOUT new-label`. That reuses native observations. To remeasure both public interfaces on shared physical files, use reproduce.sh instead; not run this turn. Successful disposable prototype remains separately reproducible at44b137f46b166767570656da2eac45f6fe15dc0e plus prototype.patch, SHA2562183337dd17e4d6c47135d615e53e6394aff410564599508056916ca0950d183; see C739-AND-PROTOTYPE.md for its tests and limits. No production success claim is inferred from prototype results.

Only finite local ordinary synthetic fruit pass/log inputs. No instrumentation, intervention calls, traffic, corpus, security research, credentials or environment dumps. All original scope limitations remain; not acceptance evidence.
