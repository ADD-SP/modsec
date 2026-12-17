# T-2245 targeted checkpoint 45d173f868d6e38344b6f73e872f8376520072fa
Participating Designer author evidence, not independent. Requested incremental rerun only.
Clean local source clone at exact printed HEAD; source public clients rebuilt locally.
Four unchanged POST fixtures, 11 fresh transactions per config, per engine. No new cases.
Both ordinary fixtures now agree in all ordered normalized observations. Both capture
fixtures still differ transactions 0,1,3,10. See comparison45.json and after45/*.diff.
Tx5 (zero based single GUAVA) agrees in both public fixtures, including ordered messages.
Native normalized observations exactly match original BEFORE for all four rerun fixtures.
All input hashes match original BEFORE; shared restored physical files were unchanged
across each pair. Previous /tmp files disappeared again on turn turnover; exact combined
archive restored without running fixtures.py. Across-turn inode continuity is NOT claimed.
Both clients read the same physical files during this run. No product files edited.

## Reproduction
Restore this source-only archive at /tmp/t2245-pair; do not regenerate fixture files.
git clone --shared --no-checkout /workspace /tmp/t2245-pair/check45
git -C /tmp/t2245-pair/check45 checkout --detach 45d173f868d6e38344b6f73e872f8376520072fa
cp /tmp/t2245-pair/evidence/client.rs /tmp/t2245-pair/check45/crates/modsec/examples/t2245_pair.rs
cargo build --locked -p modsec --example t2245_pair --manifest-path /tmp/t2245-pair/check45/Cargo.toml
mkdir -p /tmp/t2245-pair/bin
c++ -std=c++17 /tmp/t2245-pair/evidence/native.cpp -o /tmp/t2245-pair/bin/native $(pkg-config --cflags --libs modsecurity)
python /tmp/t2245-pair/evidence/run_post.py after45 /tmp/t2245-pair/check45/target/debug/examples/t2245_pair

Build: Rust locked source build PASS (no -D warnings claim), C++ client build PASS.
Execution: 44 transactions per engine, all processes exit 0; loads accepted.
Behavior equality: two ordinary PASS, two capture FAIL; successful exits are not assertions.
No test suite, Clippy, formatting, coverage, Safety or dependency admission run/claim.
GET controls not rerun per request; retain prior endpoint results without claiming this SHA.
Versions limited to nonsensitive tool/compiler/library identifiers and checksums in versions45.txt.
Raw records, normalized ordered observations, commands and summary: after45/.
Normalization/boundaries and original endpoint provenance remain in README.md and AFTER.md.
No instrumentation, host state access, interventions, traffic or security work. Only ordinary
fixed synthetic fruit pass/log fixtures. Residual capture difference prevents compatibility
success claim. Scope is these inputs, not proof of general engine behavior.
