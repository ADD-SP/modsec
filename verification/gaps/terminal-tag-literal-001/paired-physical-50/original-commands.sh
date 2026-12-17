# Supplied kon-modsec:swarm-v2. Restore sources/fixtures under /tmp/p2083.
git worktree add --detach /tmp/p2083/product ea9fb6f581bc4ae31369dece9f8c677061d39642
git worktree add --detach /tmp/p2083/prior 918088f8155815271e8245f2bfa8baea46caadc1
python /tmp/p2083/materialize.py
sha256sum /tmp/p2083/fixtures/* > /tmp/p2083/fixtures-before.sha256
g++ -std=c++17 /tmp/p2083/probe.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/p2083/native > /tmp/p2083/native-build.log 2>&1
/tmp/p2083/native /tmp/p2083/manifest > /tmp/p2083/native.raw 2>/tmp/p2083/native.err
for version in product prior; do
 cp /tmp/p2083/probe.rs /tmp/p2083/$version/crates/modsec/examples/p2083.rs
 (cd /tmp/p2083/$version && git rev-parse HEAD > /tmp/p2083/$version-sha && RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example p2083 -- /tmp/p2083/manifest > /tmp/p2083/$version.raw 2>/tmp/p2083/$version-build-run.log)
done
# Executed product was /workspace in scratch; corresponding output named rust.raw.
cp /tmp/p2083/product.raw /tmp/p2083/rust.raw
sha256sum -c /tmp/p2083/fixtures-before.sha256
python /tmp/p2083/check.py
cd /tmp/p2083/product
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/p2083-clean-target cargo build --locked -p modsec --lib
cargo test --locked -p modsec --test rule_origin
cargo test --locked -p modsec --test phase1 three_independent_transactions

