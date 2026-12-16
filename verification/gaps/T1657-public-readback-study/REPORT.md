# T-1657 participating-design measurement (not independent signoff)

## Follow-up paired comparison (2026-12-16)

The author-side post-fix comparison, independent of this earlier participating
measurement but not independent signoff, is preserved in `paired-final/REPORT.md`
with raw logs, source clients, shared input/configuration, environment and commands.
It compares native v3.0.17 against both the exact required checkpoint and task
base, and after-fix engine SHA `d51ba29276193bb79e4a5955993bed7b2937893d`.
The report records the 54-case observations and their limitations. This does not
replace independent review or independent verification.

Subject: `5afd092228d45e5870e82b0a757746abb2679a0a` in `/workspace`.
Date: 2026-12-16 UTC. No repository edits, commits, PR writes, instrumentation,
network transactions, intervention calls, or production libmodsecurity dependency.
Only offline synthetic pass/log transactions. Native metadata retrieval is administrative
source/advisory review, not testing. These are fresh measurements for author agent-3946.

## Reproduction / provenance

Run `bash /path/to/archive/run.sh` with the exact subject checked out at `/workspace`.
The script builds the real engine with `cargo build -p modsec --locked`, compiles
standalone clients, and passes the **same physical** `shared.conf` and `inputs.tsv`
files to both clients. No re-rendered native/Rust variants. Hex-encoded input fields
retain ordinary whitespace, empty values, duplicates, and header-name spelling.
`make_inputs.py` is the complete deterministic input source. `shared-files.sha256`
identifies the exact files. The count-target load-boundary file is also identical
for both clients, and is separately retained because Rust explicitly rejects it.

`environment.txt` records exact revision/parent, Cargo.lock hash, archive and shared
library hashes, Rust/Cargo/compiler versions, linked libraries, environment,
pkg-config version/components, and license sources. Native reports public runtime
`ModSecurity v3.0.17 (Linux)`; pkg-config reports `3.0.17`; runtime linkage is
`/usr/local/lib/libmodsecurity.so.3`. Reference tarball SHA-256 matches Appendix A:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Reference source: official `owasp-modsecurity/ModSecurity` v3.0.17 archive installed
under `/opt/modsecurity-3.0.17`, Apache-2.0 LICENSE. Project Apache-2.0; dependency
sources remain those in unchanged Cargo.lock. Published advisory metadata was fetched
from the official repository API; IDs, affected ranges and source URLs (not exploit
contents) are in `advisory-metadata.json`. Known reference advisories are not a claim
of release safety. No new/updated dependencies; no release-age admission decision.
Neither cargo audit nor cargo deny was run or required.

## Separate checks / outcomes

- Engine build: `cargo build -p modsec --locked`, default dev configuration, exit 0.
  This build did not add RUSTFLAGS=-Dwarnings; do not relabel it as that configuration.
- Client builds: g++ C++17 via installed pkg-config; rustc edition 2024 `-D warnings`
  against the exact built modsec rlib; both Rust clients exit 0.
- Paired measurement: native and Rust executions exit 0 on shared.conf, native load
  return 15 and Rust load accepted; all native phase returns are 1 and all Rust
  phase results are `Ok(Continue)`. This is a result mapping, not identical host APIs.
- Host assertion executable: exit 0; normal, empty, typed-error, pointer-identity,
  selector-regression and nonstatic scoped-thread transfer assertions actually run.
- Deliberate count-target boundary: native accepts (load return 20), Rust exits 1
  with typed LoadError Unsupported / `unsupported count target` at line 7. This is
  an existing unsupported form, not an invented scalar count or selector expansion.
- No Cargo tests, Rustdoc tests, Clippy, formatting, safety verification or merge
  acceptance run claimed. Author retains these responsibilities. Early local client
  compilation issues (artifact search path, API spelling, then moving backing
  storage rather than references into a scoped thread) were corrected in client
  sources; final run.sh and logs describe the successful reproducible configuration.

## Host-only API observations

`host.rs` asserts, and `rust.stdout` snapshots:

- Before headers are attached: exact content-type and both response-header selectors
  return `Ok(None)`; readback executes no phase.
- After attaching an empty header array, unrelated headers only, or an empty
  Content-Type: content-type returns **one** keyless empty `Cow::Borrowed` value.
  Missing keys in existing header selectors return a present empty collection.
- Scalar value is the last case-insensitive Content-Type field, truncated before the
  first semicolon without trimming whitespace; header selectors preserve complete
  original bytes, original spelling, multiplicity and order. ASCII case-insensitive
  scalar spelling works; colon forms, count prefix, plural, leading space, and
  invalid trailing byte produce `TransactionReadError::UnsupportedSelector`.
- For nonempty tokens, `Cow::Borrowed` and pointer equality to the original nonstatic
  caller String are asserted; no value-byte copy occurs in those tested reads.
  This is not an allocation-free API claim: the result Vec and selector handling
  may allocate. Empty values do not establish a meaningful original-buffer pointer.
- A transaction borrowing local String storage and headers transfers by ownership to
  a scoped thread, runs phase 3, reads the same borrowed token, and checks typed
  late-attachment errors. Caller storage remains outside the scope. No unsafe test
  code or `'static` requirement. No native equivalent host readback API is claimed.

## Paired rule-level observations

Messages are emitted only by pass/log SecAction/SecRule rules. Each raw message line
records rule ID plus hex-encoded message and logdata; native public `m_rulesMessages`
and Rust `messages()` are read after phase 5. No internal instrumentation. Normalizing
only phase return representation and empty optional Rust strings, `compare.py`
compares ordered rule ID/message/logdata records case by case; raw outputs remain.
The outer case label is the transaction association (fresh transaction per input).
Audit sinks were not configured; error stderr is retained separately.

For normal late attachment, phase 1/2 scalar rules and macro output see empty.
Phases 3/5 agree on **every** late-attachment case: absent headers, attached-empty,
unrelated header, empty field, text/plain, text/pear, ordinary parameters, spaces,
tabs, leading semicolon, duplicate fields and trailing empty duplicate. The scalar
uses the final matching header, strips parameters, and retains token whitespace.
Empty inputs match `@rx ^$`; empty and absent cannot be distinguished by these
rule-level predicates/macros, unlike the Rust host attachment-state distinction.

Exact message-sequence equality holds in 10 of 14 shared cases; this is not complete
compatibility. The following differences are retained, not fixed or hidden:

| Case | Native observable | Rust observable | Proposed evidence tracking |
|---|---|---|---|
| spaces / tab | No phase-4 fruit-p4 message | Extra phase-4 message containing the unchanged padded token | Phase-4 MIME selection, separate from scalar whitespace projection; compare existing RESPONSE-MIME-CONFIG-CASE-001 scope before assigning a stable gap |
| duplicate-empty | Phase 3/5 scalar empty; no phase-4 messages | Phase 3/5 scalar empty; extra fruit-p4 and fruit-empty-p4 messages | Candidate duplicate/MIME selection discrepancy, do not conflate with scalar last-wins |
| early-pear | Header supplied before phase 1 visible to phase 1/2 predicates and macros | Host readback sees pear, but rule phase 1/2 sees empty | Existing Rust phase projection differs; preserve phase behavior in this readback task |
| count-target.conf | Accepts; count-one marker present even for absent/empty case in executed phases | Rejects load: unsupported count target | Explicit unsupported load boundary; do not guess or broaden counts |

`comparison.txt` gives every case and exact differing records. Main input case names
and raw sources preserve stable counterexamples for §5.5; author should incorporate
applicable gaps or existing-gap links rather than claiming all paired outcomes match.
No repository gap file was edited under this measurement-only assignment. Readback
change is host-only in the inspected subject diff; no actual new or changed FFI
call found in this study. This is not a per-object §6.4 assessment.

## Limits

Only 14 deterministic synthetic transactions plus one separate load-boundary ruleset;
not random verification, CRS testing, a proof of compatibility, independent acceptance,
or safety signoff. No native-host-readback equivalence, full logging parity, capture,
persistent collection, body-content, asynchronous integration or error-diagnostic
wording equivalence claim. All rule labels and values are innocuous fruit/pass/log.
No phase behavior or unrelated selectors should be changed to make this report agree.
