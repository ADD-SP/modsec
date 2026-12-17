# Named URL-encoded POST candidate effects — T-2245

## Result and scope

This Phase 1 increment extends the existing ordinary single-named request-argument effect path to `ARGS_POST` and applies the native same-key candidate ordering to named POST arguments. The implementation stays in the evaluator; it changes no readback projection. Permanent coverage is in the existing `readback` integration-test binary.

The participating Designer's source-built BEFORE/AFTER comparison used the public #1068 counterexample in comment #7799549577 and finite synthetic fruit-label pass/log fixtures. At task base `abf35202bc2eca5561250d2e1a66e056caae4e34`, ordinary form streams and capture-dependent streams differed; GET controls agreed. At `45d173f868d6e38344b6f73e872f8376520072fa`, both ordinary POST streams agreed, while capture-dependent POST differed. At exact production checkpoint `ffcc9f3b2ddd84c1b9ae3671e0ce60998495c7f3`, all six preserved fruit configurations (66 fresh transactions per engine) had identical complete ordered OBS streams. The public repeated/empty-member input now agrees at `seed-GUAVA-APRICOT|APRICOT|APRICOT|3|ARGS_POST:regex(^crate_)`. Ordinary POST and GET controls, reversed and duplicate positives, empty, absent, misses, and fresh-transaction controls also agreed on these preserved inputs. This finite measurement is not a claim of general compatibility.

The public example's positive patterned selector is not generalized by this implementation. No mixed-method rules, chains, multiMatch refactor, arbitrary argument families, host readback changes, or empty/absent conflation are included. Equal/empty/absent/single controls and both GET comparison controls are reported only for their measured inputs. Ordinary patterns, pattern count-name projection and other candidate-selection interactions remain separately tracked.

## Reproduction evidence

The complete screened source-only comparison package is retained under `evidence/`:

- `public-7799549577.txt`: full cited public discussion body.
- `fixtures/`, `client.rs`, `native.cpp`: shared physical inputs/rules and source-built Rust/native clients.
- `before/`, `after/`, `after45/`, `afterff/`: raw outputs, normalized ordered observations, and diffs.
- `AFTER.md`, `AFTER45.md`, `AFTERff.md`, `comparison*.json`, `commands.jsonl`, `versions*.txt`: endpoint provenance, reproduction commands, comparisons, and allowlisted versions.

The measured endpoints are the actual task base and exact production checkpoints documented in the reports. The official reference was the installed, unmodified public ModSecurity v3.0.17; clients were compiled from source. At turn turnover the original temporary input files disappeared; the Designer restored the source archive and verified fixture/input hashes against BEFORE, then used the same restored physical files for each native/Rust pair. Byte identity is verified; original cross-turn inode continuity is not claimed. Participating-author measurements are not independent reviewer verification. The exact AFTER source-only archive SHA-256 is `89ee89b062bf3691c3af2996f1f8a5e6e228eddb952c757a4efef0a1053c8b14`; its raw/normalized `afterff/` records and comparator are included here.

Commands on current production checkpoint: `cargo test -p modsec --test readback --locked`; `cargo test --workspace --locked`; `cargo clippy -p modsec --all-targets --locked -- -D warnings`; `cargo +nightly fmt --all -- --check`. These checks pass at the current production code checkpoint `45d173f868d6e38344b6f73e872f8376520072fa`; the final strengthened test assertion was also rerun with the full `readback` target and workspace. No Miri/Safety task is implicated: the edited evaluator and tests add no unsafe block, unsafe impl, or FFI and have no indirect unsafe-object effect identified.

The reference/runtime and compiler identifiers, lockfile and source/build commands are allowlisted in the evidence files. No dependencies were added. This evidence is finite local conformance work only; no live traffic, security corpus, instrumentation, intervention calls, or security testing was performed.
