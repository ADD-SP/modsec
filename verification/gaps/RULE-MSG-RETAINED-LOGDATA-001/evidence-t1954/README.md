# T-1954 paired scalar admission replay

Fixture `unknown.conf` is one physical file read by both consumers. The native run uses installed, unmodified ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` => 3.0.17); Rust is built from the source checkout. Run in the supplied isolated image:

```sh
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1954/native
/tmp/t1954/native /tmp/t1954/unknown.conf
cargo run --locked -p modsec --example t1954_probe
```

The temporary Rust example is the exact `rust-probe.rs` source copied into `crates/modsec/examples/t1954_probe.rs`; it is intentionally not retained as a production executable. Both read `/tmp/t1954/unknown.conf`. Raw ordered outputs: native `LOAD -1` / `Expecting a variable` at line 2; Rust `LOAD error line 2: unknown retained-text macro family`. No transaction was run because both reject at load. No request or security scenario is included.

Pre-fix paired observation: public PR #961 comment 7781174474, SHA `9c8067ff0b98ce55ded591492c4c99766b9d3259`, reports exact same minimal fixture structure (different rule ID) at integrated product SHA `686638a81be751efbedb766ff3739096d31a6887`: native load error, Rust load success followed by `State(InvalidMacro("QUINCE_UNDEFINED"))` on headers. This post-fix replay confirms stage alignment, not broader behavior equivalence.
