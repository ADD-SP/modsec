# T1949 future phase-two default: bounded replay

This offline replay uses only a finite synthetic fruit label and ordinary `pass` rules. It has no intervention calls, live traffic, real policies, security scenarios, or instrumentation. The same physical `phase2.conf` is supplied to the unmodified installed ModSecurity 3.0.17 client and Rust consumers compiled before and after the fix.

## Input

`phase2.conf` is the minimized public counterexample from PR #949 comment 7780784199, using its public header-based rule and ID. Both clients submit three fresh transactions in order PUT, PATCH, PUT, using URI `/fruit/jabuticaba`, identical `Host: fruit.invalid` and `X-Fruit: Loquat` headers, and an empty body; they call request headers then body. `native.cpp` is the public evidence consumer from the repository's ordinary-log corpus with one synthetic `X-Fruit` header added; it is not linked into production. `rust.rs` is a separate public API consumer.

## Reproduction

From repository root:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 -Wall -Wextra -Werror verification/evidence/T1949-future-phase-two-log/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1949-native
/tmp/t1949-native verification/evidence/T1949-future-phase-two-log/phase2.conf > /tmp/t1949-native.raw
cp verification/evidence/T1949-future-phase-two-log/rust.rs crates/modsec/examples/t1949_replay.rs
cargo run --locked -p modsec --example t1949_replay -- verification/evidence/T1949-future-phase-two-log/phase2.conf
rm crates/modsec/examples/t1949_replay.rs
```

The Rust source was copied to a temporary crate example named `t1949_replay` for execution; its exact contents are retained as `rust.rs`. Before-fix source was checked out at the actual task base SHA `a54e417a8bd6d59fd3646cfc8f3c2df4668e626f`, and the same `rust.rs` and fixture were run with `cargo run --locked --manifest-path /tmp/t1949-before/Cargo.toml -p modsec --example t1949_replay -- /tmp/t1949/phase2.conf`. The recorded raw outputs preserve exact observations. Native `pkg-config --modversion modsecurity` reported `3.0.17`; `ModSecurity::whoAmI()` reported `ModSecurity v3.0.17 (Linux)`.

## Result

Native accepts the file and retains no messages at any phase. Before-fix Rust loads successfully and retains `(995112, "future quiet Loquat")` at request-body phase for each Loquat transaction. Fixed Rust loads successfully and retains no messages. Each endpoint returns Continue on the observed Rust request phases; the native return values are retained in its raw output. This is a focused effective-behavior observation, not broad compatibility evidence.

No post-fix independent review is claimed. This record supports the permanent regression and bounded §5.5 tracking; the gap remains open pending independent verification.
