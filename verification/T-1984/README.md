# T-1984 scoped comparison record

This offline, inert pass/log comparison uses the same 360-byte rule source in a source-built Rust client and source-built C++ client against the installed unmodified ModSecurity v3.0.17. Both run `/fruit` with GET then POST. The rules set local TX values `fruit_apple=apple`, `fruit_pear=pear`, `fruit_request=GET`; an anchored `TX:/^fruit_/` selector compares each candidate to `%{REQUEST_METHOD}` and logs the selected name on a match. No intervention or external traffic is used.

Reproduce from repository root (the Cargo project shown below links this checkout):

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra -Werror verification/T-1984/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1984
/tmp/t1984
mkdir -p /tmp/t1984-client/src
cp verification/T-1984/client.rs /tmp/t1984-client/src/main.rs
cat > /tmp/t1984-client/Cargo.toml <<'TOML'
[package]
name="t1984-client"
version="0.1.0"
edition="2024"
[dependencies]
modsec={path="/workspace/crates/modsec"}
TOML
cargo generate-lockfile --manifest-path /tmp/t1984-client/Cargo.toml --offline
cargo run --manifest-path /tmp/t1984-client/Cargo.toml --locked --offline
```

Reference version: `pkg-config --modversion modsecurity` -> `3.0.17`; runtime `whoAmI()` -> `ModSecurity v3.0.17 (Linux)`. Native output and Rust build/run output are retained in `native.raw` and `rust.raw`; `environment.txt` records version and client-source digests.

## Results and limits

For GET, native emits one public log witness for rule 198402 and reports selected variable `TX:fruit_request`, value `GET`; POST emits no message. Rust likewise logs rule 198402 on GET and retains `TX.hit = TX:fruit_request` for later TX readback; POST logs no witness and has no hit key. Both transactions return without intervention. Native's log-callback warning is present in raw output and does not prevent the witness. No genuine discrepancy was observed; no §5.5 difference is registered.

This establishes compatibility only for this literal rule and the two methods tested. Native public output here does not expose TX key readback, so Rust `tx_get` observations are pure Rust API evidence, not cross-implementation compatibility evidence. Absent-versus-empty and invalid-selector/operand behavior remain permanent Rust tests only; this C++ client cannot expose corresponding results for comparison. No instrumentation or broader feature claim is made.
