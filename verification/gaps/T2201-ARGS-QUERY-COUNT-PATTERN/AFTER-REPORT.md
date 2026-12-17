# T-2201 paired author-side evidence, BEFORE and AFTER

Participating Designer evidence only: not independent verification or approval.
BEFORE is the already measured task fork `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`.
AFTER was requested by author and measured at exact production checkpoint
`07ae8c054718b0d07f0fbc627a0708c2c785f4d0` in clean disposable source clone
`/tmp/t2201-after`. Product /workspace was untouched. Original BEFORE evidence
and report are retained verbatim; their pending-AFTER statement is historical.

## Actual findings and assertions

| Fixture | Native rows | Rust BEFORE rows | Rust AFTER rows | AFTER full ordered OBS equality |
|---|---:|---:|---:|---|
| Original public count | 7 | 2 | 7 | PASS |
| Pattern controls | 26 | 26 | 26 | FAIL: names only |
| Literal controls | 26 | 26 | 26 | PASS |
| Whole collection controls | 26 | 26 | 26 | PASS |
| Altered-label pattern | 26 | 26 | 26 | FAIL: names only |

The original public count-only example is now equal. All pattern numeric counts
also agree with native, including repeated/distinct keys, zero/missing/unrelated,
single, empty values, percent-decoded ordinary key preparation, altered fruit
labels, and final fresh-transaction repeat. Immediate count and phase-2 readback
values agree. This is separately asserted in compare.py/comparison.json: NOT a
claim that full observed metadata agrees.

Residual public observable mismatch remains on ALL 26 rows per pattern control:
native MATCHED_VAR_NAME is `ARGS_GET:regex(^hamper_)`, Rust is
`ARGS_GET:/^hamper_/`; altered pattern is respectively `regex(^crate_)` versus
`/^crate_/`. This persists through TX.saved readback in phase 2, including zero
counts. No metadata normalization was used to hide it. Raw records, full OBS
projections and diffs are retained. Native before/after OBS agree for all five
fixtures. All ten AFTER loads/executions exited zero. All five paired physical
input identity checks PASS. Values-only assertions PASS for both patterns;
full stream assertions PASS 3/5, FAIL 2/5. No overall compatibility pass claimed.

## Provenance and continuity limitation

The execution filesystem did not preserve /tmp across turns. BEFORE source-only
archive `fc12a620-8ed7-4da9-ba65-24f21876eb43` was restored verbatim (SHA256
8f2b3801ce9b436f215b9837906a0911c9ed04ce56b34528495ea9bedeb45c79).
All original manifest entries verified before AFTER; original files were not
regenerated. This establishes byte continuity, NOT physical inode continuity
between historical BEFORE and AFTER. Within AFTER, BOTH clients open the SAME
restored physical fixture files; summary.json records devices/inodes/hashes and
compare.py asserts equality across consumers. This limitation must accompany
publication. No historical endpoint was relabeled or rerun for packaging.

## Reproduction and checks (separate outcomes)

See reproduce.sh for historical BEFORE. For measured AFTER:

```sh
git clone --shared --no-checkout /workspace /tmp/t2201-after
git -C /tmp/t2201-after checkout --detach 07ae8c054718b0d07f0fbc627a0708c2c785f4d0
cp /tmp/t2201-pair/client.rs /tmp/t2201-after/crates/modsec/examples/t2201_pair.rs
c++ -std=c++17 /tmp/t2201-pair/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2201-pair/native
cargo build --locked --manifest-path /tmp/t2201-after/Cargo.toml -p modsec --example t2201_pair
python3 /tmp/t2201-pair/run.py after /tmp/t2201-after
python3 /tmp/t2201-pair/compare.py
```

Restore archive at /tmp/t2201-pair; do not regenerate fixtures between consumers.
Native build PASS, Rust public-client locked build PASS (after-build.log), both
on unchanged clients compiled from source, no archived executables. Build is
cache-reusing clean SOURCE checkout, not uncached dependency claim. Actual
commands and returns are retained in after/summary.json. Versions/hashes in
 after-versions.txt match BEFORE toolchains, Cargo.lock, native shared library
and official source tarball. Installed native runtime whoAmI remains v3.0.17.
Product regression tests, Clippy, formatting and -Dwarnings build NOT RUN here;
author owns them. No product changes, native source patches, instrumentation,
interventions, network traffic, policies, corpus or safety work. Only local fixed
benign fruit-label pass/log transactions via public interfaces.

Observation/normalization scope and omitted observables are as in REPORT.md:
ordered OBS includes transaction, phase, rule ID, message, logdata. Full raw
message/log Debug retained; unstable IDs/timestamps/prose not text-equated.
Stage return values are retained raw, not asserted text-equal. No claims about
other syntax, captures, complete audit/error sinks, target updates or chaining.
Archive is source-only evidence, no binaries or full environment dumps.
