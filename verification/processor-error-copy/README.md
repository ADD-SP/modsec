# Processor-error copy evidence

Local inert public-API comparison only; unchanged /usr/local ModSecurity v3.0.17.
Run from repository root: `bash verification/processor-error-copy/run.sh`.
The script builds the C++ client, runs both clients with the same rules/case order,
then checks markers against native and explicit known-answer controls.
`environment.txt` records baseline SHA/toolchains/flags/linkage/source tar hash.

Before change commands:
```sh
cargo run --locked -p modsec --example processor_error_copy -- verification/processor-error-copy
cargo test --locked -p modsec --test ordinary_macro_setvars processor_error_copy
python3 verification/processor-error-copy/compare.py verification/processor-error-copy/native.stdout verification/processor-error-copy/before.stdout
```
All three command outputs are preserved (`before*`); the test and comparison fail.
`copy.conf`, `cases.tsv` and body files are exact shared bytes. The URI is
`/fruit?q=plum`; response Content-Type is text/plain and response bytes are
`fruit`. One ruleset is reused for seven fresh transactions.

Native host calls, interventions and version/load results remain raw in
`native.stdout`. Rust host Outcomes and final TX readback remain raw in its
stdout. Only stable ordered rule IDs and semantic logdata marker bytes are
compared mechanically; there is no normalization of missing or empty values.
The comparison requires seven cases and 35 case/phases with all independent,
repeated, direct and predicate markers. Host method return conventions differ:
native reports 1, Rust Continue. Load acceptance and no interventions are
checked from the raw host records, not equated by numeric representation.

This is design-side evidence, not independent verification or proof of general
compatibility. Native has no corresponding Rust Option<bool> getter; its direct
value is observed through rule predicates and logdata. Scope and held cases:
see the separate structured gap record. No official fixtures/expectations changed.

## Design-side fixed run

Production fix commit: `0fd246d7d` (full SHA in Git history); the following
checkpoint additionally preserved initial raw after-run output. The completed
`after.stdout` agrees with native on all 35 case/phases. The affected
`ordinary_macro_setvars` suite ran 118 tests, including the failing regression,
and all passed. Broad/clean/Clippy checks are separately archived job results.
No dependencies, public API, body producer, unsafe code or FFI contracts changed.
The changed expansion routine is safe byte-vector manipulation. It does not
alter an unsafe wrapper, ownership, thread trait, allocator, lifetime or FFI
input contract; no indirectly affected project unsafe object was identified.
Existing PCRE2-backed predicates use their unchanged safe contracts.

Unexecuted scope is held, not compatible: see the gap exclusions. Parent gap
and this copy gap remain open for the independent reviewer and merger.
