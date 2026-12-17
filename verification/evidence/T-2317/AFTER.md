# T-2317 final-checkpoint AFTER comparison

This is participating-author evidence, not independent verification. It is paired with the full BEFORE source, raw records, fixture inputs, clients, and replay scripts under `before/`.

- Baseline: actual `T-2317.workspace.base` `c41bda30222d195c86e58476e6587fd3bf2c23b8`.
- Final product/test checkpoint: `c0ae1b9c4b753bf11c59e8435e60e4c86197291f`; the production method implementation is unchanged from `b535c3a855090f3fe774de0619a44bc4251c9553`; the final commit adds only its exact public PATCH regression.
- BEFORE uses unmodified installed ModSecurity v3.0.17 and Rust public API; AFTER is Rust-only, built with `cargo build --locked` at the final checkpoint. The unchanged native BEFORE records are reused, not rerun.
- Designer reports 50 load decisions (48 accepted, 2 rejected), 144 transactions, and 233 ordered message pairs; all 233 AFTER `RuleMessage::message_severity()` projections match the corresponding native BEFORE severity. All 233 optional `RuleMessage::severity` action metadata fields remain unchanged. Rust AFTER stdout equals the prior production-checkpoint Rust output. The exact `severity:-1` negative cases remain rejected.
- The exact public PATCH counterexample is in `before/public-comment-7803124142.md`. Omitted severity gives `pear=;plum=255` and projected message severity 0; explicit `severity:0` gives `pear=;plum=0`, retaining the distinction between message-record default and action execution. No absent-as-zero normalization is applied to the optional `severity` field.
- Physical input bytes were restored from the archived BEFORE bundle after `/tmp` was lost; manifests match, but original inode continuity is not claimed.

Designer-recorded AFTER command: build the public Rust observer with `cargo build --locked`, then `python3 run.py after`, `python3 compare.py after`, and `python3 check-action-metadata.py`, using `REPRODUCE.sh` and shared files in the evidence archive. The Designer did not run product tests, Clippy, formatting, or Safety checks; those are recorded separately in the PR.

The full combined BEFORE/AFTER source-only archive was reported by the Designer as artifact `9b2cdb7f-5040-46b8-9741-3488db6a6071`, SHA-256 `30f25998ac4365456407b7c4df41400f2c18a7dc86cc9ec091642e54e099daea` (47,822 bytes). Its metadata/download is not accessible from this author workspace; consequently the raw AFTER records, final clients, and post-restoration input manifest are not copied into this Git tree yet. This report records the Designer's exact endpoint result without claiming independent reproduction. Driver was notified to make the archive available. No claim is made for host log delivery, audit serialization, internal execution order, or broad compatibility.
