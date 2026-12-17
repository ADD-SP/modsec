# Participating paired measurement — T-1981 / PR #979
Executed afresh 2026-12-16 19:13 UTC in disposable scratch.
This is participating measurement only: NOT independent verification, review,
merge approval, official-suite evidence, acceptance or security work.

## Exact subject
Requested and actually executed product revision:
b71c79582008b1ff826c77d2c79aa8cb50863f40
Fresh scratch container initially held c49801711ade472399448be58fc64f975a21b1a3;
git cat-file confirmed requested object, git checkout --detach selected it.
git rev-parse HEAD printed b71c795... before and after execution.
Initial git status was clean; only temporary example paired1981.rs added.
No product or primary-checkout edits. The measured revision is NOT represented
as covering newer c498017... or moving main.

## Source and data provenance
Read all of public PR #974 comment 7782164662 using read_discussion; page ended
with next_offset=null. Entire body retained as public-comment-7782164662.md.
The clients and four configs/three TSVs were extracted verbatim from that
inspected public source appendix, not downloaded executables or saved artifacts.
Public client source inspected before compiling; only finite local fruit-label
pass/log rules, no intervention API, traffic, instrumentation, official fixtures,
credentials, real policies, unsafe probes or external effects.
Native calls installed unmodified public v3.0.17; Rust calls public API.
Each pair reads the very same physical config and TSV path, byte-for-byte.
Input hashes are in input-sha256.txt. Both fresh clients rebuilt from source.

## Commands and environment
commands.txt records actual checkout/build/run commands. origin.txt records
allowlisted versions and source-tar hash. RUSTFLAGS='-D warnings', --locked,
default Cargo dev profile, normal cached build (not claimed cache-free).
Native g++ -std=c++17 and pkg-config include/link flags; installed runtime
printed ModSecurity v3.0.17 (Linux). Source-tar SHA matches Appendix A.
Native feature header exposes MSC_WITH_CURL=1; optional components not exercised.
An initial optional header lookup used nonexistent top-level config.h; corrected
to src/config.h. That lookup has no bearing on successful client builds/runs.
No full environment/cache/credential settings collected.

## Actual newly observed results
All five paired invocations succeeded with matching exact ordered CASE, STATUS,
MSG rule-ID/message/logdata vectors:
selected 10/10, disabled 10/10, original minimal 3/3,
original minimal-disabled 3/3, isolated minimal absent 1/1.
27 row executions including the deliberate one-row repeat (not 27 distinct
random inputs). No observed mismatch in this finite measured matrix.
All native P1-P5/connection/URI/append results 1; all Rust P1-P5 Ok(Continue).
Actual statuses agree 200/204. Loading accepted both sides (2/1/10 rules).

Original minimal absent and explicit-empty:
MSG 984321 direct zero DATA 0
MSG 984322 macro DATA len=[0]
Unselected minimal absent: only 984322 macro DATA len=[].

Selected absent 200 and fresh absent 204 (after explicit fruit rows):
987504 empty body=[], 987505 zero4 0, 987509 zero5 0,
987510 finish len=[0] / label=[empty] body=[] len=[0].
Explicit-empty agrees, including fresh 204.
Positive apricot with declared length 99 emits 987503, 987506 seven4 7,
987508 label-apricot and final body/label apricot length 7.
Negative nectarine with declared length 7 emits 987507 nine4 9, no apricot,
route or TX label match; final body nectarine length 9.
Access-Off all rows: no body/length rules, empty length macro.
Access-On unavailable MIME/missing MIME rows: empty length macro.
Rule IDs, contents and ordering are retained, not only equal return codes.

## Normalization and limits
normalize.py retains CASE/STATUS/MSG lines exactly and in order, dropping only
different version/load and phase-return presentation and Rust-only host views.
Checks loading accepted and all applicable phase returns separately.
Raw stdout/stderr and normalized outputs for both clients are retained.
Each configuration uses a single ruleset, fresh transaction per TSV row; no
persistent collections. No body submitted when absent; explicit-empty appends/
submits zero bytes. Same stage order P1,P2,headers/P3,optional body,P4,P5.
Rust public host absent-versus-empty assertion passes; this is Rust-only,
not a native pointer/ownership equivalence claim. No observer comparison,
audit-output comparison or broad semantic completeness claim.
Historical pre-fix observations are solely the separately labelled public
comment, NOT fresh pre-fix execution in this run.

## Separate check accounting
Native client build: passed (logs native-build.stdout/stderr).
Rust client build at exact measured SHA: passed with locked dependencies,
-D warnings (logs rust-build.stdout/stderr).
Paired executions: passed (per-pair raw stdout/stderr).
Targeted/workspace/official tests: not run for this measurement.
Clippy: not run. Formatting: not run. No dependency admission or §6.4 claim.
No dependency changes or product changes. Source-only evidence bundle:
no binaries, saved executable artifacts, credentials or full environment.
