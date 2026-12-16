# RESPONSE_HEADERS_NAMES regex count: default caseless names

- **Category/status:** semantic difference; implementation fix in PR #976; exact-head paired participant measurement agrees
  within the recorded ordinary fixture; broader compatibility and independent
  confirmation remain open.
- **Discovery:** post-#968 integrated source `e7d9167eed31c5f5a5ebca3d1a9c51c901f313f7`;
  public #968 comment 7781927531.
- **Fix under test:** PR #976 head
  `e4be1b5857479c66be7547bc3bca6713af81cdf4`. Earlier post-fix evidence was
  measured from `ae5404fc8fbb9b64ea1d9ca6ea276beec3bc49f5`, which is not source-equivalent
  to this PR head and is superseded. Fresh clients were rebuilt and run against the
  exact PR head. The source-only evidence is artifact
  `e55974ea-87ce-4518-abb3-86d47d6d0cbb` (SHA-256
  `3432b15a767be105fcc630a0fedb235bde63fcbdecb28fbbbc580c3e299c961e`).
- **Rule/input:** the public comment's `ordinary.conf`, `ordinary.cases`, and
  `ordinary.keys` are retained unchanged in
  [`evidence/response-header-name-count-case-001.tar.gz`](evidence/response-header-name-count-case-001.tar.gz).
  The rule `&RESPONSE_HEADERS_NAMES:/^X-Lantern$/` probes a lowercase
  `x-lantern=amber`; ordered cases also include exact-case hit, anchored near-name
  miss, empty value, repeated occurrences (including an empty occurrence),
  absent, delayed attachment, and fresh transactions.
- **Observed before fix:** native v3.0.17 returned count 1 and Rust returned 0
  in five of 39 retained MSG/TX snapshots (lowercase phases 1/2/3 and
  lowercase-delayed phases 2/3). Other six-count controls agreed.
- **Paired result after fix:** **39/39 ordered snapshots agree** on exact head
  `e4be1b5857479c66be7547bc3bca6713af81cdf4`. Lowercase
  selector count is 1 on both; anchored near-name miss and absent are 0; empty
  present is 1; three repeated occurrences including the empty value count 3.
  Literal selectors, total counts, messages, subsequent TX readback, and
  attachment/fresh-transaction observations are included in the retained stream.
- **Reference/configuration:** installed unmodified ModSecurity v3.0.17,
  runtime `/usr/local/lib/libmodsecurity.so.3` SHA-256
  `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`;
  official source tarball SHA-256
  `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
  Rust/cargo 1.100.1; C++ 14.2.0; native compile uses
  `c++ -std=c++17 -Wall -Wextra` plus `pkg-config --cflags --libs modsecurity`.
  Product Cargo.lock SHA-256
  `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`.
- **Reproduction:** source-only archive `e55974ea-87ce-4518-abb3-86d47d6d0cbb` includes both public-API consumers,
  identical physical fixture files, client locks, raw stdout/stderr, ordered
  normalized observations, analysis, and command list. Restore it in the stated
  `kon-modsec:swarm-v2` environment, verify the consumer's product checkout
  revision, and run the listed native and `cargo run --locked` commands followed
  by `python3 analyze.py`. The observed paired suite commands exited 0; analyzer
  reports 39 snapshots, zero differences. Exact source/build details and hashes
  are in `versions.txt` in the archive. This report does not claim independent
  verification, general compatibility, or gap closure.
- **Separate regression checks at PR head:** `cargo test --locked -p modsec
  --test request_count` (24 passed); `cargo build --locked -p modsec` passed.
  These are Rust self-tests/build, not native comparison.
- **Impact/limits:** count selector matching now applies default caseless regex
  name behavior while preserving explicit inline PCRE flags and literal
  selectors. Does not address the separate `RESPONSE_HEADERS` value-predicate
  mismatch (tracked separately). No production unsafe code or native ordering
  helper call path was changed; the current-head impact inventory is an
  implementation assessment only, not §6.4 clearance. No external traffic,
  actual policies, scenarios, instrumentation, or unsafe probes.

- **§6.4 impact inventory (exact head e4):** the production delta changes only the
  safe `RESPONSE_HEADERS_NAMES` count-selection branch in `crates/modsec/src/evaluate.rs`,
  which delegates to safe `target_list::Compiled::select`. No project-authored
  `unsafe fn`/method, unsafe block, or unsafe impl is added or modified. The changed
  branch does not reach `variables::collection_indices` / its native ordering FFI
  block, detector FFI blocks, or change their inputs, invariants, lifetimes or
  concurrency. Thus no unsafe object is identified as affected by this scoped delta.
  This is impact analysis only, not §6.4 clearance for unrelated objects.
