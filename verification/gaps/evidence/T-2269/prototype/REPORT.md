# Participating Designer statement-framing prototype

Agent-5365, T-2269. Requested by Driver: investigate the existing failing
6649ec0baaa3dc4b4d69f9dd2753fb86c7f875df checkpoint, without primary edits,
repeated comparison matrix, unrelated suffix expansion or instrumentation.
This is author-support design and self-test evidence, NOT independent evidence.

## Endpoint and applicability

Disposable local clone: /tmp/t2269-prototype, detached exact
6649ec0baaa3dc4b4d69f9dd2753fb86c7f875df, cloned from /workspace. Task metadata
workspace.base is 08a954ffffbca112b11b8f9a093376cbdf48d0c5; this experiment is
explicitly the requested failing CHECKPOINT, not a new baseline comparison.
Primary /workspace stayed clean and at 6649ec0 throughout. No commits made.

Apply production.patch to that exact checkpoint. It changes only the existing
PEG statement terminal_tag_suffix production. Apply regressions.patch for the
source-map unit regression and two tests in existing shared rule_origin binary.
No production source-map or action parser changes are needed for this repair.
Do not replace whole files from this copy: the author may have newer edits.

## Finding and minimal design

The action list's terminal tag scanner is not the gate rejecting the following
physical word. statement.rs::terminal_tag_suffix permits an EOF-only next-line
alphanumeric word, but does not permit embedded CR within that word.
source_map.rs::component_signature_lines asks statement::parse(raw_tail) before
combining the source records. Consequently action-only changes cannot admit the
word: it remains a separate source record, causing Syntax at its first byte.

Prototype replaces alnum+ with alnum+ (CR alnum+)* ONLY in that already bounded
next-line word. The suffix remains EOF-only. LF/CRLF remains framing, not an
arbitrary label separator; complete following declarations and multiword
suffixes still cannot fit. Existing semantic open-tag gate remains unchanged.
Embedded CR bytes and final physical endings are retained by existing mapping
and compilation once the generated statement recognizes this tail.

No hardcoded label, ID, filename or expected-output cases in production.
No dependencies, unsafe/FFI changes, instrumentation or libmodsecurity linkage.
The changed grammar contains no project-authored unsafe object; this is not a
Safety review. No acceptance claim for declaration-shaped suffixes, sibling
Include boundary semantics, consecutive embedded CR runs or arbitrary suffixes.

## Observed tests (stable, default features, --locked)

Commands run inside the disposable checkout. Regression source uses ordinary
fruit pass/log rules only, discriminating independent method and URI predicates,
fresh and repeated transactions, exact message/tag bytes, source path and line,
LF/CRLF x zero/one final terminator. Same physical child/root files are used for
file Include and memory-root Include within each regression iteration. This is
not a new Rust/native comparison; no native measurements were repeated.

1. Initial exploratory test code had wrong diagnostic API spelling and failed
   to compile; fixed test-only calls to LoadError::diagnostic_range and reran.
   No engine inference from that compile failure.
2. With corrected new regressions and UNMODIFIED checkpoint production:
   cargo test --locked -p modsec --test rule_origin following_cr_word_prototype
   => 1 passed, 1 failed, 27 filtered. New positive fails with Syntax line 4,
   column 1 byte 185. before.log preserves actual diagnostic.
3. With production.patch:
   cargo test --locked -p modsec --test rule_origin --test memory_include
   => memory_include 9 passed; rule_origin 28 passed, 1 FAILED, no filtered.
   Both added tests pass. Existing closed_tag_cr::embedded_cr_in_terminal_tag_label_is_retained_and_rules_still_execute
   fails Syntax line 2, column 110 byte 126. after-tests.log retained.
4. To distinguish baseline failure, restored exact HEAD statement.rs, reran:
   cargo test --locked -p modsec --test rule_origin closed_tag_cr::embedded_cr_in_terminal_tag_label_is_retained_and_rules_still_execute
   => same failure, 28 filtered. baseline-closed-cr.log retained. Restored patch
   afterwards. This closed-tag behavior is not fixed or weakened in prototype.
5. cargo test --locked -p modsec --test rule_origin following_cr_word_prototype
   => 2 passed, 27 filtered. targeted.log retained.
6. cargo test --locked -p modsec --lib source_map::tests::following_embedded_cr_word_preserves_physical_spans
   => 1 passed, 283 filtered. Tests exact byte mapping of clem CR entine, physical
   line 3 columns 1..12, terminal EOF recognition under all four endings.

## Formatting and other checks

cargo +nightly fmt --all applied formatting in scratch. It also formatted the
pre-existing closed_tag_cr.rs, which was restored verbatim to keep that file
untouched. cargo +nightly fmt --all -- --check then fails ONLY that unchanged
baseline file (format-check.log). Patch files themselves pass git diff --check.
No test rerun is needed solely for that baseline formatting failure.
Build, Clippy and source-map-module results are recorded separately below.
Workspace-wide testing was not requested or run for this narrow prototype.

## Source-only reproduction

In a disposable source checkout of the specified checkpoint:

    test "$(git rev-parse HEAD)" = 6649ec0baaa3dc4b4d69f9dd2753fb86c7f875df
    git apply /path/to/production.patch
    git apply /path/to/regressions.patch
    cargo test --locked -p modsec --test rule_origin following_cr_word_prototype
    cargo test --locked -p modsec --lib source_map::tests
    cargo test --locked -p modsec --test rule_origin --test memory_include
    RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib
    cargo clippy --locked -p modsec --lib -- -D warnings
    cargo +nightly fmt --all -- --check

Expected whole-target/format failures above are disclosed, not passing commands.
Use exact commands separately; do not infer a build/test failure from a later
format check. Author owns integration, baseline failures and permanent tests.
Original physical experimental files are retained under /tmp/t2269-prototype;
the source-only archive includes applicable patches and observed logs, no binary,
cache, environment dump, credentials or unrelated repository content.

Allowlisted versions: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1
(3acc79c0c 2026-11-05), rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11).
Cached/default local Cargo configuration, no Cargo.lock/dependency changes.

Limits: finite Rust prototype regressions only, not an independent comparison,
acceptance, complete grammar proof, official suite result or safety conclusion.
Driver explicitly prohibited repeating the previously completed comparison matrix.

## Completed separate checks

- RUSTFLAGS='-D warnings' cargo build --locked -p modsec --lib: PASS,
  18.77s (build.log).
- cargo clippy --locked -p modsec --lib -- -D warnings: PASS,
  13.26s (clippy.log).
- cargo test --locked -p modsec --lib source_map::tests: PASS,
  3 passed, 281 filtered (all-source-map.log).
- git diff --check: PASS. No unsafe, FFI or dependency deltas.

All apply to exact pinned checkpoint plus the included two patches; no commit
SHA is invented for the disposable uncommitted prototype. Earlier successful
checks are not invalidated by the disclosed baseline formatting failure.
