# Open numeric action-envelope framing (T-2720)

## Exact defect and design

The archived `tail-limits-crlf.conf` was extracted from compact artifact
`3269ec4c-2a48-4c6d-85da-05b26f92cbb7` (base64 pages decoded independently,
then concatenated). It is retained byte-for-byte in `cases/`: 243 bytes,
SHA-256 `ec6b98ed76cecf6c23847e22ff917ddd866af05470594778d34fdb09612b9a1a`.
It is **not** a reconstructed fixture. The archived `tail-min-crlf.conf` is
also retained unchanged.

Before this change the public Rust loader rejected line 3 with `invalid or
unsupported directive syntax`; see `before/tail-limits-crlf.raw` (archived
observation, also reproduced locally before the fix). The unmodified native
library loads one rule, performs no intervention and sets fruit to apple.
The previous claim that tail-min loaded two rules and denied with pear was
incorrect: archived raw evidence and fresh native observations show one rule,
apple and no intervention, agreeing with Rust. Do not use the superseded claim
as a compatibility expectation.

Root cause: statement recognition required a closed SecAction quote before
existing numeric physical-source ownership could run. Here the initial action
quote is open at CRLF; `accuracy:2147483647` owns the comment and subsequent
apostrophe-free bare SecRule text. This is numeric free text, not separate
statements or ordinary action delimiters. Accepting all unclosed quotes would
be incorrect, as would locally discarding the comment/tail.

The generated PEG now recognizes a closed **or terminal-numeric** SecAction
envelope, using the existing action-list numeric recognizer. Existing compiler
lowering still maps its action span back to the original physical suffix,
validates numeric range and apostrophe boundaries, and consumes the suffix as
one operand. Nothing in production checks rule IDs, input filenames, fruit
labels or expected results. No dependencies or lockfile changed. Logos and PEG
remain the existing generator choices; this is a missing PEG alternative, not
a replacement lexer or handwritten scanner.

## Reproduction and observations

```sh
bash verification/numeric-open-framing/reproduce.sh /tmp/t2720
cargo test -p modsec --test rule_origin numeric_open_framing --offline --locked
cargo test -p modsec --lib --test message_logging --test default_action_groups --test rule_origin --test phase1 --offline --locked
cargo test --workspace --offline --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --offline --locked -- -D warnings
```

The public client sources are `native.cpp` and `rust.rs`; no native patches,
hooks, instrumentation, external requests or detector inputs are used. The
reference client calls `RulesSet::load` (successful count 1); the previous
`load=0` observation used `loadFromUri`, whose success convention differs.
Both execute HEAD, GET, HEAD in separate transactions. `native/` and `after/`
contain raw public observations for all 38 fixed inputs; `reference.txt` records
source SHA, compilers, linked library and input hashes. The fresh reference is
v3.0.17 from `/usr/local`; the Appendix A tarball hash matches. Inherited Cargo
settings are unchanged, including Linux GNU `-D warnings` and linker flags.
No global RUSTFLAGS override, target deletion or routine clean was used.

At tested source `e90239181bbcf26587f30616b2f0eb0e53074089`:

- All 38 inputs executed on both clients: 26 accepted one-rule apple cases and
  12 rejected cases. LF, CRLF and terminal EOF, accuracy 7 / INT_MAX / overflow,
  maturity INT_MIN, terminal comments, apostrophes and bare rule tails covered.
- All accepted cases: HEAD/GET/HEAD continue without intervention, fruit apple,
  only ID 252101 logs apple, with the corresponding accuracy/maturity metadata.
  The bare tail never becomes executable ID 252102. Both archived cases agree.
- All rejected cases: both reject. Numeric overflow produces numeric errors;
  apostrophe tails remain invalid. Rejection wording and positions differ and
  are not required to be identical. Words such as `fruit=pear` inside an error
  echo are **not** a transaction observation.
- Three permanent integration tests ran and passed, including exact archived
  bytes, limits/endings/comment variants, invalid numeric input, arbitrary open
  actions and apostrophe-boundary errors. Existing numeric boundary regressions
  ran unchanged. Full workspace: 2391 passed, zero failed, 15 ignored.
- The 15 ignored tests are **held, not passed or compatible**: one existing
  interior query-member multiMatch gap witness, two opt-in CRS default-action
  tests and twelve opt-in upstream syntax checks. Their names/reasons remain in
  the workspace log. No ignored test was removed or weakened.
- Section 2.1 GET/POST/GET transaction-isolation test passed in phase1.
- Affected suites, nightly fmt and all-target Clippy passed. A clean=true
  container imported the exact tested SHA and `cargo build -p modsec --locked`
  passed without preheat/shared sccache. That clean build unexpectedly fetched
  registry dependencies; future reproduction commands explicitly use offline.
  No rule traffic was sent externally. Coverage measurement and exhaustive
  official/CRS execution are held, not claimed as passes by this bounded fix.

## Durable evidence

Job `job-0000000000004769` ran the affected/workspace tests, fmt, Clippy and
38-case public reproduction at the tested SHA. All command exit statuses were 0.
Raw logs are immutable artifacts:

| Evidence | Artifact ID |
|---|---|
| affected tests | ff3d1755-e89b-4d7d-aca5-385a7e7e813e |
| workspace tests (including held reasons) | 2ae586c5-6fb2-46f9-a488-d9f38277d0c8 |
| nightly fmt | a683da02-6734-4148-8b70-b028e942c44b |
| Clippy | 8606773f-6e88-4c4d-9bad-b7ba3ad228aa |
| reproduction build log | d0982948-a0ab-406c-8560-234a27dab192 |
| environment and all fresh raw pairs | 85faa90c-6298-4b8d-a532-2d20a0bae3ca |
| clean locked build | 686b0763-91c7-4b39-a7e3-27361af22c0a |

Subsequent evidence-only commits do not alter tested production/test Rust.
These author observations do not replace independent review or revalidation;
the Gap remains pending independent confirmation.

## Unsafe/FFI and scope limits

Inventory of new, modified or indirectly affected unsafe functions, unsafe
blocks and unsafe impls: **none**. The changed path is safe generated PEG
statement recognition followed by existing safe action/source-slice lowering.
No detector, PCRE2, XML or other FFI wrapper contract, pointer, ownership,
concurrency or resource-lifetime invariant changes. Native C++ is a standalone
verification client only; the production engine does not link libmodsecurity.

This report covers load acceptance/rejection, retained rule count, request
header outcomes, transaction-local fruit and rule-log metadata for these inert
inputs, not full compatibility, complete audit sinks, persistent collections,
all numeric scanner forms or arbitrary configurations. Independent checks,
Safety scope confirmation and merge remain external responsibilities.
