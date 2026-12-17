# T-2108 participating-design paired observations (BEFORE)

Author evidence, NOT independent verification or review. Measured 2026-12-17.
Actual task fork from get_task.workspace.base and disposable checkout HEAD:
`cef124f45ffdefb0ed7cd6ecd2f856df14d08414`.
No product edits. Clean source build with locked dependencies, empty target dir,
RUSTFLAGS=-D warnings. Freshly compiled C++ client links installed unmodified
v3.0.17 via pkg-config. Native library itself not rebuilt or instrumented.

## Findings

77 fixed physical configs: all 50 committed #1025 cases (exact input bytes)
plus 27 new ordinary fruit-label controls. #1025 full public comment 7792333817
was read via read_discussion paginated to null and retained here.
Original50: 35 agree; expanded77: 51 agree. Native accepts 61, Rust 35.
All Rust-accepted ordered messages/data/tags equal native. Engine.load_file and
Engine.load admission/projections agree; file-loaded path/line origins equal
native for every accepted case. All six earlier ending counterexamples persist.
New LF4, CR7, CRLF5 and mixed5/9/17-byte open EOF runs: native accepts, Rust
rejects. Native retains literal quote, tabs/spaces and exact ending bytes.
All eight original open-following controls and six new open-middle controls
reject on both. Accepted closed-following controls preserve following peach
rule and origin. Closed CR7 EOF/middle remain native-accept/Rust-reject,
as do three original closed-CR controls. Six original text/quote gaps persist.
Three new mixed5 followed by space/tab/fruit are accepted by native with exact
post-run bytes retained, rejected by Rust; outside pure terminal-ending scope.
No newly swallowed rule observed in BEFORE; AFTER not yet measured.
No broad compatibility or gap closure claim.

Raw outputs are in before/{native,rust,rust-file}.raw; per-case outcomes in
before/comparison.json; exact projection arrays in *.normalized.json.
Each accepted config runs independent OPTIONS, GET, OPTIONS, POST transactions.
Native: all 1464 stage returns=1; processURI=1 (244 calls).
Each Rust loader: all 840 stage returns=Ok(Continue). These are different public
API success conventions, not asserted integer equality.

## Reproduce from source

Extract at /tmp so this directory is /tmp/t2108-evidence. Do NOT regenerate
fixtures between BEFORE and AFTER: both clients read identical files listed in
manifest. SHA256 verification runs before/after. Generator is retained for
byte-identical reproduction, not needed for running preserved files.

    git -C /workspace worktree add --detach /tmp/t2108-before cef124f45ffdefb0ed7cd6ecd2f856df14d08414
    cp /tmp/t2108-evidence/probe.rs /tmp/t2108-before/crates/modsec/examples/t2108_measure.rs
    bash /tmp/t2108-evidence/run.sh /tmp/t2108-before /tmp/t2108-evidence/before
    python3 /tmp/t2108-evidence/compare.py before

Archive contains source/configs/raw observations only, no executable/cache.
Cargo.lock.before fixes Rust dependencies. versions.txt allowlists only compiler,
package/library, kernel, build flags and reference tarball hash. No full env dump.
The first C++ origin lookup failed compilation because fields were private;
replaced with public getFileName()/getLineNumber() and rebuilt successfully.
Failed compile is not a failed behavior observation. Both successful builds and
runs exited 0. No tests, Clippy, formatting, suites or coverage were run/claimed.

## Observation/normalization scope and limits

Public C++ tx.m_rulesMessages via rule_message.h; public Rust tx.messages().
processURI(uri,method,version), URI /pear, version 1.1. No network or intervention
API. Inputs and all synchronous stage calls are explicitly in source clients.
Projection retains LOAD, TX, COUNT, ordered MSG/TAG and ORIGIN records. Strings
are exact hex bytes; origins use public file/line APIs. FILE path is used as case
key; ERROR wording and native/Rust RETURN conventions omitted only from projection
and retained raw. Engine.load has no origin by API; compare labels without origin;
Engine.load_file origin compared separately, not discarded. Rejection equality is
admission only, not exact error wording. Adapter assertions check 77 rows and
agreement between Rust load APIs; they do not assert engine compatibility.
No timestamps or IDs merged. No callbacks/audit destinations, captures, state,
persistence, concurrency, includes, continuations, Unicode, full syntax,
security research, instrumentation or traffic. Fixed benign local fruit pass/log
rules only. This participating Designer does not independently approve the PR.
