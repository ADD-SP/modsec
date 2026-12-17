# T-2392 paired BEFORE / AFTER: author evidence

Participating Engineering Designer measurements, NOT independent review,
integration verification, safety evidence or acceptance.

## Provenance and endpoint
Public source: https://github.com/ADD-SP/modsec/pull/962#issuecomment-7806780152
The full discussion body was reviewed; the exact reduced public rule is
`public.conf` (SHA-256 `08175ebcf84f7be4104c8211468468592cdeee13c3e441516c69ce773c9ea552`).
Historical full fixture bytes not specified in that comment are not claimed or
reconstructed. Public input details, controls, omissions and hashes are in
`REPORT.md`, `public-comment.txt`, `input-hashes.json`, and the raw records.

BEFORE: task workspace.base 6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21.
AFTER requested production checkpoint: b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d.
Actual disposable clone HEAD verified exactly; clean status before installing
unchanged temporary public-API consumer. Primary /workspace product untouched.
No implementation, dependency, production test or safety changes by this study.

Earlier scratch files again did not survive turn restoration. Restored combined
source-only archive a52e5ba2-4861-4a4f-9944-8a678914d794 (SHA256
22ea3c2db207b530d6bf033c3251c6727434b03d20e2ec95ace676997b1f7f40).
That archive preserves original BEFORE source-only archive
bf9bd8b0-474b-4f0b-bfad-a92c8d583be5 and the earlier AFTER measurement.
The superseded 3c9ff798 AFTER outputs/report are retained under after-3c9/.
This Rust-only rerun follows the concrete author request for b28c4b48,
which additionally orders the earlier leaf_matched_contexts TX replay path.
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
From a clean product source clone (this is not an uncached-build claim), with
this evidence directory available at `ROOT`:
  git clone --shared --no-checkout <repository> /tmp/T2392-after
  git -C /tmp/T2392-after checkout --detach b28c4b48d7a7fe96c8a82740b2fb8a00e36da01d
  SOURCE=/tmp/T2392-after bash "$ROOT/reproduce-after.sh"
  python3 "$ROOT/compare-after.py"  # comparison assertion
  python3 "$ROOT/validate-after.py" # final ordered snapshot/control checks

Rust cargo run --locked -p modsec --example t2392_pair -- shared-input-root:
PASS standard and original; inherited Cargo configuration, unmodified lock,
no target deletion or relocation. Build logs retained. Source-only temporary
consumer copied only into disposable clone; no archived executable used.
This study ran no cargo test, build-only, Clippy, fmt, workspace, original
§2.1 deny example or official/random suite. Author owns product checks.
Rust `cargo run --locked -p modsec --example t2392_pair -- "$ROOT"` compiles
the source consumer and runs the shared cases; `reproduce-after.sh` runs both
standard and public reduced rule checks. To inspect archived results without
rerunning comparison, `python3 "$ROOT/validate-after.py"` must finish with
both the full ordered-snapshot and original reduced/hash assertions PASS.
The source script copies a temporary example only into the disposable checkout.
No archived executable is used.

## Limits
Finite benign synthetic fruit pass/log only; no network, intervention calls,
instrumentation, security testing, unsafe/ABI probing or real policy input.
No universal order, complete audit/error logging, other phases or full
compatibility claim. AFTER assertions compare the exact same public fields
and preserved cases as BEFORE; no assertion weakened to obtain equality.
Physical files remain in /tmp/T2392-paired and source clone /tmp/T2392-after
for this turn; source-only archival protects against ephemeral restoration.
