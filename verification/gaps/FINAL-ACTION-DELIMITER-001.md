# FINAL-ACTION-DELIMITER-001

- Category: syntax compatibility discrepancy
- Status: open; scoped native syntax acceptance and message/tag effects reproduced
- Scope: ordinary `SecRule` action lists ending at end-of-input or end-of-line without the closing double quote; direct and `Include` loading
- First recorded for this work: `55ef3e28b31f8c1b3d082012c0cf7419e74697e0`

## Observations

The historical continued fixture in `crates/modsec/tests/final_unterminated_continued_action.rs` is retained byte-for-byte. Public comment [#349, comment 7722960441](https://github.com/ADD-SP/modsec/issues/349#issuecomment-7722960441) reports that the historical continued diagnostic fixture without the final action delimiter is accepted by unmodified ModSecurity v3.0.17. The accompanying issue #339 public comment 7722958203 provides corroborating context.

The checked-in native probe now records all four benign `REQUEST_METHOD @streq POST` forms (single-line/continued × final LF/no final LF), plus a continued no-final-LF rule reached through `Include` in a temporary child file. Every case loads (`load=1`), matches POST, and exposes rule 87651, message `fruit-kiwi-marker`, and tag `fruit-pear-marker`. The phase return is printed on a separate line from the rule callback observations.

The permanent Rust regressions are `crates/modsec/tests/final_unterminated_continued_action.rs`. They preserve positive load/effect controls for the historical continued fixture both through `Engine::load` and `Engine::load_file`/`Include`, exercise all four delimiter/line-ending combinations, retain unknown-action rejection, and assert the Rust host-visible message and tag for a labeled continued rule.

## Remaining evidence gap

`processRequestHeaders()` returns `1` in each successful case. This is the phase API return, not the callback's log text and not an intervention: the fixture uses the non-disruptive `log` action and no deny action. The observable log callback writes a warning because this standalone probe intentionally installs no connector callback. Independently, `m_rulesMessages` contains the matching rule with its configured message and tag. Transaction IDs in callback text vary and are not used as evidence.

Exact constructed fixture bytes and raw standard output/error are available from the source and `evidence/FINAL-ACTION-DELIMITER-001-native.txt`; version, compiler, pkg-config flags and source archive digest are in `evidence/FINAL-ACTION-DELIMITER-001-native.environment`. The fixture uses a synthetic in-process POST to `/`, and the Include case uses a temporary directory and ordinary local files; no live traffic or external target is involved. The native result is evidence only for these four syntax endings and the stated continued Include control, not all action combinations or general grammar recovery. The unknown-action Rust regression remains in place; the native probe does not test it.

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

The tested native version was `3.0.17`; source was the unmodified installed API. The program uses in-process synthetic POST transactions to `/`. The callback warning and unique transaction IDs are nondeterministic; the rule ID, match, phase return, message and tag are the relevant observations.
