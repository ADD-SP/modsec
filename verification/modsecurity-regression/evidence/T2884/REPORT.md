# T2884: original REG State reconciliation and RESOURCE member keys

Author evidence only. Rapid iteration; **§2.2 remains unmet. No Gap is closed.**

## Design and bounded change

The assigned base is `960803a7f41c46230d80b8ed88a07e58c821bc21`, containing
merge commits `2fb8a5031` (#1383) and `765d0179f` (#1384). Before touching
production, the existing confined paired runner reexecuted exactly the same 16
admitted T2856 originals. Eleven completed and five retained typed State errors.
The production repair is limited to RESOURCE key expansion. It admits named
ARGS/ARGS_GET/ARGS_POST/REQUEST_COOKIES references with either separator, reuses
ordinary RHS request-member lookup, and appends expanded bytes once. Previously
a family allowlist rejected these supported request values before lookup;
header/TX substitutions also underwent an unnecessary second macro pass.
Missing members select the existing empty key. UTF-8 key conversion and structured
errors stay at the evaluator boundary. Binding activation order is unchanged.
Other scalar/family macros remain outside the bounded implementation and error.
No new API, dependency, lockfile, FFI contract or unsafe object is introduced.

Production/test commit: `10983c9d4` (full SHA available in Git); measured replay
source checkpoint: `095a65318356353a86d3dc32035d78d6eaf70742`. The production
code and Rust tests remain identical after that checkpoint. Later changes only
improve the local probe verdict controls and add documentation/evidence.

## Actual original outcomes

`originals.jsonl` preserves per-original source hashes, before/after phase
completion, nested typed errors and every original assertion check. All 16 native
original assertion aggregates pass. Rust after repair: **14 complete all phases,
2 held on State errors**, with no process/harness fault. All 14 complete originals
fail original debug predicates; they are not counted as passes or silently waived.

| Original ID | Before repair | After repair |
| --- | --- | --- |
| action-setrsc.json#1 | State InvalidMacro REQUEST_COOKIES | completes; debug predicate fails |
| collection-resource.json#1/#2 | State InvalidMacro ARGS.resource | completes; debug predicate fails |
| action-skip.json#1/#3 | completes | completes; debug predicate fails |
| issue-1831.json#3 | completes | completes; debug predicate fails |
| collection-tx-with-macro.json#2 | State InvalidName expanded TX destination | same error; later phases held |
| variable-RULE.json#7 | State InvalidMacro RULE.msg (IP assignment) | same error; later phases held |
| variable-TIME.json#1 | completes | completes; debug predicate fails |
| variable-TIME_DAY/HOUR/MIN/MON/SEC/WDAY/YEAR.json#1 | completes (seven originals) | completes; debug predicates fail |

The jail records the identical actual `/usr/share/zoneinfo/UTC` TZif bytes for
both clients, SHA-256 `8b85846791ab2c8a5463c83a5be3c043e2570d7448434d41398969ed47e3e6f2`,
with `TZ=UTC`. No original or expectation was rewritten. The other 20 historical
incomplete cases and four external-resource cases were not executed. The runner
indexes all originals but only executes the admitted 16; no fixture network
traffic, credentials, hooks or reference instrumentation was used.

Completion is not full compatibility. Original diagnostic predicates remain
unmatched; the adapter does not implement native-compatible Rust debug rendering.
Full persistent collection enumeration, expiration, capture, server rendering and
audit equivalence remain outside its contract. Existing bounded metadata/phase
snapshots and available host channels are retained in the raw records without
turning omissions into equality. The two remaining production errors are not
merged into the diagnostic/adapter limitations.

## Synthetic regression and tool controls

Eight local synthetic pairs exercise dot/colon argument and cookie keys,
last duplicate values, missing keys, existing header keys, and literal macro
bytes in values. Both public APIs actually produce status 418 in all eight,
only after switching back to the expected key and reading its stored fruit value.
The literal-value case uses a header and cookie containing `%{TX.inner}` with
TX.inner set to a different ordinary label, distinguishing single-pass behavior.
The Rust regression also asserts actual host-visible key spelling, cross-
transaction store visibility, phase-two form snapshots, empty values, malformed
references and non-UTF-8 key errors. The affected integration target runs 124
tests, including the four new tests; all pass.

The temporary probe's seven KAT/fault controls test wrong status, missing side,
load/phase errors, incomplete execution, process failure and harness holds. These
controls ran successfully. `reproduce.py` is a targeted public-API probe, not an
all-channel equivalence tool or random generator. Its README supplies commands.
Native uses the existing unmodified v3.0.17 public-API client and local library;
original-run manifests retain runtime/build versions, source archive hash,
linkage, commands, frames and source snapshots.

Initial local mistakes are preserved rather than hidden: the first Rust error
assertions used the wrong module path (compile failure, then fixed); the first
synthetic probe attempted writes in the binding action list before the pending
key became active (both clients returned 200, then the write moved to a later
rule). The initial status-only probe was replaced by explicit execution/phase
and process controls after inspecting the actual public projection shapes.
Final probes return success; original paired runner correctly exits 1.

## Checks and safety boundary

- Affected first: `CARGO_NET_OFFLINE=true cargo test -p modsec --test collection_state --locked --offline`: 124 pass.
- Clean affected build: `CARGO_NET_OFFLINE=true cargo build -p modsec --locked --offline`: pass in clean scratch `7071c6a3-9aaf-485c-8b43-82e1fa7463d2`, no preheat/shared sccache. Initial offline resolution lacked json-event-parser; copied only the local public Cargo registry index/cache/src archive and reran successfully, without enabling network. Scratch base was the assigned base with the exact measured state.rs copied in (SHA-256 `d5e2fd63b68d093683a04823386a7e9b1b405b1fba80aad43e65d6b5e1fbaac3`); that is the only changed production file. No routine target deletion.
- Workspace tests (including §2.1), Clippy and nightly format: final separate check records are appended with background-job evidence before publication.
- Dependencies: none added/upgraded; Cargo.lock unchanged, so no new §6.2 age admission.
- §6.4 author scope assessment: zero newly added/modified project unsafe objects. Reachable new branches are byte-valued argument/cookie snapshot resolution through `state::TransactionState::expand_bytes_with_request` and `variables::RequestVariables::try_resolve`; they do not call project unsafe functions/impls. Existing header/TX branches retain safe resolution. No FFI lifetime, thread trait or resource ownership invariant changes. Independent Safety assessment is requested; this is not a substitute for its conclusion.
- Coverage not measured in this bounded delivery; no final coverage or complete safety acceptance claim.

## Durable raw evidence

Artifact `9f1c4a4a-6302-43ec-933e-d7831a821310`,
`T2884-paired-originals-and-resource-member-probes`, 923417 bytes,
SHA-256 `f1304e706283770a3fd9633d324c8fd0383e8e0c9381960fc014cbef3ddab98c`.
It contains `/tmp/T2884-before`, `/tmp/T2884-after`, initial and final synthetic
pairs, original input copies/hashes/expectations, exact native/Rust frames,
stdout/stderr, isolation and version manifests, plus affected/clean build logs
and initial failing attempts. No executable from an external artifact was used.
Reproduction commands are in `verification/resource-key-members/README.md`.
English/Chinese user notes: `resource-key-members.md`, `resource-key-members.zh-CN.md`.

## Final author check results

Background job `job-0000000000005002` tested source
`bc2f538fcdd3cd4474072f090d2245fe0036ef9e`; all five commands exited 0.
Inherited Cargo flags were retained and Cargo checks used
`CARGO_NET_OFFLINE=true`. This final update changes documentation only.

| Scope | Command | Outcome | Immutable log artifact |
| --- | --- | --- | --- |
| Workspace regressions, including §2.1 | `cargo test --workspace --locked --offline` | pass | `1f835818-326f-41be-90ed-b4537f992159` |
| Workspace/all targets Clippy | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass | `6f681d18-ca01-499b-b1a6-ca57f4c32586` |
| Workspace formatting | `cargo +nightly fmt --all -- --check` | pass | `ee605619-d035-4793-9dae-5dbcc1c34b4b` |
| Probe KATs/faults | `python3 -m unittest discover -s verification/resource-key-members -p 'test_*.py'` | 7 pass | `8ecd3045-6107-41a1-92b3-a00f228beb3e` |
| Existing adapter regressions | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | 63 pass | `611074dc-4917-493c-abdd-ad4a6e8f0728` |

Machine-readable exit status artifact:
`9b8c47a9-a510-4bc5-b5a6-f6d6d5ddba8f`. The clean affected build is
recorded separately above; the workspace job was a normal cached build/test
environment, not a claim of another clean build.
