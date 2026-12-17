# T-2392 paired BEFORE / AFTER: author evidence

Participating Engineering Designer measurements, NOT independent review,
integration verification, safety evidence or acceptance.

## Provenance and endpoint
BEFORE: task workspace.base 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21.
AFTER requested production checkpoint: 3c9ff79853d712987c59b899a3fa10cb51d0e03b.
Actual disposable clone HEAD verified exactly; clean status before installing
unchanged temporary public-API consumer. Primary /workspace product untouched.
No implementation, dependency, production test or safety changes by this study.

Earlier scratch files did not survive turn restoration. Restored source-only
archive bf9bd8b0-474b-4f0b-bfad-a92c8d583be5 (SHA256
ccb7912fe7d71ff8b861547ce3f7ae00abb0133178f3a820a692feaf70215ce1).
Original physical inodes and clone continuity are NOT claimed. Every archived
input SHA256 was checked unchanged. Original source/fixture bytes, public
comment extraction and BEFORE/native observations are retained unchanged.
Both originally measured clients used the same physical input files; AFTER
Rust reads those restored shared files, not independently regenerated rules.
No new BEFORE or native measurement was made just for packaging.
Installed native shared-library hash, pkg-config version, Cargo.lock hash and
Rust toolchain are unchanged (after-environment.txt vs environment.txt).

## Actual public observations
Exact public comment7806780152 rule894103 mixed fixture:
retained logdata RESPONSE_HEADERS:X-Other=guava; actual TX.p1s3=guava,
TX.p1s3n=RESPONSE_HEADERS:X-Other on AFTER and original native observation.
BEFORE instead retained X-Crate=apricot and corresponding TX name/value.
Messages retain rule ID894103, msg p1s3 and ordered tags orchard,p1s3.

216 standard snapshots (24 config/input pairs, three fresh repetitions,
three cumulative phases): BEFORE171 equal/45 different; AFTER216 equal/0
different against preserved native records. All 45 earlier broad differences
are resolved within this measured scope. Reversed order, repeated spelling,
changed last fruit and altered unrelated label all agree; altered label
selects the physically present X-Else=guava, not hardcoded X-Other.
Narrow anchored, literal and prior predicate controls continue to agree.
Empty fresh transactions retain no messages or TX values.
Original public reduced893209 remains18/18 equal, nectarine value paired
with actual RESPONSE_HEADERS:X-Basket. This is NOT replay of unspecified
historical full fixture bytes.

Raw AFTER stdout is after.raw/original-after.raw; BEFORE/native records are
unchanged. Normalization, public reconstruction provenance, input/API details
and limitations in REPORT.md remain applicable. Native integer1 and Rust
Continue are recorded separately, not asserted identical API values.
Actual ordered message/TX records are compared, not only execution returns.
Assertion outcomes are separate from compatibility counts: full equality,
fresh absence, determinism, original logdata/TX and archived hashes PASS
(after-validation.txt, original-after-summary.txt).

## Commands and check scope
Clean source checkout (not uncached build):
  git clone --shared --no-checkout /workspace /tmp/T2392-after
  git -C /tmp/T2392-after checkout --detach 3c9ff79853d712987c59b899a3fa10cb51d0e03b
  SOURCE=/tmp/T2392-after bash /tmp/T2392-paired/reproduce-after.sh

Rust cargo run --locked -p modsec --example t2392_pair -- shared-input-root:
PASS standard and original; inherited Cargo configuration, unmodified lock,
no target deletion or relocation. Build logs retained. Source-only temporary
consumer copied only into disposable clone; no archived executable used.
This study ran no cargo test, build-only, Clippy, fmt, workspace, original
§2.1 deny example or official/random suite. Author owns product checks.
Use original reproduce.sh on the recorded BEFORE base to independently
rebuild/replay both clients; do not run it against AFTER because compare.py
intentionally asserts the historical mismatch.

## Limits
Finite benign synthetic fruit pass/log only; no network, intervention calls,
instrumentation, security testing, unsafe/ABI probing or real policy input.
No universal order, complete audit/error logging, other phases or full
compatibility claim. AFTER assertions compare the exact same public fields
and preserved cases as BEFORE; no assertion weakened to obtain equality.
Physical files remain in /tmp/T2392-paired and source clone /tmp/T2392-after
for this turn; source-only archival protects against ephemeral restoration.
