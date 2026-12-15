# T-1323: phase-two request-body-length observations / T-1323：阶段二请求体长度观测

**Scope / 范围.** Synthetic local POST transactions only; no external traffic, bundled scripts/executables, malformed inputs, policy limits, JSON, response MIME, or stress. The single physical `rules.conf` is loaded by native v3.0.17 and by the Rust regression (`include_str!`). It enables request-body access and directly denies on decimal zero (461) or five (462); a missing-header collection-member control is separately exercised in Rust because the scalar rule intentionally terminates on a positive marker.

**Reproduction / 复现.** Environment: installed unmodified public ModSecurity `pkg-config modsecurity` reports 3.0.17; C++17 compiler. From repository root:

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T1323/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1323-native
/tmp/t1323-native verification/gaps/evidence/T1323/rules.conf
cargo test -p modsec --test body_length_t1323 --locked
```

The native client creates a fresh transaction per case, processes connection, URI and headers, optionally appends zero or five bytes, then explicitly processes request body. Raw output is `native.raw`. Rust test uses fresh transactions and the identical physical rule file. Both engines report phase two continuation from headers and the direct marker for body processing: omitted body and explicitly empty body match decimal zero (461); `apple` matches decimal five (462). The missing collection member does not match `@eq 0` in Rust and continues. This establishes no discrepancy in this scoped selection behavior; no production change is indicated.

**Limitations / 局限.** Observations cover only public phase outcomes/intervention and Rust's missing-member control for these exact rules and inputs. The native client does not independently exercise the missing-member control, and no claims are made about other phases, host-visible scalar byte representation, or general compatibility. Prior separate native evidence records phase-one behavior; it is not substituted for this phase-two measurement.
