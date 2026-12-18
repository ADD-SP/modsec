# T2681-QUERY-TX-APPEND-001

Category: missing functionality. Status: confirmed; implementation and independent confirmation pending.
Discovery revision: `194a6a9220123d562d50b0b95897dc3f5bf896ce` (also the mounted T-2678 baseline).

Fresh public-API clients and shared benign fixtures in this directory demonstrate that
v3.0.17 accepts an ordinary ByMsg `TX:LeAf` addition to `ARGS_GET:tree`, whereas Rust
rejects at loading. Native emits `TX:LeAf|maple|ARGS_GET:tree|cedar` and TX-backed
readback `maple|2|TX:LeAf|maple|ARGS_GET:tree|cedar`. Rust's error and native output
are retained in `rust-before.txt` and `native-first.txt`. This is author evidence,
not independent confirmation. Scope is local synthetic plant labels and TX assignments.

The Rust client is `crates/modsec/examples/query_tx_append.rs`. Reproduce:

```
c++ -std=c++17 verification/gaps/T2681-query-tx-append/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2681-native
/tmp/t2681-native verification/gaps/T2681-query-tx-append/updated.conf '/plants?tree=cedar'
cargo run --locked -p modsec --example query_tx_append -- verification/gaps/T2681-query-tx-append/updated.conf '/plants?tree=cedar'
```

The initial native client compile lacked the public RuleMessage header; adding that
header fixed this client-only error before observations were collected.
