# IP collection message macro readback

## Provenance

- Oracle: unmodified ModSecurity v3.0.17, `pkg-config --modversion modsecurity` reported `3.0.17`.
- Source case: `/opt/modsecurity-3.0.17/test/test-cases/regression/action-expirevar.json`, unchanged cases 1 and 2.
- Original Rust revision: `4df657b68863ce24fffea16a45675d94fed5fd29`.
- Rules and expected messages are the original fixture values: case 1 uses `initcol:ip='127.0.0.1'`, sets `ip.mycount1=100`, expires at 60 seconds, then logs `%{ip.mycount1}`; expected message is `mycount1 is 100`. Case 2 uses expiry 0 and count operator `@eq 0`; expected message is `mycount1 is `.
- Synthetic request: `GET /?key=value`, `Host: localhost`; no external traffic.

## Paired observation

The native public C++17 client loaded both rule sets (`RulesSet::load` returned 3), and both request phases returned 1. Native callback diagnostics showed case 1 `IP:mycount1` value `1`, message `mycount1 is 100`; case 2 value `0`, message `mycount1 is `.

The Rust public API loaded both rule sets and completed request headers. Before the fix, request-body processing failed for both with `State(InvalidMacro("ip.mycount1"))`. Root cause: ordinary retained-message expansion passed global/resource collection context but omitted the selected IP key and did not dispatch `IP.member` macros to the collection store. Logdata already had a separate IP expansion path, which did not cover ordinary `msg` text.

The fix supplies the selected IP key for ordinary message expansion and resolves IP macro tokens as literal collection values before generic macro expansion. Regression `ip_collection_message_macros_read_the_selected_collection_after_expirevar` covers both original semantics. Rust tests: `cargo test -p modsec --lib` (364 passed).

## Scope and limitation

This closes the keyed-IP macro readback failure for the reproduced ordinary message path. The native expiry-zero case is also retained in the regression. This evidence does not validate every IP selector context or the separate T-3254 same-transaction zero-expiry readback observation.
