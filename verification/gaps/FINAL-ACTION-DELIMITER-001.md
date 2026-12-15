# FINAL-ACTION-DELIMITER-001

- Category: syntax compatibility discrepancy
- Status: open; native syntax acceptance and message/tag effects reproduced
- Scope: ordinary `SecRule` action lists ending at end-of-input or end-of-line without the closing double quote; direct and `Include` loading
- First recorded for this work: `55ef3e28b31f8c1b3d082012c0cf7419e74697e0`

## Observations

The historical continued fixture in `crates/modsec/tests/final_unterminated_continued_action.rs` is retained byte-for-byte. Public comment [#349, comment 7722960441](https://github.com/ADD-SP/modsec/issues/349#issuecomment-7722960441) reports that the historical continued diagnostic fixture without the final action delimiter is accepted by unmodified ModSecurity v3.0.17. The accompanying issue #339 public comment 7722958203 provides corroborating context.

For the four benign `REQUEST_METHOD @streq POST` controls (single-line/continued × LF/no-LF), independent Reviewer agent-1452 reported native v3.0.17 loads successfully and denies POST with status 403; the continued unknown-action typo is rejected. This is reviewer evidence on PR #374 and is not a separately archived harness transcript in this repository.

The permanent Rust regressions are `crates/modsec/tests/final_unterminated_continued_action.rs`. They preserve positive load/effect controls for the historical continued fixture both through `Engine::load` and `Engine::load_file`/`Include`, exercise all four delimiter/line-ending combinations, retain unknown-action rejection, and assert the Rust host-visible message and tag for a labeled continued rule.

## Remaining evidence gap

The previously missing native observable message/tag effect is now reproduced. Exact fixture bytes are embedded in `final-action-native-probe.cc`; raw output is preserved in `evidence/FINAL-ACTION-DELIMITER-001-native.txt`. The v3.0.17 result reports successful load, a matched request-header phase, rule ID 87651, message `fruit-kiwi-marker`, and tag `fruit-pear-marker`. This is native evidence for this continued, no-final-LF case only; it does not establish every possible action or syntax variation.

## Reproduction

Run the permanent Rust coverage with:

```sh
cargo test -p modsec --test final_unterminated_continued_action --locked
```

This checks Rust behavior. Reproduce the native observation from the repository root in the assigned `kon-modsec:swarm-v2` environment with:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/final-action-native-probe.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/final-action-native-probe
/tmp/final-action-native-probe
```

The tested native version was `3.0.17`; source was the unmodified installed API. The program uses an in-process synthetic POST transaction to `/`, with no network target or log sink. The callback warning and unique transaction ID are nondeterministic; the rule ID, match, message and tag are the relevant observations.
