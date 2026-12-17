# Ordinary static decimal tab groups

## Scope and design

Offline, fixed synthetic inert HEAD pass/log plant labels only, through public
APIs of this Rust engine and real unmodified ModSecurity 3.0.17. No actual
policies, security scenarios, detector tests, official/general suites, external
traffic, untrusted inputs or instrumentation. §2.1 is the explicitly required
acceptance-test exception to the otherwise inert pass/log-only scope.

The reduced public finding is #1237 comment 7821584965, integrated baseline
`c36e0e3a7d6680c9916d214c05e79e151212fe69`. Native accepts `minimal.conf` and
still delivers mint; Rust rejects at line 2. Six of ten new fixed fixtures
show this baseline difference. Raw new input/output is retained here; no old
archives or unrelated outputs were accessed. The already confirmed independent
ASCII-space result is linked in `verification/gaps/STATIC-ID-LIST-001.md`, not
repeated as an independent check by the author.

Release `RulesExceptions::load` splits on ASCII spaces and uses `std::stoi`
on each endpoint. Thus a tab between decimal identifiers is **not** another
ASCII-space separator. The generated PEG path now recognizes an endpoint's
leading decimal, optional leading tabs and tab-delimited decimal suffixes;
only the leading decimal selects an identifier. Existing strict i32 bounds,
nonnegative checks and inclusive range validation remain in the compiler.
Non-tab endpoints retain their existing behavior. Logos/PEG, comma support,
API, dependencies, evaluation and delivery remain unchanged. Arbitrary numeric
prefix junk, signs with tabs, quoting and other whitespace are not generalized.

## Evidence and reproduction

`evidence/provenance.txt` records narrowly allowlisted versions, release archive
hash and equality of relevant release source files. The native runtime banner
is in `native.raw`. No environment/settings dump is retained. Native client
uses only installed public APIs. Commands (inherited Cargo settings):

```sh
# At the baseline plus fixture/example-only evidence commit:
python3 verification/static-id-tabs/run.py before
# At the fixed revision; reuse native evidence, do not repeat the native run:
python3 verification/static-id-tabs/run.py after
python3 verification/static-id-tabs/compare.py
cargo test -p modsec --test message_logging --locked static_id_list
cargo test -p modsec --test message_logging --locked diagnostic_chronology
cargo test -p modsec --test phase1 --locked three_independent_transactions
cargo build -p modsec --locked
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

`run.py` records its exact native compile command. Before/after raw outputs keep
diagnostics; comparison ignores only native runtime banner and diagnostic prose,
compares rejection and all ordered continuation/delivery/retention records, and
independently asserts expected plant labels over shared-ruleset HEAD/PUT/HEAD.
Ten paired fixtures agree after the fix: reduced original, single, multiple
and repeated tabs/leading zeros, ASCII-space list, mixed space/tab boundaries,
range, range with tab suffix and rejected word. Permanent grouped tests in
`message_logging::static_id_list` retain existing single/list/range/comma and
error controls, add tab delivery plus typed line diagnostics for malformed
ordinary endpoints, reversed range and overflow. No test entry point removed.

Build (including a clean=true isolated locked exact-head build), targeted tests,
Clippy and nightly formatting have separate final-head PR receipts. No broad
workspace/library test execution is authorized. Author results do not replace
independent review or integrated verification. Gap STATIC-ID-TAB-001 stays open
pending independent integrated verification.

## §6.4 and limitations

Direct and indirect affected-object inventory: zero. The only production delta
is safe generated borrowed-slice recognition and safe synchronous endpoint
lowering. Existing bounds, owned immutable selector vectors, lifetimes, foreign
resource/trait invariants and concurrent runtime paths are unchanged. No FFI,
unsafe or dependency change; no Safety verification substitution is claimed.
Only acceptance, header continuation and ordered message ID/text delivery and
retention are compared; not full logs, response phases or broad grammar parity.

## Later scoped evidence (2026-12-17)

The pending/excluded statements above describe this increment's historical evidence,
not the latest disposition of every related scope. See the [layered compatibility
note](../../docs/ordinary-delivery-compatibility.md) for later fixed-main independent receipts,
permanent-regression links, narrowly closed records and still-open limits.
This does not expand the original measurement or claim general compatibility.
