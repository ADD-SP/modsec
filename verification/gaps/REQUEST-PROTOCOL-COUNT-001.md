# REQUEST_PROTOCOL scalar count (T-2042)

**Status:** implementing; paired native evidence is incomplete. This record is deliberately limited to ordinary synthetic label rules.

The source-built before observation is the assigned baseline `918088f8155815271e8245f2bfa8baea46caadc1`: `compile.rs` admits `REQUEST_PROTOCOL` as a scalar selector but does not list it among count families, so `&REQUEST_PROTOCOL` reaches the unsupported-count-target rejection. This is also the missing-family condition documented by public PR #992's exact integrated-main comment 7790798107. The original public counterexample from that comment was read in full (HEAD `/fruit/quince?label=yellow`, version 1.0, IDs 204399/204398); native accepted and matched the `@eq 1` positive but not the `@eq 0` negative, while Rust rejected both. It was not presented as a new execution here.

The change adds this scalar to the existing plain-string count family and count-selector admission lists; evaluation still uses the generic `RequestCount` machinery. No selector outside REQUEST_PROTOCOL is changed. Keyed/dotted protocol counts remain rejected. Regression lives in the existing shared `request_count` binary and checks positive/negative cardinality, phases 1/2/5, fresh repeated transactions, logdata `MATCHED_VAR`, later TX witness, ordinary `REQUEST_PROTOCOL` readback and malformed keyed forms. The public API can express absent protocol; test verifies its readback is absent, but does not claim native parity for absent protocol.

## Reproduction files

`REQUEST-PROTOCOL-COUNT-001/rules.conf` and `native.cpp` are the shared physical input and source consumer. Environment observed: `pkg-config --modversion modsecurity` => `3.0.17`; `c++ --version` => Debian 14.2.0. Native source compile command:

```sh
c++ -std=c++17 verification/gaps/REQUEST-PROTOCOL-COUNT-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/protocol_count_native
/tmp/protocol_count_native verification/gaps/REQUEST-PROTOCOL-COUNT-001/rules.conf
```

The attempt returned `load_errors=5` (captured in `native.raw`); therefore it is an environment/consumer reproduction failure, not a valid native post-fix observation. Do not treat native parity as established. Rust check: `cargo test --locked -p modsec --test request_count request_protocol_count -- --nocapture` (one test passed at implementation worktree). The required reliable identical-input before/after native observation, raw ordered records, complete transaction comparison and paired post-fix report remain outstanding. This is not independent verification or a compatibility claim.
