# Participating Designer scratch fix demonstration
Author-support evidence, NOT independent review. No PR or production-head claim.
Base verified in both /workspace and disposable clone /tmp/tag-design/src:
e2bebfdd5f6ede0314162d8c9d5afbe1aecbe869. Primary unchanged. No commits or PR writes.

## Design
The Include expansion builds a synthetic document from SourceLine.text joined by LF.
SourceLine.text deliberately excludes original CR terminators; thus the synthetic
terminal tag tail contains LF where the physical child has CRLF. Existing terminal
suffix restoration only restores EOF/ancestor endings, not this internal CR.
Patch reconstructs each non-placeholder physical record from its original source
span, including stripped CR bytes before the caller-supplied LF. Include marker
records remain empty. Empty physical lines can retain CR too. No grammar expansion,
no directive skipping and no fixture-specific handling. Existing generated grammar
still determines terminal-tag eligibility. Original source spans/origins unchanged.
Five expansion entry points use the same helper, including diagnostic/receipt APIs.
This shared framing affects expanded documents generally; broader acceptance remains
author/reviewer responsibility. No unsafe or dependency additions in this patch.

## Actual measured comparison
Uses exact preserved physical inputs from artifact
6e9bf46e-4bd8-45fa-be43-c83e735e7aca (copied byte-for-byte, not regenerated).
Manifest prefix adjusted to /tmp/tag-design/evidence/inputs only. BEFORE and native
raw records are reused from that evidence; native not redundantly remeasured.
AFTER compiled the same public Rust client against modified disposable source.
8 native-paired cases: all acceptance/message/tag-byte comparisons now equal.
CRLF Include native and scratch Rust both tag hex:
6e6563746172696e65220d0a706c756d0d0a.
LF/direct/closed controls unchanged. Both Rust-only ordered open cases still reject;
no assertion of native equivalence for ordered inputs. Memory Include now matches
file Include tags; additional regression checks canonical child origins, phase 1,
message and tag, LF/CRLF, open/closed, file/memory Include and direct child.
No byte normalization. Raw records, normalized JSON and exact compare assertions
retained. No instrumentation, interventions, traffic or safety tests.

## Checks (offline, default features, locked dependencies)
- Build/run: RUSTFLAGS='-D warnings' CARGO_NET_OFFLINE=true cargo run --locked -p modsec --example fruit1060 -- /tmp/tag-design/manifest; PASS.
- Tests: RUSTFLAGS='-D warnings' CARGO_NET_OFFLINE=true cargo test --locked -p modsec --test rule_origin --test memory_include; PASS, 25+9 tests including named new regression.
- Formatting: cargo +nightly fmt --all -- --check; PASS on final patch. Initial scratch-client/regression formatting failure fixed, formatting rerun. Successful unaffected tests not invalidated.
- Clippy, workspace tests and independent verification: NOT run/claimed.
Final patch includes formatting-only regression adjustment. Final source hashes retained.

## Reproduction
From clean disposable checkout at base above:
1. git apply physical-cr.patch
2. Copy before/rust.rs to crates/modsec/examples/fruit1060.rs.
3. Preserve before/inputs files; write manifest listing its four absolute directories
   in original manifest order (only root path changes).
4. Run build/run and tests above with that manifest path. Capture output as after/rust.raw.
5. Native raw already retained; to independently reproduce native, compile before/native.cpp
   with c++ -std=c++17 $(pkg-config --cflags --libs modsecurity), run on SAME manifest.
6. python3 after/compare.py with native.raw and rust.raw beside it.
Base/source/patch hashes, Cargo.lock, versions and original client reproduction
commands retained. No executables, caches, full environment or repository exports.
