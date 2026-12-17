# T-2244: ordinary query name-pattern spelling

This first-stage change aligns slash-delimited `ARGS_GET` and `ARGS_GET_NAMES`
name patterns with native v3.0.17's caseless query-name matching. It does not
change literal selector matching, values, or configured selector metadata.
PCRE inline overrides such as `(?-i)` remain active. Candidate names and values
are retained byte-for-byte. The numeric `&ARGS_GET:/pattern/` path uses the
same compiled selector and retains duplicate occurrences.

## Evidence and scope

The original public #1070 counterexample (discussion #7799699638) was
reproduced by the participating Designer against base
`abf35202bc2eca5561250d2e1a66e056caae4e34`: for the original `Crate_64`
query, native selected the value and its later witness reported count 1; Rust
selected none and reported count 0. The Designer then measured the exact
production checkpoint `877c71b7df17bc7d7e4254c94670c0f56417d925` with the same
source-built clients and archived fixtures. The AFTER matched the native
original selection, value/witness and numeric count. Its 105 paired
transactions across 10 configurations had 63 exact ordered observation
equalities (BEFORE: 59/105). Altered lower/mixed/upper prefix cases had 12/12
limited non-selected-name equalities each. Full-stream residuals remain,
including selected-name metadata differences (native selected key versus
Rust configured regex). Literal/public controls were unchanged. These numbers
are not a general conformance claim.

The BEFORE raw/source archive is
[`verification/gaps/evidence/T-2244-before.tar.gz`](verification/gaps/evidence/T-2244-before.tar.gz),
SHA-256 `82f0e0bfac049537072e84f4342c7d00c39bed21ebe9e7257cf79e145cb28183`.
It contains the source-built clients, exact fixtures, raw ordered stdout and
stderr, normalized observations, summary and commands. Its report records
installed unmodified v3.0.17, exact public comment provenance and scope.
The Designer reported a combined BEFORE/AFTER archive and report, but those
artifact IDs were not accessible to this author at write time; thus the raw
AFTER archive is not yet included here. Original physical inode continuity
across the resumed turn is not claimed: fixtures were restored byte-for-byte
from the archive, input hashes verified, and both AFTER consumers shared the
restored files unchanged.

No response intervention, audit/error sink equivalence, unsupported pattern,
count `@rx`, ordering/merged-update behavior, or bare-name transformation is
claimed. The implementation uses the existing safe `crate::regex::Regex`
interface; no project-authored `unsafe`, FFI, or libmodsecurity use was added.

## Checks

At implementation checkpoint `877c71b7df17bc7d7e4254c94670c0f56417d925`:

* `cargo test -p modsec --lib target_list::tests::query_argument_name_regex_is_caseless_and_preserves_original_candidate` — passed.
* `cargo test -p modsec --lib` — 283 passed.
* `cargo test -p modsec --test request_count` — 28 passed at subsequent test checkpoint.
* `cargo clippy -p modsec --all-targets -- -D warnings` — passed.
* `cargo +nightly fmt --all -- --check` — passed after formatting.

The regression is in the existing `request_count` integration-test binary;
target selection and inline case override are additionally covered by the
existing library test module.
