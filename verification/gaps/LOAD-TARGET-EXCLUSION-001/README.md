# T-2816 source and raw evidence

Initial baseline: be2847dcc4b1294b7461e124f4f28122ef41f6be. Metadata-only implementation checkpoint: 55b6d0cedcb2187df6c82c7c4c7eab86e9f25c5c. Primary ById implementation checkpoint: ddd99e745c6f7f3e346aac02dc1bf08a1d2800cd. Subsequent changes add the retained finite family regression and restrict global regex evaluation to actually selected candidates.

Initial commands (repository cwd):
~~~sh
sha256sum /opt/modsecurity-v3.0.17.tar.gz
pkg-config --modversion modsecurity
c++ verification/gaps/LOAD-TARGET-EXCLUSION-001/native.cpp -o /tmp/t2816-native $(pkg-config --cflags --libs modsecurity)
~~~
Initial native.raw and rust-before.raw preserve the 18-case initial matrix. Native malformed-pattern cases ended with SIGSEGV; do not count their empty stdout as accepted or rejected. Those cases are retained as failed observations, not re-executed in the final family matrix.

Finite valid-family matrix (same source/inputs for both engines):
~~~sh
c++ verification/gaps/LOAD-TARGET-EXCLUSION-001/native-families.cpp -o /tmp/t2816-native-families $(pkg-config --cflags --libs modsecurity)
for f in verification/gaps/LOAD-TARGET-EXCLUSION-001/families/*.conf; do
  echo "CASE $f"; /tmp/t2816-native-families "$f"; echo "exit=$?"
done > /tmp/native-families.raw 2> /tmp/native-families.stderr
cp verification/gaps/LOAD-TARGET-EXCLUSION-001/rust-families.rs crates/modsec/examples/t2816.rs
cargo run -p modsec --example t2816 --locked -- verification/gaps/LOAD-TARGET-EXCLUSION-001/families/*.conf > /tmp/rust-families.raw
rm crates/modsec/examples/t2816.rs
~~~
This temporary public-API evidence program is not a production verification tool or a newly maintained CLI. It is retained verbatim for reproduction.

Original upstream target-update slice, five unchanged inert cases:
~~~sh
mkdir -p /tmp/t2816-original
cp /opt/modsecurity-3.0.17/test/test-cases/regression/config-update-target-by-id.json /tmp/t2816-original/
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py /tmp/t2816-original --execute-file config-update-target-by-id.json --rust target/debug/modsec-reference-regression-replay --output /tmp/t2816-original-results
~~~

Required affected checks (each recorded separately, no workspace test duplication):
~~~sh
cargo build -p modsec --locked
cargo test -p modsec --lib --test target_update --test phase1 --test request_fields --test request_count --locked
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
~~~

Initial local development errors were a missing newly declared module before its file existed, incorrect public Request constructor argument types, and referring to the old request_variable_rules test binary after it had been grouped under request_count. These were corrected; none is reported as a passed check. The first attempted family assertion assumed phase-4 readback execution with response-body access off; native raw output showed that assumption wrong too. Final own synthetic follower uses phase 3, retaining the same target inputs and substantive readback assertions.

## Final implementation evidence

Checks ran on 3c0d84b6da0fa676201005aebf03261c4d1f197d. Final native-families.raw, native-families.stderr and rust-families.raw replace the initial family run, retaining the corrected phase-3 follower. All 69 finite valid configurations loaded on both engines; message-ID sequences agree for 138 fresh transactions. Stage calls completed successfully in these observations. Native stderr and Rust readback/message details remain raw, not asserted byte-identical. These observations do not cover all logs, selectors or directive combinations.

Job job-0000000000004866 passed the three affected regression targets (122 + 156 + 185 tests; one pre-existing ignored extension test), the three_transactions example (GET Continue / POST 403 / GET Continue), all-target affected Clippy with -D warnings, and the reference-replay build. Artifact b9a5ad5b-8f53-4555-93b6-d21c51bc7090 retains exact commands, stdout/stderr, versions and source manifests. The unchanged upstream five-case JSON was inventoried by paired.py but **all five were held outside that tool's inert subset**: zero paired attempts. Its successful exit is not execution or parity evidence. The retained minimized original and finite public-API matrix supply execution evidence instead; full upstream execution remains outstanding.

Earlier focused tests passed 329 library + 139 target_update + 123 phase1 + 171 request_fields tests (artifact dabf3334-73f8-4e8b-858d-41e0cd8e50ae). A clean=true scratch checkout with inherited Cargo settings passed cargo build -p modsec --locked on the same implementation (artifact 97c5ac84-8d12-4a37-b630-01d67a0af6d2). Nightly formatting passed separately (artifact e004fe02-6492-4865-a0ff-d54868126e5f). The final commit after this implementation changes raw evidence/documentation only; those code results are reused, not rerun as workspace tests.

Current main was refreshed as 555bbe01d3969ea4c4f3a624aa8cc1267e7765bf before publication; the implementation branch remains based on be2847dcc4b1294b7461e124f4f28122ef41f6be. No claim of testing current integrated main is made.
