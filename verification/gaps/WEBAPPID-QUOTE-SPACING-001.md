# WEBAPPID-QUOTE-SPACING-001: quoted label spacing readback

Status: confirmed Rust/native discrepancy; focused fix in this PR.

## Scope and reproduction

On the same local installed ModSecurity 3.0.17 build, load each corresponding physical fixture below with `RulesSet::loadFromUri`, and read public `RulesSet::m_secWebAppId.m_value`. Rust reads those same files with public `Engine::load_file` / `RuleSet::web_app_id()`. These are benign labels only; no transactions or traffic.

Environment: `pkg-config --modversion modsecurity` -> `3.0.17`; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Client: `native_client.cpp` (C++ public API); Rust client: `rust_client.rs`. Reproduce with `g++ -std=c++11 native_client.cpp $(pkg-config --cflags --libs modsecurity) -o native_client && ./native_client fixtures` and `cargo test -p modsec --test web_app_id` (Rust API regression; fixtures described below).

Original prior single-space fixture: `SecWebAppId "Apple"` returned `Apple"` in both implementations. Minimal variants differ only in the count of ASCII spaces between directive and opening quote: one, two, three. Native readback is respectively `Apple"`, `Apple`, `Apple`; Rust before fix returned `Apple"` for all three. Plain `SecWebAppId Apple` is a control and returns `Apple` in both. Missing is a separate control: Rust API returns empty string; native unset property has `m_set == false` and empty `m_value`.

Results above preserve the returned strings byte-for-byte; quotes are shown explicitly and are part of the value only where stated. No tabs, transactions, other directives, corpus, questionable paths, instrumentation, or effects are involved. This evidence is scoped to the installed unmodified 3.0.17 build and public readbacks; it does not establish broader parser behavior.
