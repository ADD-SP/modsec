# WEBAPPID-QUOTE-SPACING-001: quoted label spacing readback

Status: confirmed Rust/native discrepancy; focused fix in this PR.

## Scope and reproduction

On the same local installed ModSecurity 3.0.17 build, load each corresponding physical fixture below with `RulesSet::loadFromUri`, and read public `RulesSet::m_secWebAppId.m_value`. Rust reads those same files with public `Engine::load_file` / `RuleSet::web_app_id()`. These are benign labels only; no transactions or traffic.

Environment: `pkg-config --modversion modsecurity` -> `3.0.17`; source archive `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The native source is `verification/gaps/webappid-spacing/native_client.cpp`; the Rust public API client is the checked-in integration test `crates/modsec/tests/web_app_id.rs` (there is no standalone `rust_client.rs`). From repository root, compile and run the native reader against the physical fixture directory, then run the Rust API regression:

```sh
g++ -std=c++17 verification/gaps/webappid-spacing/native_client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/webappid-native
/tmp/webappid-native verification/gaps/webappid-spacing/fixtures
cargo test -p modsec --test web_app_id quoted_webappid_readback_tracks_ascii_separator_spacing --locked
```

Original prior single-space fixture: `SecWebAppId "Apple"` returned `Apple"` in both implementations. Minimal variants differ only in the count of ASCII spaces between directive and opening quote: one, two, three. Native readback is respectively `Apple"`, `Apple`, `Apple`; Rust before fix returned `Apple"` for all three. Plain `SecWebAppId Apple` is a control and returns `Apple` in both. Missing is a separate control: Rust API returns empty string; native unset property has `m_set == false` and empty `m_value`.

Results above preserve the returned strings byte-for-byte; quotes are shown explicitly and are part of the value only where stated. No tabs, transactions, other directives, corpus, questionable paths, instrumentation, or effects are involved. This evidence is scoped to the installed unmodified 3.0.17 build and public readbacks; it does not establish broader parser behavior.

Reproduction result on this tree: the documented native command (C++17 required by the installed headers) printed `1 errors=0 set=1 bytes=6 value=Apple<DQ>`, `2 errors=0 set=1 bytes=5 value=Apple`, `3 errors=0 set=1 bytes=5 value=Apple`, `4 errors=0 set=1 bytes=5 value=Apple`, `5 errors=0 set=0 bytes=0 value=`. The documented Rust command ran the named integration test: 1 passed, 8 filtered out; it loads fixtures 1–3 via `Engine::load_file`. Plain and missing controls are fixtures 4 and 5, measured by the native client; Rust test controls use the public in-memory API. The previous `-std=c++11` command was not reproducible with installed headers (they use C++17 facilities); corrected to C++17. Native client reads `RulesSet::m_secWebAppId` directly and outputs byte lengths plus explicit quote marker; no fixture rewriting. Environment was the current local installed pkg-config library (3.0.17), source archive SHA above. This is a scoped local reproduction, not independent verification.

## 中文

在相同物理夹具上，使用公开 `RulesSet::loadFromUri` 和 `m_secWebAppId` 读取 native 值；Rust 使用公开 `Engine::load_file` / `RuleSet::web_app_id()`。执行命令及准确源码路径见上文。native 实测依次为：1 个空格 `Apple"`（6 字节），2 个空格 `Apple`（5 字节），3 个空格 `Apple`（5 字节）；普通标签 `Apple`（5 字节）；缺失属性 `m_set=false`、空值。Rust 命名测试通过（1 passed，8 filtered），并加载 1–3 号物理文件。此前的 C++11 命令无法编译，因为已安装头文件使用 C++17 特性，故修正为 C++17。引号以 `<DQ>` 明确表示，长度按原始返回字节计算。版本为本机 `pkg-config` 安装的未修改 v3.0.17，源码归档 SHA 如上。本结果仅为范围有限的本地复现，不是独立验证。
