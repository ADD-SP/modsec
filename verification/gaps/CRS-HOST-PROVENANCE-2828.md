# CRS-HOST-PROVENANCE-2828 — declaration provenance, not host defaults

- Category/status: verification capability missing / **OPEN, HELD**.
- Parent root cause: [CRS-HOST-MATERIALIZATION-001](CRS-HOST-MATERIALIZATION-001.md).
  This is a bounded evidence supplement, not a second claim of engine failure.
- Discovery/current main: `805fc99e3aa21e535d4261e0041a30a066767040`.
- Implementation: `a19e40dbb28ab8a7fb2c7a781ec09c0795e86a1b`;
  additional ordinary bindings/tests/docs: `78a1ca56af8bdca4139705479b5a46f3f7cd57ef`.
- No dependency on pending #1349; no edits to its local profile or shared gap.

## Local provenance finding

Installed CRS legacy `tests/regression/requirements.txt` pins **ftw==1.3.0**.
This does not identify go-ftw serialization. Installed `config.ini` supplies
log paths, not transaction defaults. `CRS_Tests.py` imports ftw and uses explicit
marker headers/version for marker requests; applying those values to the test
transaction would be an unsupported inference. Bounded package/file checks found
no installed ftw implementation in the examined Python environment, nor a pinned
implementation under the installed CRS source. No external source was fetched.
We did not run imports from CRS, its hooks, Docker, an HTTP host or upstream.

Consequently request source address/port, absent body semantics, automatic
headers/framing/encoding, response generation (including HEAD suppression),
phase termination, marker/log association and omitted-test persistence are not
resolved. A source-present field also does not prove upstream wire serialization.
No default is inferred from expectations, filenames, rule IDs or marker traffic.

## Adapter improvement and permanent controls

`wire_adapter` v2 records source-field presence, tag/kind and original byte span
before projection; null/empty/absent remain distinct even when projection fails.
A successfully bound field is labeled either `declared_projection` or
`explicit_local_binding`. Every `upstream_serialization` stays held. The original
bytes, test/stage identities, expectations and whole-test atomicity are retained.
No backend input/protocol or acceptance policy changed. Four dedicated normal,
boundary and fault KATs cover exact source spans, no mutation, typed failed
projection, null/absence/empty distinctions, explicit-empty conflict and local
versus declared origins. Existing failure controls remain intact.

## Ordinary replay scope (no official suite credit)

Unchanged original `REQUEST-911-METHOD-ENFORCEMENT/911100.yaml` from image-declared
CRS commit `af4996c059bb1bdfc269f685b5c816d33027f242`, SHA-256
`b12c087709d7d64b6dbab1ababf71db1ad9693f9b099fdc9f2ec60d3fd0e89cf`.
Additional to the integrated main adapter fixture (not claimed novel relative to
other experimental reports), source tests ordinal 1 and 2 / stage 0 declare ordinary OPTIONS
`/options` and HEAD `/head`. The permanent fixture copies all source-present
fields and ordered headers exactly; it explicitly supplies a local empty request
body, loopback source and constant response. These values are **local experiment
configuration**, not claimed upstream defaults. A second run retains existing
GET ordinal 0 and source-explicit POST ordinal 3 (`data: test=value`) as controls.
No other source test is dispatched; all remain represented and held. Official
expectations, compatibility, full-suite execution and §2.2 remain HELD.

## §6.2 inventory

No direct, transitive, build or dev dependency changes; Cargo.lock unchanged.
Existing verification-only pure ruamel.yaml 0.18.6 (MIT, released 2024-02-07,
older than 336h), hash-locked wheel SHA-256
`57b53ba33def16c4f3d807c0ccbc00f8a6081827e81ba2491691b76882d0c636`.
No constructors/native clib/hooks. Backend runtime/build dependencies unchanged;
existing native PCRE2, libinjection and MaxMind contracts remain as on main.
No advisory network scan or exhaustive vulnerability claim.

## §6.4 direct and indirect inventory

Direct: no new/modified Rust, unsafe function/block/impl, FFI bridge, contract,
resource ownership or thread-safety behavior. Python report metadata only.
Indirect: the unchanged public backend executes existing loaded capabilities:
`modsec::detector::{detect_sqli,detect_xss}` and C bridges/declarations
`modsec_detect_sqli`, `modsec_detect_xss`;
`modsec::regex::Regex::{new,new_with_match_limit,new_verify_cc,new_verification,with_pattern,is_match,is_match_raw,captures,captures_global,captures_iter}`,
`compiled`, `verification_capture`, `cc_capture`, PCRE2 allocation/matching/destruction and their native declarations;
`modsec::geo::GeoDatabase::{open,lookup}`, `Drop::drop`, unsafe `Send`/`Sync`,
`modsec_geo_{open,lookup,close}` extern declarations/C definitions and borrowed
`from_raw_parts` conversion. No Geo database or Geo execution claim in this profile.
Native `explicit_native.cpp::{main,callback,phase}` retains engine/rules/transaction
lifetimes, callback borrows, intervention allocations and free ordering. Existing
C compilation/linkage in build.rs is unchanged. Parent gap retains baseline
inventory details. Dedicated exact-head itemwise Safety and required independent
reviews are not replaced by functional tests or an earlier report.

## Measured outcomes and reproduction

Code/tests/fixtures measured at `78a1ca56af8bdca4139705479b5a46f3f7cd57ef`;
final documentation/evidence commit does not alter those programs.

| Check | Result and exact scope |
| --- | --- |
| Clean locked build | `clean=true` container, no preheat/shared sccache, `cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution`, passed at a19e40dbb then at 78a1ca56a with identical Rust sources |
| Normal build | Same affected Cargo build and strict `c++ -std=c++17 -Wall -Wextra -Werror` native public client build passed |
| Adapter | `PYTHONPATH=verification/crs_offline /tmp/T2828-venv/bin/python -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v`: 24 methods passed, no skips |
| Existing backend | `python3 -m unittest discover -s verification/crs_offline -p test_explicit_execution.py -v`: 9 methods passed |
| §2.1 | `cargo test --locked -p modsec --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local -- --exact`: 1 passed, 122 filtered |
| Formatting | `cargo +nightly fmt --all -- --check`: passed; unchanged Rust evidence reused from implementation checkpoint |
| Clippy | `cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings`: passed; separate log, unchanged Rust evidence reused |
| Actual ordinary pairs | OPTIONS/HEAD additional run plus GET/POST source-explicit control run: 4 observed local records, both clients exit 0, each record six bound phases with distinct per-client transaction IDs, unchanged source snapshots and observed Rust complete-graph loader receipts |

No workspace test duplication. No coverage percentage or official assertion pass
claim. Both sides loaded the existing full ordered startup graph; no source,
input or expectation modifications. Native public `whoAmI()` reports
ModSecurity v3.0.17 (Linux); pkg-config reports 3.0.17. Appendix A tar SHA-256
matches `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Read-only comparison of all 1454 tar source members ending .cc/.cpp/.h/.hh/.c/.y/.ll
with the installed source tree found identical bytes for every member; this is
source integrity evidence, not an independent reconstruction of the installed library.
Recorded versions: Python 3.13.5, Rust 1.100.1, nightly rustfmt 1.12.0,
GNU C++ 14.2.0; inherited Cargo settings, no flag override. Initially absent
ruamel was resolved by Driver-provided wheel artifact
`fad29dfe-a5bf-4012-8600-22f89274745e`, hash verified and installed offline with
`--no-index --no-deps --require-hashes`. No online dependency resolution.

The archive retains exact commands, original source and metadata snapshots,
complete records/MEX1 bytes, client programs/hashes, raw stdout/stderr, ordered
phase returns/intervention fields/messages, source receipts, build/test/fmt/Clippy
logs, locked dependency graph, versions and a structural-only summary. It does
not instrument native sources or normalize log messages into equivalence.
Native loader byte receipts, complete audit/error sinks and source-to-effective
wire/upstream response mapping remain unavailable. Existing backend limitations
are retained verbatim in each execution report. No compatibility score is drawn
from equal phase counts or exit codes. Independent review/Safety remain required;
no gap is self-closed.

Evidence archive: artifact `df1d3c59-fb06-4eda-984d-b09e610c7772`,
SHA-256 `bd9149018e0ef35294ee669c9fac68ee289fb94f95a13e5a09a406246287a522`.
Self-test records: `4d465e4a-a594-4487-a2cb-2434e967a717` (24 adapter methods),
`112df461-74f7-45a6-a480-f3dbb220ec9e` (separate build/backend/format/lint logs).
No background jobs were used; all checks completed locally. For clean build,
container `525f7deb-0e43-4ef1-9911-29a281edd05e` checked out the exact measured
commits via a local Git bundle; `clean-build.log` and `current-clean-build.log`
retain separate invocations. Initial uncached build 46.74s; repeat at fixture
commit 0.43s with unchanged Rust sources; neither used shared sccache/preheating.
