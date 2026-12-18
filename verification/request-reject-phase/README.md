# T2779: explicit request append vs body processing

## Design and measured scope

Baseline: `41cff9b5cf085e21558c2c60fd06121aecac5431`. Production and regression
revision checked: `f12d79d217185ead7ab10242f5bb5e5fc92f596b` (subsequent changes
only add evidence and an executable Rustdoc example). Native: unmodified
ModSecurity v3.0.17; runtime identity in each raw file, archive digest and
allowlisted compiler metadata in `environment.txt`. No instrumentation.

Native append return and intervention are independent: an over-limit Reject
append returns 1, retains none of that chunk, and requests 403 only for Engine
On. Our native harness consumes the intervention at each stage and deliberately
calls body processing afterward. That call returns 1 and runs phase 2 when body
access and the engine are enabled. It is **not** evidence that hosts should ignore
interventions or always continue. Phase-two rule denial is separately observable
(418 in `phase-deny.raw.txt`).

Previously Rust's complete attachment path decided size policy at phase 2 and
returned `RequestBodyRejected` without executing rules. That API is not an
append-call equivalent. Its existing contract is preserved. The additive
`Transaction::submit_request_body` accepts one complete borrowed chunk and
returns independent append success, retention, and intervention status before
rules run. If the host explicitly elects to continue, phase 2 sees the retained
body, not rejected bytes. INBOUND_DATA_ERROR survives independently from
REQBODY_ERROR. A second root cause was exposed by the denial control:
INBOUND_DATA_ERROR expanded correctly in macros but had no direct variable
resolver. It now uses the same transaction-local optional flag, including count
selectors and all evaluator contexts. No fixture-dependent branches.

## Reproduction and observations

Run `bash verification/request-reject-phase/run.sh` from the repository. It
compiles the local native harness with `pkg-config`, generates control configs
from `base.conf` (not official inputs), and runs the grouped Rust tests.
`native.cpp` contains exact ordinary fruit byte chunks and writes a manifest to
`/tmp/t2779-fixtures`. `*.raw.txt` retain unnormalized native results (including
nondeterministic timing and transaction identity) and Rust assertions/results.
To reproduce the denial control append this line to a copy of `base.conf`, then
invoke the same native binary with that config and a manifest output path:

```apache
SecRule INBOUND_DATA_ERROR "@eq 1" "id:82795,phase:2,deny,status:418"
```

Whole `bananaaaa` (9 bytes), limit 8:

| Control | append result | retained | intervention | phase 2 |
| --- | --- | --- | --- | --- |
| On / Reject | 1 | 0 | 403 | empty-body match, TX writes |
| On / ProcessPartial | 0 | 8 | none | TX writes, no empty match |
| DetectionOnly / Reject | 1 | 0 | none | empty-body match, TX writes |
| Off / Reject | 1 | 0 | none | no rules |
| Access Off / Reject | 1 | 0 | 403 | no rules |

Enabled/access-On phase 2 observes inbound=1, processor error=0. Phase 3
messages confirm TX carry-over and those flags; phase 5 confirms TX linkage.
Exact-limit 8 and under-limit controls retain all bytes and have no intervention.
Fresh transactions have no TX leakage. Native split append controls are retained
as observations, **not** claimed implemented by the single-chunk API. Rust tests
also preserve legacy combined rejection and typed attachment errors. The
initial direct-variable denial failure is preserved in `checks/`; it was fixed
and all three new tests subsequently passed. This is self-comparison evidence,
not independent compatibility certification.

## Checks and boundaries

`checks/{contracts,library,fmt,clippy}.command` and `.log` plus `results.txt`
record independent commands/configuration/outcomes. Affected contract suite:
57 passed; library: 321 passed, including the GET/POST/GET §2.1 regression.
All-target Clippy `-D warnings` and nightly fmt check passed. No Cargo settings
were replaced. Clean container `c59f5d7e-9d41-417b-9c62-02d9112b5210` started
without preheat or sccache. Initial offline build could not resolve the image's
missing registry index. Solution: `cargo vendor --offline --locked` in the member
workspace, transfer source-only vendor archive, configure only source replacement
in the clean container, then `cargo build -p modsec --locked --offline`.
`clean-initial.log` is the uncached a7d14ddf build; `clean-final.log` is the
f12d79d2 source update/build in that same clean environment. Source transfer was
`git diff --binary 41cff9b5 a7d14ddf` then `git diff --binary a7d14ddf f12d79d2`
and `git apply`. Vendor archive SHA256:
`bd9d5524a7c9428689f7fe38a1e8059f2d642b491e355c0edaf28c974b0427e8`.

Dependencies (§6.2): no additions/upgrades; Cargo manifests/lock and FFI build
unchanged. §6.4 direct inventory: no unsafe functions, blocks or impls added or
modified. Indirect inventory: `modsec::detector::detect_sqli` and `detect_xss`
(two unsafe blocks calling unchanged C `modsec_detect_sqli`/`modsec_detect_xss`).
Their safe operator entry can receive retained empty/prefix bytes through phase
2 and subsequent phases; the existing slice and synchronous lifetime contracts
are unchanged. No project unsafe impl exists. PCRE2, XML, hashing etc. use safe
Rust dependency APIs, not additional project-written unsafe objects. Independent
Safety and second-review routing requested through Driver; their conclusions are
HELD pending independent execution, not supplied by ordinary tests.

HELD: multi-chunk Rust append parity, native intervention polling/reentry orders
other than the measured consumed-intervention sequence, processors other than
ordinary text/plain, full official/CRS suites, random integration acceptance,
coverage measurement and unmodified legacy attachment equivalence. T2772 owns
selector/readback projection and T2766 owns form-error initialization; neither
is duplicated. This slice does not close the overall Reject gap.

## Current-main integration (2026-12-18)

A real three-way check, `git merge-tree --write-tree 8025943def75f2304e621cf70a13e062a80048a5 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b`, exited 1 (raw `checks/integration/merge.txt`). Merge commit
`4ccc806491e551a7b5ec453bc2737b9e6563c177` integrates that main. The two
conflicts were resolved by retaining both explicit submission/inbound state and
main's conditional URLENCODED processor-error scalar assignment in `lib.rs`,
and both `form_error_state` and `reject_submission` test modules. Other paths
merged automatically. No official input/expectation was changed.

At that merged revision:
- `cargo test -p modsec --test request_body_contracts --locked --offline`: 58 passed (`checks/integration/contracts.log`).
- Clean non-preheated, no-sccache container: `cargo build -p modsec --locked --offline`: passed (`checks/integration/clean-build.log`). Missing offline index was resolved using locked local source vendoring, no dependency upgrade. Source update: `git diff --binary 8025943def75f2304e621cf70a13e062a80048a5 4ccc806491e551a7b5ec453bc2737b9e6563c177 | git apply` on the old checkout. Source-only vendor archive SHA256 `d023ba5410380c38c8f81585874596181d74316b06684648e2403b4d92c51fd0`.
- Job `job-0000000000004841`: `cargo test --workspace --locked` passed (raw artifact `39a39367-5764-45a2-ba9e-541e398304a8`); `cargo run -p modsec --locked --example three_transactions` passed, GET Continue / POST 403 / GET Continue (artifact `fc0e3974-53ab-4612-8cf1-05353048c1f8`); `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed (artifact `69897029-275d-4cf8-8dc4-5754c0e4e7a6`).
- `cargo +nightly fmt --all -- --check` initially failed only module declaration order. Formatting-only commit `f6101ab6e870b636fcc0e6a212cf56439290354d` fixes that; the same check now passes (`checks/integration/fmt.log`). Other results are reused: this only reorders independent test module declarations; production source and tests/assertions are identical.

Inherited Cargo settings remain unchanged. This update adds no dependencies or
direct unsafe objects; the indirect §6.4 inventory above is unchanged. New-head
independent review/Safety remain HELD until reported. All previously HELD scope
remains HELD; this is integration evidence, not a new compatibility claim.


## Native composition and refreshed baseline (2026-12-18)

This section supersedes the earlier indirect safety inventory (in particular the
historical statement that there are no project unsafe impls).
Main `805fc99e3aa21e535d4261e0041a30a066767040` was merged in
`5fd88a217`; actual main `078f0ec1494956c34b8e8c3a90bbc59bb585ef80`
was subsequently merged without conflicts in
`15aeb6d0db5e44d40f8d931bee84bfcab9d9eb8d`. No additional semantic conflict
resolution was required. Main adds GEO pattern/count and dynamic target handling;
these integrated paths require current-head checks, not assumptions of parity.

Permanent ordinary-data fixtures in
`crates/modsec/tests/request_body_contracts/native_composition.rs` exercise
Reject/ProcessPartial/exact-limit body submission followed by explicit phase 2,
numeric local MMDB lookup/miss and both detector negative controls, phase-3
message linkage, transaction movement, database owner transfer/worker destruction,
concurrent shared database lookups, copied-result lifetime, and ordinary errors.
These are functional/protective tests, not differential or vulnerability probes.

At `277c83d5adba1225700a188f58b7f217524dafd3`, job
`job-0000000000004885` measured each command separately:
- `cargo test -p modsec --test request_body_contracts --locked --offline`: 61 passed.
- `cargo test -p modsec --lib --locked --offline`: 329 passed (plus subprocess cases).
- `cargo run -p modsec --example three_transactions --locked --offline`: passed.
- `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed.
- `bash verification/request-reject-phase/sanitizers/run.sh /tmp/t2779-checks/sanitizers`:
  three native_composition tests passed with GCC ASan+UBSan instrumentation on
  the Geo and detector C bridge archives, runtime linkage and archive/executable
  symbol evidence. No diagnostic observed. Rust itself and the system
  libmaxminddb are not instrumented; no TSan/Miri claim is made.

Raw check logs: `checks/native-composition/`. Complete sanitizer/raw archive:
`4789de4b-fd11-40b9-b28d-f975ae4bf22c`, SHA256
`9f50d5beb619cd21ba313c94b0327ef213a8f755af232f36ce1c6d3be90cff6f`.
Current integrated revision requires fresh checks; earlier successes above are
not reported as executions on the newer merge.

Clean locked build at `15aeb6d0db5e44d40f8d931bee84bfcab9d9eb8d`:
`create_container(clean=true)` returned initial checkout `277c83d5`, no
preheat/shared sccache. Applied `git diff --binary 277c83d5 HEAD`
(SHA256 `5f96882d87f2fb55dfe43040c2af78720717efdf3000f35c939f2c809e9acfc3`).
Transferred offline source-only `cargo vendor --locked --offline` archive
SHA256 `175a9e68c18b1e3213cec725c4b3bc0018bf3f7c78f793112993fc763ef262ab`.
Ran `cargo --config 'source.crates-io.replace-with="local-vendor"' --config
'source.local-vendor.directory="/tmp/t2779-final-vendor"' build -p modsec --locked --offline`:
passed. Raw `checks/native-composition/clean-build.log` and artifact
`7c89b7e7-fb27-448f-8164-276ab67bb38c`. Inherited Cargo flags preserved.
No dependency addition/upgrade or lock change in this slice (§6.2).

Complete §6.4 inventory for the current slice:
- Direct: no added/modified unsafe functions, blocks, or impls.
- Indirect safe wrappers containing unsafe: `modsec::detector::detect_sqli`,
  `modsec::detector::detect_xss`; `modsec::geo::GeoDatabase::open`,
  `GeoDatabase::lookup` (native call and field-slice copy), and
  `<GeoDatabase as Drop>::drop`.
- Indirect unsafe impls: `Send for GeoDatabase`, `Sync for GeoDatabase`
  (no generic parameters). New submission can feed the existing operator route;
  configured rules/database may be shared, and transactions moved between threads.
- ABI/native dependencies: `detector_abi.c::{modsec_detect_sqli,modsec_detect_xss}`
  with pinned libinjection; `geo_abi.c::{modsec_geo_open,modsec_geo_lookup,modsec_geo_close}`
  with system libmaxminddb 1.12.2. No contracts/layout/ownership changes.
  Other dependency-backed operations expose safe Rust interfaces, not additional
  project-written unsafe objects.

Independent current-head Safety and both reviews remain HELD until reported;
author sanitizer/functional runs are not independent safety conclusions.
Previously excluded scope and the overall §5.5 gap remain HELD/PARTIAL.

## Main reconciliation (2026-12-18, 7c9afeb7)

Merged actual main `7c9afeb7a35839980eb7bf6f834360c0078a5de4` in
`d1e509940c493fa7c5785a8cee53634b7de4def8`. The only textual conflict
was the shared request-body test entry point; all three host_attachment,
reject_submission and native_composition modules are retained. Production
compile/evaluate state plumbing merged without textual conflicts. Current-main
appended-argument, multiMatch, ctl and host-attachment changes are preserved.

Integration inspection found submission's late-call guard did not cover
`evaluate_logging` in Off mode. The new public-API regression reproduced
acceptance after that call (before log in checks/main-reconciliation); the
documented API instead promises a typed TooLate error. Submission now uses the
same invocation counters as current-main host attachment, in addition to its
existing guards. Regression spans On/DetectionOnly/Off and body, response
headers/body, logging and logging-evaluation calls; failure must leave the body
absent. This is lifecycle validation, not a new reference equivalence claim.
No dependency/lock or unsafe contract changes; the complete inventory above
remains applicable. Fresh integrated checks and independent review/Safety are
HELD until their actual results are recorded. Previously excluded scope remains
HELD; the overall gap remains PARTIAL.

## Current-main reconciliation and measured checks (2026-12-18)

Integrated actual main f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284 in
029c3611e4a1d9a39caa06d34996facbaf6ef8b6. Two textual conflicts were resolved
by preserving both independent scalar producers: state.rs retains
inbound_data_error and urlencoded_error methods; variables.rs retains both
selector arms. No projection/form producer rewrite. Then integrated actual main
18cdda9eef2608c349c956f50ba6fffc28e1704b without conflict in
da68e799e359c2d2bd22767735952fa73283be0d; its audit serialization is unchanged.
No dependency/lock changes or new unsafe objects. Complete indirect inventory
above remains applicable.

Job job-0000000000004928 at 029c3611 passed body70, lib331, messages295,
example, Clippy and fmt separately. An extra invocation of the removed
phase_diagnostics test binary failed before execution; its suites are grouped in
message_logging and already ran there. This is a command-selection error, not an
engine failure. Preserved error: checks/current-main/removed-target-error.log.
Corrected selector ran first in job-0000000000004930 at da68e799:
- cargo test -p modsec --test message_logging ctl_rule_engine --locked --offline:
  6 passed (289 filtered).
- cargo test -p modsec --test request_body_contracts --locked --offline: 70 passed.
- cargo test -p modsec --test message_logging --locked --offline: 295 passed.
- cargo test -p modsec --test audit_harness --locked --offline: 78 passed.
- cargo test -p modsec --lib --locked --offline: 331 passed plus subprocess cases.
- cargo run -p modsec --example three_transactions --locked --offline: passed (§2.1).
- cargo clippy -p modsec --all-targets --locked --offline -- -D warnings: passed.
- cargo +nightly fmt --all -- --check: passed.
Raw logs: checks/current-main/. Archive e75b2e9c-31fb-4fec-928e-1c8e80b44655,
SHA256 a0b096ee9d6ea840bfa01135dca0a1ea3a854311e27733854f81307edb1c462b.
Earlier workspace results remain limited to their recorded revision; no fresh
workspace execution is claimed here. Changed/affected suites were rerun.

Clean build: create_container(clean=true), initial checkout 029c3611, preheated_from
null, no shared sccache. Applied binary source delta from that checkout to
da68e799 (SHA256 499667903697c256cbe304e8b3883f6afbcbb0d0cdc8d0c3ddb08e58d4f3d624).
Transferred source-only cargo vendor --locked --offline archive (SHA256
aba17b3ef06506476ccb3beefeee7e061b4088caf7fb9941453ffe3cb07b8599).
Command: cargo --config 'source.crates-io.replace-with="local-vendor"' --config
'source.local-vendor.directory="/tmp/t2779-vendor-final"' build -p modsec --locked --offline.
Passed; clean-build.log records compilation. Inherited Cargo settings retained;
no target deletion or global lint override.

Reference rerun: job4928 compiled native.cpp using the run.sh g++ command and
ran its same five controls/ordinary fixtures against unmodified runtime
ModSecurity v3.0.17; all exited zero. Raw native-*.log files here preserve each
call, retained bytes, intervention and associated phase messages; source,
configuration, raw inputs and normalization limits remain as above. These are
author measurements, not independent confirmation or new streaming parity.

Dedicated Safety's latest c0c53afe report (review 6406522183) still marks Geo
evidence insufficient. This is an unresolved gate, not superseded by author
tests. Both independent reviews and Safety must assess current published head;
merge remains HELD. General §5.5 status stays PARTIAL and every previously
excluded scope remains HELD.
