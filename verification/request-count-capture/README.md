# Request-count capture reconciliation (T-2857)

## Scope and result

Assigned main: `76eb179f4bd72b3ab0df65c68835918d9baace9c`.
Public #1373 comment 7834722188 alleges missing ordinary RequestCount captures.
Its linked artifact `72ea8880-2e85-4011-b784-13755dc2f435` contains **only a
narrative summary**, preserved verbatim in `original-report.txt`; it contains
neither original fixture bytes nor raw observations. Consequently an exact
replay of that unpublished original is not claimed. `inputs/reconstructed.conf`
is explicitly a reconstruction of the stated `inputs/00.conf` substitutions:
ARGS:mango and IDs 991001–991009. `inputs/reduced.conf` is a new reduced
hypothesis fixture, not a claimed reduction of unavailable original bytes.

The reduced fixture's ordinary count 1/2 captures already agree on unchanged
main: native and Rust callback/retained logdata are `1|1|1` and `2|2|2`;
TX.0/TX.1 and TX.snap read back as 1/2; the subsequent TX rule matches.
Zero/missing counts, dynamic patterns, literal/pattern/all argument selectors,
query/form sources, phases 1/2, absence of capture, and invalid regex loading
are included. The matrix has **18 file pairs / 80 transactions / two rejected
load pairs, zero scoped differences**. A phase-1 form count correctly sees no
body values; it is not compared with a phase-2 form count. Each ruleset is
reused for fresh independent transactions.

No production engine edit is justified by this evidence. The existing count
regex evaluator already stores ranges and an owned transformed subject, then
publishes them before metadata/actions. The public report's ordinary missing
capture claim is **not reproduced**, not proof of an engine defect or of a
specific original adapter fault. The separate TxCount issue (#1379), target
updates (T-2853), and arbitrary chain/round scheduling remain outside scope.

## Reproduce and normalization

```
OUT=/tmp/t2857-paired bash verification/request-count-capture/reproduce.sh
python3 verification/request-count-capture/compare.py /tmp/t2857-paired
python3 verification/request-count-capture/compare.py --self-test
bash verification/request-count-capture/adapter-kat.sh
cargo test -p modsec --test request_count --locked --offline capture_readback
```

The local public-API clients are derived from the committed admission clients;
only the direct readback keys are extended to TX.0/TX.1/TX.2. No reference
source changes, instrumentation, external traffic or sensitive environment
collection. `provenance.txt` records allowlisted build metadata and reference
archive identity. Native stderr retains runtime v3.0.17 identity. Raw native
REASON lines preserve matched subjects/regex offsets; wording/internal offsets
are not compared with Rust. The comparator checks load acceptance/rejection,
phase completion and no intervention, ordered callbacks and retained messages,
phase/rule association, severity/tags, direct TX values and transaction identity.
Native metadata is emitted between retained messages, Rust afterward; only
that metadata interleaving and phase API representation are normalized. It
ignores native-only REASON text, not captures or metadata content. Known-answer
controls reject missing capture logdata/readback, changed logdata, phase errors,
transaction reassociation and invalid-pattern acceptance. No random-count or
full compatibility claim is made.

`before/` contains the first reduced paired observations with the unchanged
original admission clients (TX.snap readback only). `after/` contains the expanded
matrix. `exploratory/multi.*` preserves a **separate** count multiMatch round
loss, not an ordinary capture failure. See the separate Gap record.

## Demonstrated adapter correction

The old admission script assumes `$WORK/target/debug/combined-probe`, although
Cargo may select a different inherited `CARGO_TARGET_DIR`. That assumption can
execute stale bytes or fail before testing. The new scoped adapter obtains the
executable from Cargo's `compiler-artifact` JSON, verifies the dependency's
actual modsec manifest path, records executable hash and source revision, and
requires pristine production engine sources. Its known-answer control sets
`WORK=/tmp/t2857/redirected` and
`CARGO_TARGET_DIR=/tmp/t2857/probe/target`: the assumed old executable path does
not exist, while the actual JSON-selected executable completes all 80 cases
with zero differences. This demonstrates a real adapter-path fault and its
correction, **not** that this fault caused the original narrative assertion
(which used `cargo run`). No existing shared adapter or result is silently
rewritten. Historical narrative-only evidence remains unverifiable.

## Engineering and checks

Permanent tests are modules in the existing `request_count` binary, retaining
case filtering. They assert callback/retained projections, direct captures,
downstream TX effects and transaction isolation, with no-capture and invalid
regex controls. No dependency, public API, production code or unsafe code is
changed. Existing project-written unsafe/FFI invariants are unaffected; no
new unsafe verification result is claimed. Independent review and acceptance
remain required. Checks are recorded separately in `checks.md`.
