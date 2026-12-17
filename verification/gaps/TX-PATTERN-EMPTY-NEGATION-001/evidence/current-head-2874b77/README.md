# Exact-head author replay — 2026-12-17

This bounded local replay covers only the previously screened unchanged CRS v4.31.0 positive control: source `af4996c059bb1bdfc269f685b5c816d33027f242`, `REQUEST-920-PROTOCOL-ENFORCEMENT/920420.yaml`, ordinal 0 / ID 1 / stage 0. It is an inert ordinary POST form without actions/hooks; no other example in that file was examined or run. Input: `../fixed-native-rust/original-selected.yaml`, SHA-256 `be65366cbefa69fe3948c421faf558772bf5902b7f200a1a5c64cbcaad256a2f`. Trusted offline profile: `verification/crs_offline/fixed-startup-profile.conf`, 2165 bytes, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`.

Rust revision was exact task head `2874b77c4ce8d1c83b2474176d4e80dad94b9f88`; native was the unmodified installed ModSecurity v3.0.17 public API. The local public-API sequence was Rust first, then native; no network service was used.

Commands from `/workspace`:

```sh
cargo run --offline --quiet --manifest-path verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/after-main-integration/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native-current
/tmp/t2426-native-current
```

## Raw actuals

Rust: `connection=Ok(Continue)`, `request_headers=Ok(Continue)`, `request_body=Ok(Continue)`; form `test=value`, processor `URLENCODED`, processor error `false`; logging `Ok(Continue)`; retained message `920180`, transaction `1`, phase `1`; separate original criterion `expected_no_920420=true`; retained IDs `[920180]`.

Native: version `ModSecurity v3.0.17 (Linux)`, load count `854`; connection and URI accepted; request-headers callback associates message `920180` with transaction `ordinary-form`; no intervention after headers or body; body accepted; form `test=value`; logging accepted; retained message `920180`, transaction `ordinary-form`, phase `1`; separate original criterion `expected_no_920420=1`.

## Result and limits

The recorded public-API observations agree: both collect the form field, return successfully through body and logging phases, associate only the phase-1 `920180` message, have no intervention, and independently satisfy the unchanged original absence criterion. This author QA is limited to the listed channels and one authorized case; it is not complete harness equivalence or broad CRS compatibility. The `load=854` aggregate is not treated as transaction evidence. No rule, fixture, profile, threshold, or upstream test was changed.
