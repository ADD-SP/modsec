# T-2673 checks

Checked code/evidence revision: `57d99e98a7048a94c37a62c4e0d479fe4f31a725`.
Subsequent commit changes only documentation and the convenience native summary.
No production changes, dependency changes or broad test runs. Linux GNU target,
inherited Cargo settings including production `-D warnings`; locked dependencies.

| Step | Command | Scope/configuration | Outcome |
| --- | --- | --- | --- |
| Fresh native/Rust pair | `sh verification/response-plant/reproduce.sh /tmp/response-plant` | Author workspace; native pkg-config/runtime 3.0.17, verified release archive; locked Rust example | Passed; 1870 lines equal, 33 transactions, 132 phase snapshots |
| Genuinely clean production build | `cargo build -p modsec --locked --lib` | `create_container(clean=true)`, no preheat/shared sccache, exact committed source archive extracted at /workspace | Passed, 30.59s; no source/dependency/flags substitutions |
| Normal/boundary regression | `cargo test -p modsec --locked --test request_fields response_plant::numeric_name_counts_and_case_association_match_native_across_attachment_phases -- --exact` | Job fresh checkout; inherited settings | Passed, exactly 1 test |
| Structured error regression | `cargo test -p modsec --locked --test request_fields response_garden::invalid_response_header_patterns_return_structured_errors -- --exact` | Job fresh checkout; direct load errors/count phase errors | Passed, exactly 1 test |
| §2.1 regression | `cargo test -p modsec --locked --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local -- --exact` | Job fresh checkout; GET/POST/GET | Passed, exactly 1 test |
| Formatting | `cargo +nightly fmt --all -- --check` | Job fresh checkout | Passed |
| Affected all-targets Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | Job fresh checkout; includes example and shared test target | Passed |

Clean container handle: `f84b4ee1-8949-4289-afdb-82b951e9c7a4`, reported
preheated_from null. Its initial assigned Git revision was the baseline; a
`git archive` of the checked revision supplied the exact source without artifacts.
Archive SHA-256: `ae475dfdb47b35b41c1a8792fa5a706b9623b5219feac8c1d876188eb79fad36`.
Build log artifact `7e69a7bc-e940-4351-b832-0b1e3a2df45f`, SHA-256
`607ff5e2d15aa1faa499ca9e0e2bb4830cd417ed57b45177471a14e8398482b2`.

Other checks ran separately with individually recorded status in job
`job-0000000000004716` (overall exit 0), log artifact
`93b4757a-9561-4056-8421-f77604f23a88`, SHA-256
`d07c091bd7c5425c5b08f28f73905fbac808ef47882f54d0bed08c9e386d1278`.
Build-script provenance messages are Cargo build-script notices, not Rust
compiler/Clippy warnings; inherited denial flags were not replaced.

Earlier local drafting ran the same selected regression successfully before
adding explicit message IDs/tags to both clients; the job checks the final code.
No failure or weakened assertion is hidden. No independent confirmation or
Safety-Agent conclusion is asserted by these author checks.
