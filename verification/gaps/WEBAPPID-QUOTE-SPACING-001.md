# WEBAPPID-QUOTE-SPACING-001: quoted label spacing readback

Status: confirmed Rust/native discrepancy; focused fix in this PR.

## Scope and reproduction

On the same local installed ModSecurity 3.0.17 build, load each corresponding physical fixture below with `RulesSet::loadFromUri`, and read public `RulesSet::m_secWebAppId.m_value`. Rust reads those same files with public `Engine::load_file` / `RuleSet::web_app_id()`. These are benign labels only; no transactions or traffic.

Environment: `pkg-config --modversion modsecurity` -> `3.0.17`; source archive `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The native source is `verification/gaps/webappid-spacing/native_client.cpp`; the Rust public API client is the checked-in integration test `crates/modsec/tests/web_app_id.rs` (there is no standalone `rust_client.rs`). From repository root, run both public-API clients against the same physical fixtures. The Rust integration test prints each raw observation; the saved `rust.raw` is those numbered lines with test-harness output omitted. `native.raw` is the native client stdout:

```sh
g++ -std=c++17 verification/gaps/webappid-spacing/native_client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/webappid-native
/tmp/webappid-native verification/gaps/webappid-spacing/fixtures > /tmp/native.raw
cargo test -p modsec --test web_app_id quoted_webappid_readback_tracks_ascii_separator_spacing --locked -- --nocapture > /tmp/rust-test.log
grep -E '^[1-5] errors=' /tmp/rust-test.log > /tmp/rust.raw
```

Original prior single-space fixture: `SecWebAppId "Apple"` returned `Apple"` in both implementations. Minimal variants differ only in the count of ASCII spaces between directive and opening quote: one, two, three. Native readback is respectively `Apple"`, `Apple`, `Apple`; Rust before fix returned `Apple"` for all three. Plain `SecWebAppId Apple` is a control and returns `Apple` in both. Missing is a separate control: Rust API returns empty string; native unset property has `m_set == false` and empty `m_value`.

Results above preserve the returned strings byte-for-byte; quotes are shown explicitly and are part of the value only where stated. No tabs, transactions, other directives, corpus, questionable paths, instrumentation, or effects are involved. This evidence is scoped to the installed unmodified 3.0.17 build and public readbacks; it does not establish broader parser behavior.

Reproduction result on this tree: the exact commands above produce the five lines in the committed `native.raw` and `rust.raw`; the Rust test loads fixtures 1–5 through `Engine::load_file` (1 passed, 8 filtered out). The previous `-std=c++11` command was not reproducible with installed headers (they use C++17 facilities); corrected to C++17. Native client reads `RulesSet::m_secWebAppId` directly and outputs byte lengths plus explicit quote marker; neither client rewrites fixtures. Environment was the current local installed pkg-config library (3.0.17), source archive SHA above. This is a scoped local reproduction, not independent verification.

## 中文

在相同物理夹具上，使用公开 `RulesSet::loadFromUri` 和 `m_secWebAppId` 读取 native 值；Rust 使用公开 `Engine::load_file` / `RuleSet::web_app_id()`。上文列出从仓库根目录运行两个客户端并提取原始输出的精确命令。两端结果及原始输出见提交的 raw 文件；Rust 命名测试读取 1–5 号物理文件并通过（1 passed，8 filtered）。此前的 C++11 命令无法编译，因为已安装头文件使用 C++17 特性，故修正为 C++17。引号以 `<DQ>` 明确表示，长度按原始返回字节计算。版本为本机 `pkg-config` 安装的未修改 v3.0.17，源码归档 SHA 如上。本结果仅为范围有限的本地复现，不是独立验证。
