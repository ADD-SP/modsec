# Current-head author replay — 2026-12-17

This report covers only the previously screened unchanged CRS v4.31.0 positive control: source `af4996c059bb1bdfc269f685b5c816d33027f242`, `REQUEST-920-PROTOCOL-ENFORCEMENT/920420.yaml`, ordinal 0 / test ID 1 / stage 0. The screening is recorded in the prior evidence bundle; the case is an inert ordinary POST form without actions/hooks. No other example in that source file was examined or run. The reduced input is retained at `../fixed-native-rust/original-selected.yaml` (SHA-256 `be65366cbefa69fe3948c421faf558772bf5902b7f200a1a5c64cbcaad256a2f`). The exact trusted offline startup profile is `verification/crs_offline/fixed-startup-profile.conf`, 2165 bytes, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`.

**Rust product revision:** `30365462180eb40c2dcdbe8163ef06d20d2def67` (includes the evaluator fix from `14051dcc3602a9f15b8f1654625cd15ad5cc1ac4`). **Native:** unmodified installed ModSecurity public API v3.0.17; archive identity and native build basis are recorded in the prior evidence. `rustc 1.100.1`; `pkg-config --modversion modsecurity` returned `3.0.17`. Rust client and native client are the retained public-API clients in the neighboring `after-main-integration/` and `fixed-native-rust/` directories. Both use the same fixed loaded profile and the single recorded ordinary request. The sequence was Rust first, native second; all APIs were local in-memory calls with no network services.

Commands, from `/workspace`:

```sh
cargo run --offline --quiet --manifest-path verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/after-main-integration/Cargo.toml
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native-current
/tmp/t2426-native-current
```

## Raw actuals

Rust:

```text
connection=Ok(Continue)
request_headers=Ok(Continue)
request_body=Ok(Continue)
form=Some([OwnedArgument { name: Borrowed([116, 101, 115, 116]), value: Borrowed([118, 97, 108, 117, 101]) }]) processor=URLENCODED error=false
logging=Ok(Continue)
message id=920180 tx=1 phase=1 text=Some("POST without Content-Length and Transfer-Encoding headers")
expected_no_920420=true
retained_ids=[920180]
```

Native:

```text
version=ModSecurity v3.0.17 (Linux)
load=854
connection=1
uri=1
request_headers=callback id=920180 tx=ordinary-form phase=1 text=POST without Content-Length and Transfer-Encoding headers
1
intervention phase=request_headers present=0 status=0 disruptive=0
append=1
request_body=1
intervention phase=request_body present=0 status=0 disruptive=0
form=test=value
logging=1
message id=920180 phase=1 tx=ordinary-form text=POST without Content-Length and Transfer-Encoding headers
expected_no_920420=1
```

## Interpretation and boundaries

The public APIs agree in the recorded channels: both continue through applicable phases, collect the ordinary form value `test=value`, associate only phase-1 message 920180, report no intervention, and independently satisfy the unchanged original absence-of-920420 criterion. This is bounded author QA; it is not a full harness replay, proof of all logging semantics, or broad CRS compatibility claim. Compare the prior exact `a870cd4e0922a1864391c68ba4c1a124303fea0a` author replay (recorded by agent-5756) separately: that revision did reproduce a body-stage difference despite matching parsed form data and the original criterion. The present fix is for that general empty pattern-selected negated regex mechanism; the observed original request now continues. No policy, fixture, profile, threshold, or upstream test/rule was modified.
