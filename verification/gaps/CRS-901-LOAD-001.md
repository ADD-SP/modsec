# CRS-901 intact public-loader progress

- **Category:** Load diagnostics / supported SecLang features.
- **Status:** Open. Measurements use the unchanged configured CRS v4.31.0 tree and Rust public `Engine::load_file`; no CRS transactions were run.
- **Reproducer:** `cargo test -p modsec --test crs_startup_syntax public_loader_smoke_for_intact_setup_and_lexically_included_rules -- --ignored --nocapture`.
- **Preserved observations:**
  1. Before #92 chain support, intact setup+27 stopped at `REQUEST-901-INITIALIZATION.conf:440` (`unsupported action chain`). `REQUEST-911-METHOD-ENFORCEMENT.conf:28` also stopped at chain.
  2. After #92 integration and this PR's chained-rule `initcol` lowering, intact setup+27 advances through `REQUEST-901-INITIALIZATION.conf:451` (the terminal SecRule carries literal `initcol:global=global` and dynamic `initcol:ip=%{remote_addr}_%{MATCHED_VAR}` on its action list).
  3. After supporting both actions in the chain compiler path, the current next blocker is `REQUEST-901-INITIALIZATION.conf:463`, `unsupported or malformed ctl action` (`ctl:forceRequestBodyVariable=On`). `REQUEST-911-METHOD-ENFORCEMENT.conf` now loads individually; intact `RESPONSE-980-CORRELATION.conf` continues to load.
- **Validation boundary:** The focused Rust regression verifies that a complete chain binds a dynamic IP key and a literal GLOBAL namespace, that an incomplete chain does not bind IP, and that a subsequent GLOBAL write/read uses the initialized namespace. This is load/execution coverage, not full CRS compatibility evidence. Native dynamic-IP observations are retained separately in PR #191's referenced artifact; no compatibility claim is made for the complete fixture.
