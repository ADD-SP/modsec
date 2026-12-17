# T2314 participating Designer BEFORE evidence

Author/design evidence, not independent verification, review, safety work or acceptance.
Actual task workspace.base and detached disposable execution checkout HEAD:
`c41bda30222d195c86e58476e6587fd3bf2c23b8`.
No production edits, commits or instrumentation. Original installed native reference, not rebuilt or independently byte-certified; release tarball checksum and installed library checksum recorded.

## Public source and reconstruction
Full discussions #1094 (10 items) and #1097 (8 items) were read through next_offset=null. Complete cited public bodies #7802997096 and #7802315262 are preserved in public/, hashed in SHA256SUMS, exactly sourced from public discussion bodies (plus a final newline). The bounded scalar TX + header limitation is prose only: neither specifies complete header-counterexample bytes. Thus the eight configurations here reconstruct the stated limitation, not historical exact inputs. #1094's fenced order-minimal.conf is an ARGS_GET case-distinct ordering issue explicitly outside this assignment and is not claimed reproduced. No unavailable historical artifacts are substituted.

## Measured BEFORE
Eight shared physical rule files and one shared physical ordered TSV were read by both newly compiled clients; before/after hashes and device/inode receipts retained. Native accepts all 8; Rust accepts 4 (no update and nonmatching message-selector controls), rejects the 4 exact-selector bare/quoted configurations with typed Unsupported: scalar TX message updates support one positive named argument selector. Rust executes no rejected-rule transactions. The 4 accepted pairs have 220 equal ordered phase snapshots; load rejections are NOT transaction passes. See summary.json for exact assertion count and results; assertions characterize behavior, not blanket compatibility passes.

Native observed ordinary scalar retention/action replay: pear seed + matching X-Fruit yields count2 and trace start/TX:kernel/REQUEST_HEADERS:X-Fruit. Plum seed + matching header yields count1 and header-only trace. Neither gives count0/start/none. Two equal matching headers give counts3/2 and repeated header trace; hit/miss and miss/hit both give counts2/1. Lowercase and uppercase actual field labels match case-insensitively and are retained in metadata with their actual spelling. Missing field, unrelated X-Orchard, empty value and final fresh missing transaction do not add matches. Native retains one updated-rule message using final successful context while actions count every success. Later count predicate, TX saved-value predicate/action and phase2 readback discriminate observable state, not merely phase completion. Nonmatching pomelo selector does not update Pomelo on either.

Inputs are fixed finite synthetic fruit labels, GET /orchard, Host localhost, HTTP/1.1, loopback metadata, no request/response body, response200 HTTP/1.1. Native processURI receives uri,method,version=1.1 in that order; Rust public Request uses protocol HTTP/1.1. Native and Rust raw setup/phase returns are distinct and retained; normalized comparison only compares actual ordered rule IDs/message/logdata after each phase. No timestamps/addresses/transaction IDs appear in compared fields, so no nondeterministic normalization is performed. Native m_rulesMessages and Rust messages() only, with lossless hex in raw output decoded in normalized.json. No intervention calls or inferred HTTP outcome.

## Reproduce
In local clean disposable checkout at the endpoint above:
```
g++ -std=c++17 src/native.cpp $(pkg-config --cflags --libs modsecurity) -o native
bash run.sh CHECKOUT_AT_EXACT_SHA NEW_OUTPUT_DIRECTORY
python3 compare.py NEW_OUTPUT_DIRECTORY
```
run.sh copies the preserved Rust example source into the disposable checkout only and uses cargo build --locked -p modsec --example t2314_pair. Both clients read the same physical files in this directory. For later exact-head Rust AFTER, preserve this directory and use NATIVE=no; compare.py intentionally reuses native BEFORE records. For a new full reproduction unset NATIVE. No archive executable is needed or included.

Separate checks: native source build passed; locked Rust example source build passed (dependency/cache reuse allowed); fixture hash invariance passed; compare assertions passed. No crate/unit/workspace regression, Clippy, formatting, coverage, official/CRS or random suite executed here; author owns product tests. preliminary/ records first successful compilation/execution before adding explicit matching Rust connection/protocol metadata; final before/ alone is the reported paired measurement.

Limitations: finite phase1 scalar-TX/single literal header additions only. No ByTag, RESOURCE, POST, case-distinct query ordering, patterns, exclusions, chain/capture/multiMatch, persistent collections, concurrency, audit/error-sink equality, intervention outcome, production libmodsecurity, network traffic, credentials, corpus or security testing. Full host-visible TX collection is not compared; counts/path/saved/later effects are exposed through later public rules. No direct/indirect unsafe determination or safety claim from this evidence. Preserve files at /tmp/t2314-pair across turns for exact physical-input AFTER continuity.
