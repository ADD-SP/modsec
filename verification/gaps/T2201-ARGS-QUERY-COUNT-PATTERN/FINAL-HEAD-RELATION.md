# Exact final-head relationship and checks

- Final published production head: `7e96c4d2d7ab369e5bfec688346fadba6211a670`.
- Designer's metadata-fixed source comparison: `6e00315210c26c17456fa6aae3f47fc9fd337369`.
- The recorded command `git diff --ignore-all-space --exit-code 6e00315210c26c17456fa6aae3f47fc9fd337369 7e96c4d2d7ab369e5bfec688346fadba6211a670 -- crates/modsec/src/evaluate.rs` exited 0. Raw whitespace diff is 7 insertions/7 deletions, indentation-only rustfmt of `.then` closure. No code or test file differs semantically. **No Designer execution is claimed at 7e96c4d.** The exact source relation is cited to justify reusing the 6e00315 paired observations for the unchanged production behavior; formatting was checked separately at final head.

## Product checks, separately recorded

| Command | Revision | Scope/result |
|---|---|---|
| `cargo test -p modsec --test request_count` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 27 passed, including patterned count metadata assertion. |
| `cargo test -p modsec --lib` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 278 passed. |
| `cargo test --workspace --locked` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | Failed at inherited `-p modsec --test target_update`: `message_named_args_target_retains_added_candidate_metadata`; actual `ARGS_GET:original=apple`, expected `ARGS:added=apple`. Workspace execution stopped at this failure; subsequent targets did not run. No change was made to this test or ById production path. |
| `cargo clippy -p modsec --all-targets -- -D warnings` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | Passed. |
| `cargo +nightly fmt --all -- --check` | `7e96c4d2d7ab369e5bfec688346fadba6211a670` | Passed. |

The 6e00315 paired Designer report and source/raw evidence are retained in `METADATA-AFTER-REPORT.md`, `metadata-after/`, and the manifests. It reports both affected GET pattern fixtures 26/26 full ordered observations equal to retained native output, including native `regex(...)` metadata and phase-2 TX readback. This is participating-author evidence, not independent verification. Historical BEFORE/AFTER physical inode continuity is not claimed. No merge requested while the inherited workspace regression remains failing.
