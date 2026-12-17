# Participating ordered-channel implementation trial

This is author/design evidence, NOT independent review or production AFTER.
Subject: #1058 review #6385935584. That public review and the author correction were read in full with read_discussion; its only page had next_offset=null.

## Endpoints and result

Primary remains untouched at d661a5a00d01600e3fe8cab843ebaa1071098ece. A clean source archive of that exact commit was extracted to /tmp/t2171-trial; only this disposable source was changed. The full focused patch and SHA256 source manifest identify the trial. No implementation commit was made.

Actual fork/BEFORE endpoint was df1f3afd3ce20ed13b8778b11f9c1a025702f2bd, NOT moving main or read_pr.base. Native/BEFORE are reused, not measured again. They come from source-only evidence artifact 33b778a1-34ee-48df-83f5-a537d3178293, SHA256 47f1cadd0bcfe5f72b5187d89bd69084a226a48ed9fc2aca8c66548523dcb59f. The original bundle, all raw observations, native public client source and versions are retained under paired2171. Installed native v3.0.17 remains unmodified. No instrumentation or native source edits.

Seven new Rust client executions on the trial completed successfully. All 268 preserved snapshots have:
- zero native retained-message mismatches;
- zero native cumulative callback-message mismatches;
- zero TX mismatches;
- zero finalized audit-selection mismatches;
- zero selected host-H message-ID mismatches;
- zero changes to legacy Rust messages compared with BEFORE.

These are separately checked observables, not inferred from one assertion. compare-trial.py and normalized-trial.json contain every comparison. In particular, prior 36 projection / 6 selection / 24 H mismatches disappear within these inputs. This does NOT establish all engine compatibility or emitted-byte parity.

## Working design

Do not derive native retention by filtering legacy messages(). Introduce separate transaction-owned ordered saved-message storage; populate it while the existing expanded ordinary event is available. Maintain two independent values:
1. delivery/save gate: log/nolog set it; auditlog/noauditlog also set it; last explicit action wins;
2. audit relevance: auditlog/noauditlog set it; log/nolog do not overwrite it.

Initialize delivery from the effective ordinary logging default, then apply explicit actions in their actual order. Preserve the existing Rule.log path and all legacy messages()/observer indexing and callbacks; nolog,auditlog needs an additional native-compatible record despite no legacy record. log,noauditlog retains legacy data but does not save to native-compatible channels. noauditlog,log saves despite false relevance. RelevantOnly selects when a saved relevant message exists or the already-supported relevant status matches. On/Off behavior is unchanged. H reads ALL saved records when the transaction is selected, not only individually relevant records. Save expanded logdata bytes parallel to this new collection so H cannot index the legacy metadata vector by mistake.

The typed trial API actually enumerates the separately saved records: retained_messages() plus message_visibility(). The latter reports save/callback membership, with a separate audit policy annotation. It is not an annotation filter over messages(). The executable example demonstrates the formerly unrepresentable audit-only record. Naming recommendation for adoption: make audit relevance explicit (e.g. audit_relevant), rather than presenting audit_logging_enabled as retention. Do not advertise a callback sink: these are host semantics, not emitted bytes or callback registration.

## Scope and adoption limitations -- inspect, do not apply blindly

This is a scoped implementation experiment, not a production-ready patch. The author owns adoption, full regression preservation, docs and publication.

- Inputs are the preserved finite synthetic ordinary fruit pass/log examples, including altered fruit labels/action orders, original pear and public PUT reconstruction. Phase1, later readbacks, three ordinary phase5 calls, TX effects, fresh/missing cases and On/Off/RelevantOnly are compared. No new native endpoints were duplicated. No traffic, credentials, corpus, intervention calls, security research, FFI edits or unsafe edits were used for this trial.
- New storage is temporarily housed in TransactionState to avoid spreading scratch signature changes. Production can instead pass a dedicated owned message-channel accumulator from Transaction into the evaluator, retaining metadata/context association. Do not couple variable-state equality or extension state snapshots unnecessarily to channel history.
- The trial new collection covers ordinary unchained evaluator records ONLY. It does not implement completed-chain/disruptive record fallback. Therefore unconditional replacement of global audit H/selection by the trial collection would OMIT existing nonordinary records. Preserve those existing paths in the production accumulator (or maintain a clearly scoped ordinary projection without replacing global H until safe). Those paths were not executed or claimed compatible here. Also restrict ordinary extra event construction appropriately before adoption so unsupported paths cannot acquire a new legacy event accidentally.
- Existing incomplete-starter handling was inspected: it explicitly clears log/message/logdata; the trial also disables its delivery flag. No new starter experiment or native claim was made. Completed chains are outside this trial.
- Default loading logic was inspected, not newly compared: existing effective_log_default supplies ordinary delivery seed; defaults.rs already treats auditlog/noauditlog as gate setters; audit annotations remain inherited through existing logic. SecAction final-default handling and rule-update precedence were mirrored mechanically. This is NOT evidence of all default/update/chain behavior. Explicitly preserve existing loading outcomes and observer contracts; the trial changes none of their parser acceptance checks.
- No dependency or lockfile changes. No project-authored unsafe/FFI objects changed. No Safety conclusion is offered.
- Native fixture bytes were restored from the verified archive after disposable workspace reset. Byte identity is proven; historical inode continuity is NOT claimed. Both public clients consume the same physical fixture directory in reproduction; there are no similar-but-separate rule copies in the comparison method.

## Checks (separate outcomes)

Final trial source is identified by source-manifest.sha256, not a production SHA. Commands used CARGO_TARGET_DIR=/workspace/target for reusable build artifacts, stable toolchain and RUSTFLAGS='-D warnings' unless stated otherwise. No full environment dump was collected.

- Build: cargo build --locked -p modsec --example probe2171: PASS, final sources.
- Tests: cargo test --locked -p modsec --test repeated_logging: PASS, 6/6 named tests, including grouped ordered_channel_trial with eight explicit action permutations at phase1/repeated phase5 and fresh transactions. One existing visibility assertion was updated to the newly measured semantics; its legacy messages and annotation assertions remain.
- Clippy: cargo clippy --locked -p modsec --lib -- -D warnings: PASS, final executable production changes.
- Formatting: cargo +nightly fmt --all -- --check: PASS, final sources.
- Ancillary Rustdoc: cargo test --locked -p modsec --doc Transaction: PASS, 11 executable examples and one compile-fail; this ran before the final parallel-logdata-vector change. It is not claimed as a final-source regression run.
- Seven direct public-client runs: PASS on final executable trial, all 268 comparison snapshots shown above. Raw outputs retained as trial-*.out. Final comment-only clarification followed the check runs; formatting was checked afterwards. No broad workspace test or acceptance claim.

## Reproduction

Extract this bundle. In a fresh disposable exact d661a5a00d01600e3fe8cab843ebaa1071098ece checkout run `bash /path/to/t2171-design-trial/reproduce-trial.sh`. It applies the focused patch after checking the endpoint, verifies exact source hashes, compiles the public client from source and runs the scoped tests and comparisons. It reuses the native/BEFORE observations transparently.

For a fresh paired native/BEFORE reproduction, use a SEPARATE extraction as /tmp/paired2171 and the original paired2171/reproduce.sh in a clean disposable fork checkout df1f3afd3ce20ed13b8778b11f9c1a025702f2bd. It recompiles native.cpp with g++ and pkg-config modsecurity and compiles the Rust public client, sharing the actual physical rule files and TSVs. Do not run that command on the modified trial or overwrite the archived evidence. Native audit file naming and normalization are documented in those sources. Versions/normalization limits are retained from the original evidence; no timestamps/IDs were newly normalized away to force agreement.

Corrected production-checkpoint AFTER remains a separate action, only on concrete author request and the exact new checkpoint with the same preserved inputs.
