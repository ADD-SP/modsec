# T-1176 retained response metadata / T-1176 保留的响应元数据

Status: author paired reproduction; independent confirmation pending. Scope is synthetic phase-3 `pass,log` metadata only. No traffic actions or policy behavior are involved.

## Inputs and baseline

Native source and unmodified ModSecurity v3.0.17 results are in artifact `6d8d835a-1a7e-4fca-90a1-633949da252e` (SHA-256 `ec19ea068d6e59676ae6810c4b475a4ff0f8d13822acc8d6e90e4f996e0441df`). Its `REPORT.md`, exact physical configs, source, executables, environment record, and raw output provide reproduction provenance. `bash /tmp/T1176-native/reproduce-separate.sh` completed successfully in this workspace's supplied environment. It uses the same four-rule physical `msg.conf`, `logdata.conf`, and `tag.conf`, with `/other`, and attaches one `X-Fruit` immediately before response phase 3. Each config loads four rules; each phase and attachment reports 1.

## Paired Rust result

The Rust public-API permanent regression is `retained_metadata_interpolates_attached_response_header_member` in `crates/modsec/tests/rule_messages.rs`, run with `cargo test -p modsec --test rule_messages --locked` at PR head `e5692bdfc90abaa89f209add623a668441722eb1` (70 passed). It currently exercises matching plum, fresh peach, literal POST, absent matching PUT, and nonmatching URI, asserting retained `msg`, `logdata`, and `tag` values. Values agree with the native results recorded in the artifact.

**Limitation:** Rust test constructs semantically equivalent rule text in-memory instead of loading the native physical files. Rust API has no direct low-level `addResponseHeader`-then-phase API; it borrows response headers on `Request` construction. Thus exact physical-file/equivalent attachment-timing paired replay is not yet available, and this report is author evidence, not independent §5.5 verification. Native's isolated configs include `msg='fruit=%{RESPONSE_HEADERS:X-Fruit}'`, `logdata='fruit=%{RESPONSE_HEADERS:X-Fruit}'`, and `tag='fruit-%{RESPONSE_HEADERS:X-Fruit}'`; native expected attached values apple/pear, literal, absent empty suffix, and no record for nonmatch.

## Reproduction / 复现

Native: restore the artifact under `/tmp/T1176-native` and run `bash /tmp/T1176-native/reproduce-separate.sh`. Rust: from repository root, run `cargo test -p modsec --test rule_messages --locked retained_metadata_interpolates_attached_response_header_member -- --exact` (or omit the filter to run the full target). Keep URI `/other`, phase-3 evaluation, and the single synthetic response field behavior. This evidence covers ASCII `X-Fruit` only; it does not establish arbitrary variables, non-UTF-8 byte projection, all attachment/lifetime paths, or independent compatibility.

## 中文摘要

范围仅为合成事务中 phase 3 的 `pass,log` 元数据，不涉及流量动作或安全策略。原版 v3.0.17 的源码、物理规则文件和原始输出保存在上述不可变证据包中；独立配置分别检查 `msg`、`logdata`、`tag`，结果为 apple/pear、literal、匹配但缺少字段时的空后缀，以及非匹配时无记录。Rust 永久回归覆盖同类值并通过 70 项测试。当前 Rust 回归以内存规则测试，没有逐字读取原版物理配置；Rust 借用请求头 API 也不等同于原版低层添加响应头的调用时序。因此这只是作者配对复现证据，独立 §5.5 复验仍待完成。证据仅限 ASCII 合成值。
