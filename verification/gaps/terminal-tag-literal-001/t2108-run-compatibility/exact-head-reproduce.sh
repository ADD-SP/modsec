set -eu
tar xzf /tmp/prior.tar.gz -C /tmp
test "$(git -C /workspace rev-parse HEAD)" = bd24085431bfaef45df43c6c8c6b51a2204a804f
git clone --no-hardlinks /workspace /tmp/t2108-production >/tmp/clone.log 2>&1
git -C /tmp/t2108-production checkout --detach bd24085431bfaef45df43c6c8c6b51a2204a804f >>/tmp/clone.log 2>&1
cp /tmp/t2108-evidence/probe.rs /tmp/t2108-production/crates/modsec/examples/t2108_measure.rs
mv /tmp/t2108-evidence/after /tmp/t2108-evidence/measured-9cfa
bash /tmp/t2108-evidence/run.sh /tmp/t2108-production /tmp/t2108-evidence/after
D=/tmp/t2108-evidence/after
"$D/native" /tmp/t2108-design-evidence/manifest > "$D/public-native.raw" 2> "$D/public-native.err"
"$D/clean-target/debug/examples/t2108_measure" /tmp/t2108-design-evidence/manifest > "$D/public-rust.raw" 2> "$D/public-rust.err"
"$D/clean-target/debug/examples/t2108_measure" /tmp/t2108-design-evidence/manifest file > "$D/public-rust-file.raw" 2> "$D/public-rust-file.err"
cp /tmp/t2108-production/Cargo.lock "$D/Cargo.lock"
python3 /tmp/t2108-evidence/compare.py before measured-9cfa after > /tmp/t2108-evidence/latest-summary.log
python3 /tmp/t2108-evidence/summarize2108.py >> /tmp/t2108-evidence/latest-summary.log
{ rustc --version; cargo --version; g++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; uname -sm; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > "$D/versions.txt"
cp /tmp/clone.log "$D/clone.log"
cp /tmp/measure.sh /tmp/t2108-evidence/exact-head-reproduce.sh
rm -rf "$D/clean-target" "$D/native"
tar czf /tmp/exact.tar.gz -C /tmp t2108-evidence t2108-design-evidence
cat /tmp/t2108-evidence/latest-summary.log
