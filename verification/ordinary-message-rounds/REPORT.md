# T-2819: ordinary successful-round messages

## Design and scope

Initial main and branch: `be2847dcc4b1294b7461e124f4f28122ef41f6be`.
Implementation: `bcaa24a32d7b653c2aae837276f849723f90d6b9` and
`65783bb2cce68b2309b3354998fb9d71e1d38aa4`. Rapid iteration; no §2.2 switch or
completion claim. Independently reviewed public scope #1342/#1354/#1358 informed
selection, not compatibility expectations. Direct coordination with agent-6797
confirmed #1358 only owns action case admission and unchanged-adjacent header
round suppression, not message delivery. No audit serialization/index edits.

The evaluator already collects successful round contexts. Previously only
selected method/query/count paths entered the per-round commit loop. Header
multiMatch TX assignments replayed, but one message was expanded after all
assignments. Use that same loop for ordinary unchained non-disruptive multiMatch
contexts, so each record observes its own TX state and match. Keep previous
specialized round paths, chain behavior and disruptive dispatch intact. Preserve
per-round capture snapshots rather than reusing the first successful capture.
Literal single-key request headers traverse physical occurrences newest first;
transformations still traverse forward within each occurrence. Non-TX/full-match
actions retain their existing final dispatch slot. No operator is rerun to
manufacture a message, and no missing log/debug/audit stream is synthesized.

Bounded tested scope: ordinary request-header rounds, captures, duplicate
physical headers, revisit-after-change, empty/missing values, misses, final log
flags and malformed transformation loading. General successful-context commit
logic is shared, but this does not assert complete target-family equivalence.
Excludes complete chain/disruptive parity, persistent state tests, audit relevance
or byte serialization, debug/server log rendering, last-rule ordinary logging
outside this root cause, and action spelling/unchanged header rounds (#1358).
No external traffic, file-effect rules, instrumentation or official source edits.

## Preserved counterexample and original

`collection-tx.original.json` is the unchanged official v3.0.17 file, SHA256
`d45d7300cf4069cf3714e02d059399156a227ce590833e9e237f3444b5f5c58a`.
Its sixth case is the related public original identified in #1358. This branch
alone still rejects its lowercase action spelling; it is **not counted as newly
completed**. Original inputs/expectations remain unchanged. Rechecking the exact
original after #1358 integration remains necessary; this record is not closed.

`inputs/changed.conf` is an independent discriminating minimized inert case:
two `X-Fruit` headers (` APPLE `, ` PEAR `), unconditional match, `multiMatch`,
trim/lowercase, TX score increment, message and logdata macros. Load one ruleset,
reuse it over four fresh transactions GET/OPTIONS/OPTIONS/GET. Both public
programs use identical URI `/fruit`, HTTP/1.1, headers and rule text; run request
headers then request body. Native returns 1 at both phases, Rust Continue.

| Observed stream, each transaction | pristine v3.0.17 | Rust before | Rust after |
| --- | --- | --- | --- |
| ordinary retained/callback records | 6 | 1 | 6 |
| values | ` PEAR `, `PEAR`, `pear`, ` APPLE `, `APPLE`, `apple` | ` APPLE ` | native order |
| own TX.score in logdata | 1..6 | 6 | 1..6 |

Raw before/after are in `evidence/message-*-before.raw` and
`evidence/message-rust-after.raw`. Later complete raw run in
`evidence/{changed,captures,disabled,miss,revisit}-{native,rust}.raw` is bound to
`65783bb2cce68b2309b3354998fb9d71e1d38aa4` (environment records only the then
untracked capture script). Five fixtures × four fresh transactions = 20 actual
paired transactions, **not** random acceptance groups or original-suite counts.
Manual inspection compares actual callback and retained order, rule IDs, phases,
message text and supplied data; missing native data is its empty default string,
where Rust preserves None. No data field is synthesized to erase this API
representation difference. Legacy Rust messages are intentionally separate.

Controls: `miss` gives zero callbacks/retained entries; `revisit` gives eight;
`captures` gives six round-specific capture texts. `disabled` deliberately uses
final `nolog,noauditlog`: native still delivers/retains six early records (Rust
legacy messages remain empty). A first draft assertion expecting no records was
rejected by actual native observations, not retained as a false expectation.
The first capture regression failed with three identical initial capture values;
round snapshots fix that failure. Permanent tests also cover equal-valued and
empty physical candidates, missing headers, selected-round matching, malformed
transformation errors, observed/unobserved operation, callback occurrence and
transaction association, fresh transaction isolation and no phase-two replay.
No full debug/error/audit predicates are scored by these observation clients.

## Reproduction and environment

```
bash verification/ordinary-message-rounds/run.sh /tmp/T2819-pair
cargo test -p modsec --locked --test message_logging multimatch_round_messages
```

The script only captures raw observations; it is not a compatibility scorer or
random generator. Its native program uses public APIs and compiles with
`c++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)`.
Both programs and all rule files are committed. Replay command order and flags
are retained in `run.sh`; no native diagnostic interception/instrumentation.

Image Appendix A installation: runtime `ModSecurity v3.0.17 (Linux)`;
`pkg-config --modversion modsecurity` = 3.0.17, `/usr/local` include/link;
archive SHA256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
`evidence/native-components.raw` retains configured optional components (YAJL,
XML, PCRE2, GeoIP/MaxMind, SSDEEP; LMDB disabled). No claim to rerun official
self-tests or CRS suite here. Rustc/Cargo 1.100.1, GNU C++ 14.2.0, nightly rustfmt
1.12.0; complete metadata in `evidence/environment.raw`. Inherited Cargo config,
no RUSTFLAGS override, no target deletion or routine clean.

## Separate checks and limits

- Initial affected run on implementation before capture refinement: library
  329, chained_rules 122 (one pre-existing ignored), default_action_groups 63
  (two pre-existing ignored), message_logging 285, ordinary_macro_setvars 120
  passed. Not claimed as final post-capture regression evidence.
- Five final focused message regressions passed on 65783bb2.
- Uncached clean=true container, preheated_from null: apply exact binary diff
  from initial main to 65783bb2. `git write-tree` matched both trees exactly:
  `c4dd9c17eafa051f6bebaecab14849c193e323ec`.
  `cargo build -p modsec --locked --lib` passed, raw `evidence/clean-build.raw`.
  This is a fresh environment with exact source-tree identity, not a claim that
  the scratch container's base HEAD equals the patch's source commit.
- Separate all-target affected Clippy on same production code plus two Rustdoc
  lines: `cargo clippy -p modsec --locked --all-targets -- -D warnings` passed;
  `evidence/clippy.raw`. Final tests, doc tests, §2.1 example and nightly fmt
  are separately recorded in the PR/job; no duplicated workspace-wide test run.
- No final coverage threshold claim. Independent review/reverification and the
  dedicated Safety assessment remain required. Gap stays open.

## §6.2 complete direct/indirect dependency inventory

No manifest or Cargo.lock edits. Added/upgraded direct runtime, transitive,
build-time and development dependencies: **none in each category**. No new
source/license/advisory or 336-hour admission event. Existing installed pristine
libmodsecurity v3.0.17 is verification-only, not a production link/dependency.
Existing Rust dependency versions and FFI build configuration remain unchanged.

## §6.4 complete direct/indirect inventory

Direct added/modified unsafe functions/methods: none. Direct safe functions with
internal unsafe: none. Added/modified unsafe blocks or unsafe impls (including
Send/Sync): none. `modsec::evaluate::request_headers` and message/capture/state
operations are safe Rust; no safety contract, ABI, ownership/lifetime or threading
invariant changes. Public Rustdoc clarifies existing retained-message behavior;
no new API.

Conservatively indirectly affected project-authored objects:

- `modsec::detector::detect_sqli(&[u8]) -> Result<bool, DetectorError>`;
- `modsec::detector::detect_xss(&[u8]) -> Result<bool, DetectorError>`.

Their safe wrappers contain the unchanged C calls. Keyed request-header physical
candidate traversal changes call **order**, not values, count, slice lifetime,
ABI or contracts; per-round commit does not reevaluate the operator. Dedicated
Safety and second independent review requested through Driver, not waived.
Existing PCRE2 wrappers expose safe dependency interfaces; per-round capture
storage has no project-authored unsafe. `modsec::process_clock::process_cpu_seconds`
uses safe nix API and can run more often for message expansion; no project unsafe
object there. Project source, clock, audit sink/serialization unsafe objects,
manual Send/Sync implementations and their invariants are not changed by these
in-memory Vec/context commits. No foreign pointers stored in new state. This
inventory requires independent confirmation on the current full published head.
