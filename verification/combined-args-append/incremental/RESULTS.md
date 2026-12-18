# Incremental results

Tested integrated revision: `4373e7a6846e5ae88a26acc3e569965e8ecfc5a1`.
The subsequent results-record commit changes documentation only.
Baseline analysis: [BASELINE.md](BASELINE.md).

Job `job-0000000000004775` completed with exit 0. Its exact argv, pinned
revision, toolchain/environment and raw output are retained in artifact
`36968335-4578-4d77-8ed7-b43dd189ce6c` (run.log); the public client source,
lockfile, compiled clients and raw paired results are in
`12ed59f8-d47b-45dc-90f6-eee2719a1b18` (tar.gz).
The committed parent-directory clients and inputs were used unchanged.
Commands are also retained in artifact `ed36bf66-5e97-4663-b232-3f004cd8fba4`.

All commands used inherited Cargo settings and local offline dependencies:

- `cargo test -p modsec --test target_update --locked --offline`: 128 passed.
- `cargo test -p modsec --test message_logging --test ordinary_macro_setvars --test phase1 --test request_fields --test request_count --locked --offline`:
  respectively 282, 117, 114, 181 and 171 passed (no ignored/failed cases).
  This includes query_pattern_source_order and the section 2.1 regression.
- `cargo +nightly fmt --all -- --check`: passed.
- `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`:
  passed.
- Fresh native v3.0.17 and Rust public clients: exact LOAD/TX/CALL/KEEP/TXREAD/
  IDENTITY row comparisons agree for nine query configurations with eight
  transactions each, and six disclosed variant configurations with sixteen
  transactions each. These are fixed ordinary functional checks, not random
  validation counts or a full compatibility claim.

Exact-revision clean=true locked production build passed; artifact
`ba007438-827a-435d-bad8-e69722d95479`. An initial offline attempt lacked
json-event-parser in that clean container's registry cache (artifact
`063164f7-14bd-440e-9c21-2dbba75318b9`). It was resolved by copying only the
local Cargo registry, not target artifacts or build caches; registry archive
SHA256 `8c8768d94995904035c1ab8d18e3ec6dacb616f24154b9461587f6da189dbece`.
The clean build used the integrated revision via a local Git bundle, no
external network access and no source changes.

Body/form/phase-two cases are HELD, not executed in this incremental run,
not passed/completed/compatible, and remain open for T2754. Broader chains,
multiMatch, full official/CRS/random verification and a new workspace-wide run
are HELD. Prior workspace results remain attributed to their earlier revision.
Independent incremental review and merge assessment are still required;
prior approvals 6404401501/6404401754 cover unchanged repair scope only.
The affected unsafe/FFI inventory remains empty as explained in BASELINE.md.
