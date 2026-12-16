# Rust before/after fixture run receipts

These are raw stdout/stderr captures of the same `dynamic_string_operands.rs` target and its shared native fixture test. The pre-fix code is detached revision `09245272` (before the operand-context implementation); the corrected code is the PR revision named in the encompassing Gap report. Each execution used a separate Cargo target directory (`/tmp/modsec-prechain-target` for pre-fix; workspace `target` for corrected).

Pre-fix command: `CARGO_TARGET_DIR=/tmp/modsec-prechain-target cargo test -p modsec --test dynamic_string_operands --locked --manifest-path /tmp/modsec-prechain/Cargo.toml` (exit 101 expected as a discriminating baseline). The test source was copied from the corrected revision so it is identical; native rule and input files were copied without modification. Seven tests passed and four chain continuation cases failed with `State(MissingVariable("MATCHED_VAR"))`, including the unchanged shared-fixture Rust execution.

Corrected command: `cargo test -p modsec --test dynamic_string_operands --locked` (exit 0; all 11 passed), using the same physical native fixture and input file from the repository. The Rust binary is separate from the native `native` executable; no build outputs are shared. These are author-side before/after regression results, not independent verification.
