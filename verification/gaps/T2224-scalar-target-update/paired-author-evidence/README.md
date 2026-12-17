# T-2273 participating author evidence: BEFORE

This is participating Designer evidence, NOT independent verification or acceptance.
Actual measured Rust fork: 3d5f6235fc27a3581554381b17b7be4092e966eb,
the task workspace.base, checked out detached in a fresh local disposable source
clone /tmp/t2273-product. Product source was not modified; the client is an
untracked example only in that disposable clone. No product commits.

## Public example provenance

Read all public #1086 discussion pages to exhaustion; comment 7801011894 is saved
as comment.txt. fixtures/minimal.conf is the exact fenced Apache block (including
final newline), verified programmatically against that public full comment.
SHA-256: dbd53e62e4bcaa7233bb9b87cdc433f28e5a3deae7783a32ffad31b9e9ab1177.
The public request POST /basket?vine=guava and form crate=lychee is cases.tsv
public-minimal. Historical physical files are not available or claimed.
The public comment leaves some ancillary host details unspecified; this replay
uses explicit content type/length, protocol, connection and response below.
All other configurations and transactions are newly authored ordinary synthetic
controls, not claimed exact replay of the larger historical fixture.

## Method, physical inputs and observables

Both newly compiled public clients read the very same seven physical .conf
files and cases.tsv in /tmp/t2273-pair. Same 16 ordered transactions for each
compiled ruleset; each transaction fresh. Configurations are reused, not
reloaded per transaction. Public native processURI(uri,"POST","1.1").
Request has form Content-Type and actual byte length. Both attach identical
body after phase1. Response is 200 HTTP/1.1 text/plain body plum (length4).
Native initializes an inert local connection without network I/O. Rust response
metadata is attached via Request builder before phase1; no rule reads it early.
Native attaches response fields/body before phases3/4. All phase calls1-5
are recorded; native integer phase results are NOT treated as match booleans
or Rust Outcome equivalence. No intervention calls.

Raw ordered RuleMessage records are obtained ONLY from native tx.m_rulesMessages
and Rust tx.messages(). Fields: rule ID, message, logdata, version, revision,
ordered tags. Ordinary logdata observes singular and plural matched metadata.
Later rules log TX.hits and TX.last in phases2 and4. There is no inferred native
TX getter or instrumentation. Normalized JSON preserves all these values and
ordering unchanged; it omits engine-specific phase-return syntax. Original raw
output remains. Native default log stderr is preserved separately, including
native random IDs; it is not falsely compared to an absent Rust host sink.

## Measured findings BEFORE

Both accept all seven configs. 112 paired ordered-message projections:
93 agree; 19 differ.
- minimal 11/16; ordinary 11/16; query13/16; form13/16;
  no-update16/16; changed13/16; absent-message16/16.
- Exact public minimal: ordered [426611,426612] both;
  426612 logdata Rust1 / native2.
- ordinary original+query+form: one retained matching message, identical
  singular/plural logdata, tags/version/revision, but later hits Rust1/native3.
- matching duplicate query and form, including both supplied arrival orders:
  Rust1/native2. Phase2 and phase4 readbacks preserve the same difference.
- altered mango/branch/box/message/tag labels: Rust1/native3 (all three
  candidates) or native2 (duplicates), same behavior as original labels.
- original-only, added-only, all-negative, wrong-source and fresh-negative
  ordinary controls agree; no-update and absent-message controls agree on
  every transaction. Only multiplicity differences in this measured projection.
- All Rust phases return Continue, all native phases integer1 and body attach
  succeeds; no transaction execution failures.
- Independent named observation assertions: 43/43 pass BEFORE. These assert
  actual expected observations, including the known disagreement, NOT engine
  compatibility. Comparison JSON separately records every actual difference.
- Both public ordered output streams repeat byte-identically on a second run.

This is finite measured-field agreement, NOT full behavioral equivalence.
No regex/capture, multiMatch, unsupported selectors, chains, persistent state,
concurrency, audit sinks, arbitrary byte metadata, official suites, random
testing, Safety analysis or performance coverage. No security/attack research,
traffic, credentials, instrumentation, interventions or product edits.

## Reproduce (source compilation, no archived executable)

Set product to a clean checkout of the recorded fork (or explicit AFTER SHA).
Set root to the extracted evidence directory. Do not run generate.py again:
the preserved physical inputs are authoritative and shared by both clients.

    cp "$root/rust.rs" "$product/crates/modsec/examples/t2273_pair.rs"
    g++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2273-native
    cargo run --locked --manifest-path "$product/Cargo.toml" -p modsec --example t2273_pair -- "$root" > "$root/rust-before.raw" 2> "$root/rust-before-build.log"
    /tmp/t2273-native "$root" > "$root/native.raw" 2> "$root/native-runtime.txt"
    python3 "$root/compare.py" before
    python3 "$root/check_observations.py" before

versions.txt records nonsensitive toolchain, flags, OS/architecture, reference
tar hash. native-runtime.txt reports runtime v3.0.17. No environment dump.
Compilation/run both succeeded (normal locked Cargo dev profile, cache allowed).
No separate production build, product regression suite, Clippy or formatting
check is claimed by this measurement assignment.

## Adapter correction, not a product change

The initial exploratory controls used a pipe-combined update not supported by
Rust's declared syntax slice, so three configs were explicitly rejected there.
Changed to two individually supported ByMsg directives; enabled response body
access and supplied a nonempty inert response to actually exercise phase4.
The exact public minimal rule block was unchanged. exploratory/ remains
physically saved, excluded from final paired totals; no coverage credit for it.
Final inputs are frozen in inputs.sha256 and physical-inputs-before.txt.
AFTER must reuse these exact preserved files without regenerating them.
