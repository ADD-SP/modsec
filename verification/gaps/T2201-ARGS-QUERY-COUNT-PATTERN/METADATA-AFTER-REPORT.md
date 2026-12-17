# T-2201 exact-checkpoint metadata follow-up

Participating Designer/author evidence, NOT independent verification or approval.
Measured Rust production checkpoint: `6e00315210c26c17456fa6aae3f47fc9fd337369`.
Task fork BEFORE remains `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`.
Earlier AFTER remains `07ae8c054718b0d07f0fbc627a0708c2c785f4d0`.
Historical endpoints and reports are retained without relabeling.

## Measurements and assertions

Only the two affected patterned query count fixtures were rerun on Rust, using
unchanged retained source client and fixtures. Native observations are reused
from the previous measured AFTER, NOT rerun. Unaffected original count, literal
and whole-collection measurements were not duplicated. Their historical results
are not newly asserted as measured at the latest checkpoint.

| Fixture | Native retained rows | Current Rust rows | Full ordered OBS equality | Numeric count and phase-2 readback |
|---|---:|---:|---|---|
| pattern (^hamper_) | 26 | 26 | PASS | PASS |
| renamed (^crate_) | 26 | 26 | PASS | PASS |

Both current loads accepted and processes exited zero. All 52 ordered records
match the retained native observations exactly, without metadata substitutions.
Native-style `ARGS_GET:regex(^hamper_)` and `ARGS_GET:regex(^crate_)` now appear
both in immediate MATCHED_VAR_NAME count messages and subsequent TX.saved
readback, including zero counts. The previously observed name residual is absent
in this measured scope. No remaining full-OBS residual was found in these two
fixtures. That does not assert equality of complete raw engine-specific Debug
representations or all public metadata/audit behavior. Ordered OBS covers input
index, phase, rule ID, message and logdata; raw outputs and stage returns are
retained separately. Normalization and observation limitations in REPORT.md
remain applicable. These are GET tests, not measurements of POST behavior.

Controls are the preserved 13 ordinary transactions per fixture: repeated and
distinct keys, missing query/empty query, single and empty values, unrelated
keys, mixed labels, percent-decoded name preparation, and final transaction
repeat. No new cases or inputs were generated.

## Provenance, physical continuity and environment

This turn's disposable /tmp did not retain earlier physical files. Archive
c12fc692-9f22-4988-a31a-abe74311e55a was restored byte-identically (archive SHA256
`db477cf7e7cc96f3518b34654315ca8c46d606dff518c903434ef8978fa5f64a`).
Original combined manifest verified in full before this measurement. Fixtures
were not regenerated. Their SHA256 values are asserted identical to those read
by the previous native client. Current file identities/hashes are recorded
before/after both Rust runs and unchanged. Physical inode continuity across
turns or between current Rust and historical native is NOT claimed. Earlier
paired native/Rust same-physical-file measurements remain documented in their
original summaries. This follow-up reuses native evidence instead of disguising
a repeat as physical continuity.

Allowlisted metadata-after-versions.txt records matching Rust/Cargo/compiler,
pkg-config v3.0.17, Cargo.lock hash, installed native shared-library hash and
official source tarball hash. These equal the previous measurement's recorded
versions/hashes. No native rebuild or runtime invocation was needed this turn;
retained native runtime whoAmI output remains available. Clean source checkout
was cache-reusing, not an uncached dependency build. /workspace unchanged.

## Reproduce

Restore the source-only archive under /tmp, with directory /tmp/t2201-pair.
Do not run generate.py. From a local authorized repository containing the commit:

```sh
git clone --shared --no-checkout /workspace /tmp/t2201-after-6e00315
git -C /tmp/t2201-after-6e00315 checkout --detach 6e00315210c26c17456fa6aae3f47fc9fd337369
cp /tmp/t2201-pair/client.rs /tmp/t2201-after-6e00315/crates/modsec/examples/t2201_pair.rs
cargo build --locked --manifest-path /tmp/t2201-after-6e00315/Cargo.toml -p modsec --example t2201_pair
python3 /tmp/t2201-pair/metadata-after.py
```

metadata-after.py verifies exact checkout, preserves commands/returns, raw
stdout/stderr, ordered OBS, full diffs, input identities and comparison assertions
under metadata-after/. Native sources, original commands and observations remain
in native.cpp, reproduce.sh, run.py, before/ and after/. Sources are compiled,
not archived binaries. To rerun historical native see those commands; this
follow-up deliberately did not duplicate that measurement.

Separate outcomes: locked public Rust consumer build PASS; two consumer runs
PASS; full OBS, numeric/readback and fixture byte-continuity assertions PASS.
Product regression tests, production -Dwarnings build, Clippy and formatting
NOT RUN by Designer; author owns these checks. No product edits, native patches,
instrumentation, safety work, interventions, traffic or corpus/scenario runs.
All data is local fixed benign fruit-label pass/log evidence. No universal
compatibility, independent review or safety conclusion is claimed.
