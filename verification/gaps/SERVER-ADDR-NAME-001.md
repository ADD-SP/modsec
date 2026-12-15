# SERVER_ADDR / SERVER_NAME independence

- **Origin / attribution:** suspected accessor collision reported in public PR #273 comment [7720017343](https://github.com/ADD-SP/modsec/pull/273#issuecomment-7720017343). Follow-up is PR #281. The initial report raised a native accessor limitation; no historical raw harness proving a harness typo was recovered, so this record does not claim one.
- **Classification / status:** suspected compatibility difference investigated; no Rust collision reproduced. Bounded native controls below show independent values in the tested v3.0.17 transaction path. This is evidence for the measured cases, not a universal equivalence claim.
- **Root cause / correction:** request `server_addr` is the configured connection address while `SERVER_NAME` is derived from the Host header. Inspection of Rust `fields.rs` and `variables.rs` found no alias: Transaction delegates `server_addr` to Request and the name variable resolves separately. No production change was appropriate. Added a discriminating Rust regression to preserve this behavior and keep missing/fresh transaction controls.
- **Rust regression:** `crates/modsec/tests/server_name.rs` (`cargo test --workspace --locked --test server_name`). Uses configured `192.0.2.20`, synthetic `Host: example.invalid:8080`, public Request/Transaction accessors and separate rule selectors. Checks address remains unchanged and name strips the port; existing absent Host and fresh Request regression is `absent_server_name_does_not_match_or_affect_next_transaction`.

## Native v3.0.17 controls (author-side evidence)

Probe used installed, unmodified ModSecurity v3.0.17 (pkg-config version 3.0.17; source archive checksum per Appendix A), public C++ transaction methods and public text-log callback only. No instrumentation, internal reads, networking, or hostname lookup. One seven-rule ruleset was reused across four fresh transactions: Host `alpha.example.invalid:8080`, `beta.example.invalid:8080`, absent Host, fresh alpha. Each used server `192.0.2.20:8080`, client `192.0.2.10:12345`, GET `/metadata`. Distinct `phase:1,pass,log,t:none` rules ensured readbacks did not preempt each other.

| Case | SERVER_ADDR selector | SERVER_NAME selector |
|---|---|---|
| alpha | `@streq 192.0.2.20` matched | `@streq alpha.example.invalid` matched |
| beta | `@streq 192.0.2.20` matched | `@streq beta.example.invalid` matched |
| absent Host | `@streq 192.0.2.20` matched | `@rx ^$` matched |
| fresh alpha | same as alpha | same as alpha |

Negative SERVER_ADDR comparisons against either synthetic name did not match. All connection/URI/header/header-phase calls returned 1; assertions passed on expected rule IDs and phase results. `&SERVER_NAME @eq 0` did not match absent Host; empty value was observed with `@rx ^$`, so collection count is not conflated with empty value. An initial empty `@streq` rule was rejected by the loader; successful probe used `@rx ^$`.

**Reproduction evidence:** immutable artifact `33db483a-a9ec-4d9e-960b-1405717dfa99` (`pr281-native-server-label-controls.tar.gz`, SHA-256 `c611719b415dd42ec5107b6716f0127f20f7e7b92a2e21a4c8352bc84f1146e1`) contains probe source, rules, raw output, assertions, environment/linkage details and `reproduce.sh`. Extract and run `sh server-label-evidence/reproduce.sh`; core build/run is `c++ -std=c++17 probe.cc $(pkg-config --cflags --libs modsecurity) -o probe; ./probe > output.txt`.

**Limits:** native evidence is author-side, not independent review or a full Rust/native comparison. It establishes observed separation only for these synthetic metadata cases. It does not establish a historical harness typo because the original raw harness is unavailable. No external targets or live traffic were used.
