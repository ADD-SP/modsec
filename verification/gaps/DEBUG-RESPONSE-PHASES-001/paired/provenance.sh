#!/bin/bash
set -eu
cd /tmp/t1666-response-study/evidence
{ date -u; printf 'BEFORE=805b512e242e260c2eeb25490431dccc6da6cac4\nAFTER=e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5\n'; rustc --version; cargo --version; g++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; uname -sm; env | grep -E '^(RUST|CARGO|CC=|CXX=|LD_LIBRARY_PATH)' | sort; ldd /tmp/t1666-response-study/native; grep -E "^(CURL|LIBXML|LMDB|PCRE2|SSDEEP|YAJL).*='" /opt/modsecurity-3.0.17/config.log; } > versions.txt
cp /tmp/t1666-response-study/before/Cargo.lock before.Cargo.lock
cp /tmp/t1666-response-study/after/Cargo.lock after.Cargo.lock
cmp before.Cargo.lock after.Cargo.lock
{ printf 'Offline advisory metadata only; no security tests, instrumentation or network.\nPublished release changelog references:\n'; head -150 /opt/modsecurity-3.0.17/CHANGES | grep -E 'v3.0.17|CVE'; printf '\nLicense/source metadata:\n'; head -12 /opt/modsecurity-3.0.17/LICENSE; sha256sum /opt/modsecurity-3.0.17/{CHANGES,LICENSE}; printf '\nNo dependency changes: before/after Cargo.lock byte-identical. Production Rust never linked to reference by this study.\nLimit: changelog metadata is not a current comprehensive advisory database audit; no dependency admission decision.\n'; } > advisory-source-check.txt
