# Ordinary PCRE status-variable evidence

Baseline: `fe6c832352647d388fe378bfca5f8def82a48df1` (also verified T-2695 checkout).
The public Rust load probe `rust-before.rs` rejects both native scalar names
(`rust-before.txt`). This is a missing capability, not an error-forcing case.

Native reproduction from repository root:

```sh
c++ verification/gaps/evidence/pcre-status/native.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/pcre-status-native
/tmp/pcre-status-native
cargo test -p modsec --test label_semantics pcre_status --locked
```

`native.cc` emits the exact `default.conf` and `explicit.conf` consumed by the
permanent public Rust API regression. Six transactions reuse two rulesets:
`/pear`, `/fig`, `/pear`, default and explicit ordinary limit configuration.
Both markers are present scalars `0`, counts are `1`, and macros are `v0z`
before/after ordinary plain regex matches/misses in phases 1 and 2. Empty-value
rules do not match. Native phase returns are `1`; Rust phases return successful
`Outcome::Continue`. The `hit` TX marker distinguishes match from miss.
No log or audit destination is configured; all rules specify `nolog`.
No network, complex expressions, forced errors, instrumentation or stress.

Reference provenance: archive SHA256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`pkg-config --modversion modsecurity libpcre2-8`: `3.0.17`, `10.46`;
runtime identity: `ModSecurity v3.0.17 (Linux)`.
`src/transaction.cc`, `src/operators/rx.cc`, and both status-variable headers
were byte-compared with the archive and are identical. Source confirms both
markers initialize to `0`. Reference optional components are recorded in the
adjacent `../pcre-limit-dynamic/provenance.txt`; none is invoked by this fixture.

The implementation stores independent transaction markers and propagates them
through rule variable contexts and macro expansion. Ordinary success and miss
leave them unchanged. User-writable TX members are not the builtin scalars.
Error-path classification/logging and behavior after real backend errors remain
open; runtime errors still propagate as structured errors. No claim about
error parity or complete PCRE compatibility. Independent confirmation pending.
