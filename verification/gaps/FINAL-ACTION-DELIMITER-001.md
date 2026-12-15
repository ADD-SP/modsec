# FINAL-ACTION-DELIMITER-001

- Category: syntax compatibility discrepancy
- Status: open; native syntax acceptance independently observed, native label behavior not yet verified
- Scope: ordinary `SecRule` action lists ending at end-of-input or end-of-line without the closing double quote; direct and `Include` loading
- First recorded for this work: `55ef3e28b31f8c1b3d082012c0cf7419e74697e0`

## Observations

The historical continued fixture in `crates/modsec/tests/final_unterminated_continued_action.rs` is retained byte-for-byte. Public comment [#349, comment 7722960441](https://github.com/ADD-SP/modsec/issues/349#issuecomment-7722960441) reports that the historical continued diagnostic fixture without the final action delimiter is accepted by unmodified ModSecurity v3.0.17. The accompanying issue #339 public comment 7722958203 provides corroborating context.

For the four benign `REQUEST_METHOD @streq POST` controls (single-line/continued × LF/no-LF), independent Reviewer agent-1452 reported native v3.0.17 loads successfully and denies POST with status 403; the continued unknown-action typo is rejected. This is reviewer evidence on PR #374 and is not a separately archived harness transcript in this repository.

The permanent Rust regressions are `crates/modsec/tests/final_unterminated_continued_action.rs`. They preserve positive load/effect controls for the historical continued fixture both through `Engine::load` and `Engine::load_file`/`Include`, exercise all four delimiter/line-ending combinations, retain unknown-action rejection, and assert the Rust host-visible message and tag for a labeled continued rule.

## Remaining evidence gap

Native fruit-label/message effects have not been verified. Agent-1478's limited artifact `c12aad75-0a31-478b-8d7b-2284d74ea6b8` records only a candidate continued rule load and typo rejection, without durable raw output or exact fixture bytes. Do not treat Rust-side label assertions as native compatibility evidence. Preserve the native result and fixture when independently checked, then update this record and close only after the native observable result agrees.

## Reproduction

Run the permanent Rust coverage with:

```sh
cargo test -p modsec --test final_unterminated_continued_action --locked
```

This checks Rust behavior only; it does not reproduce the native observations above.
