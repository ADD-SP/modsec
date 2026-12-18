# UNIT-OP-CAPTURE-001: Rust libinjection operator capture differs

- **Category/status:** semantic difference / open
- **Scope:** original ModSecurity v3.0.17 Automake UNIT registration `operator-libinjection-error.json`, ordinals 2 (`detectXSS`) and 3 (`detectSQLi`), with no error override.
- **Found at:** `434baf5f388ef321eed899d43db6b4a6c5679541` (T-3158 report revision; observations were produced on its recorded base `fdc3d7bc132675392e712d5fd6480deb4237b016`).
- **Expected:** source `ret=1`; capture enabled; output equals input for ordinal 2 and `f(f(f` for ordinal 3.
- **Observed:** paired native and Rust boolean outcomes are both match. Native captures equal the respective expected strings; Rust capture is empty for both. Therefore expected capture assertion passes natively and fails on Rust.
- **Evidence:** `verification/official-unit-replay/T-3158-UNIT-REMAINDER.md`, “Occurrence accounting”; original fixture is identified there by upstream archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The four-row machine source inventory is `verification/official-unit-replay/operator-libinjection-error.json`.
- **Reproduction:** see the paired local replay command and tool description in the linked report. The report states that local replay used unchanged inputs offline, without external traffic or generated variants. It was not an independent replay in this follow-up.
- **Disposition:** unresolved. No fix or independent re-verification is claimed. The two ordinals with `libinjection_override="error"` are not part of this gap: their no-override observations are not equivalent to faithful source executions under injected error state.
