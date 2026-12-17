# Post-integration author replay (2026-12-17)

Scope: the single previously screened original CRS case, REQUEST-920 ordinal 0 / test ID 1 / stage 0 only. CRS source identity is commit `af4996c059bb1bdfc269f685b5c816d33027f242`; selected file SHA-256 `ffdf38c1eb011a1f0b848341ca3af862bb0c87892c9eed58a5578e833ef58ac7`. The existing source screening records that this is an inert ordinary POST form and has no hooks/actions. No other example was inspected or executed. The unchanged offline fixed startup profile is 2165 bytes, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`.

Product revision: `02d90738b8513ed500ef37b7b68fdd0691651a92` (after `merge_base` integrated latest main and resolved the overlap). Native implementation: installed public ModSecurity API reports v3.0.17. Rust test client uses only public `modsec` APIs and the existing local fixed-profile loader. Rust ran first, native second; neither uses network services or modifies rules/configuration. Both use the recorded ordinary request fields and `test=value` body. The unchanged original rule and expected criterion are not implemented in product code.

Commands, from `/workspace`:

```sh
cargo run --offline --quiet --manifest-path /tmp/t2426-current-rust/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native-current
/tmp/t2426-native-current
```

The Rust evidence bundle includes its standalone manifest, generated offline lockfile and client source; both commands exited 0. Actual output is retained separately in `rust.actual.txt` and `native.actual.txt`. Both parsers returned the same `test=value`; all applicable phase calls continued; neither reported an intervention; each observed only the same phase-1 message ID 920180, with producer-local transaction IDs. The original expected absence-of-ID-920420 criterion is true on both. This confirms the previous discrepancy is absent on this revision within the recorded public API channels. It does not establish complete harness/log behavior or full CRS compatibility and is author QA, not independent review or §6.4 evidence.

The only source change needed to resolve the overlap preserves the mainline whole-TX candidate aggregation (`regex.is_none() => matched`) while making empty TX a non-match before negation/aggregation; pattern-selected candidate/context handling remains unchanged. Relevant existing test coverage includes the empty pattern-selected negative case and the whole-TX empty/non-empty boundaries.

中文：本证据仅覆盖已筛查的原始 CRS 用例（REQUEST-920 序号 0、测试 ID 1、阶段 0），不检查或运行同文件其他用例。固定离线配置保持原样；原始内容、公开 API 调用和预期判定分别记录。主线集成后的 Rust 与未修改 v3.0.17 公共 API 均得到 `test=value`，各阶段继续、无干预，且仅观察到同一阶段 1 消息 ID 920180；原始“不出现 920420”判据双方均为真。该结果仅为作者在列明观测通道内的复测，不代表完整测试框架、全 CRS 兼容性、独立复核或 §6.4 安全证据。
