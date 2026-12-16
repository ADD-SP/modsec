# T-1745 paired participating-design measurements

## Decision-relevant finding

The existing first correction at **eb2212d7cb3381b229becab2b18a5de501148d6a** removes every composed-route message line/source discrepancy observed in the supported cases of this archived matrix. On this scope there is **no measured residual motivating an additional general mapping layer**. This is not proof that a mapping layer could never be needed elsewhere. It does not justify silently accepting currently unsupported continuation syntax or establish byte-range/error-location fidelity.

Compared actual public Rust execution at exact before **40053c237bb0751ea4a1d1b4020f764e2fd68432** and after **eb2212d7cb3381b229becab2b18a5de501148d6a** with my already measured unchanged native v3.0.17 outcomes (artifact bd2b0740-a690-4d7f-8308-8e8d4b27d0dc). Native was NOT rerun. This is participating Designer evidence, NOT independent verification or a merge decision. No product repository files were edited. Scratch client and scratch checkout example only.

## Measured results

Final runner: **144 Rust process executions**, 72 per revision (12 configurations × shared/path origins × composed/legacy/stream loaders), all exit 0. Each revision has 54 accepted configurations and 216 fresh transactions; all accepted calls to `process_connection` and `process_request_headers` returned `Continue`. Rejected configurations deliberately return runner exit 0 while printing typed error details, so process status alone does not imply acceptance. Host callback tuples were asserted equal to retained rule/message/logdata tuples in exact occurrence order in every accepted transaction. Read actual compile-time `CARGO_PKG_VERSION` (0.1.0), declared revision, enrolled rule metadata/origins, retained contexts and actual public host-log delivery, not reconstructed expected execution.

Same physical `t1745-native/fixtures/*` files, read in the same sequence from the archived `commands.json`, from cwd `/tmp/paired/t1745-native`. No regenerated or rewritten test inputs. Origin mode `shared` gives every independent load unit the identical `repeated-fruit.conf` label; `path` uses each relative fixture path unchanged. Inputs: MANGO, LYCHEE, GUAVA, MANGO; URI `/fruit?fruit=%20MANGO%20`; version `1.1`; synthetic connection addresses/ports retained from native. No sockets, traffic, headers/body, response processing, intervention calls, external configs or audit sink.

For composed route, before agrees with native in 12/24 complete observed configuration records; after agrees in **22/24**. Of the latter, 20 are accepted supported configurations, and 2 are explicit same-unit duplicate-default rejections. The other 2 are the known continuation rejection: native accepts but composed/legacy reject split rule syntax explicitly. General stream loader accepts that continued rule and agrees with native at line 2 on both revisions.

Concrete first-MANGO public message observations (`id / msg / data` unchanged between versions):

|Case|Native line(s)|Before composed|After composed|
|---|---|---|---|
|minimal, repeated shared origin|2|3|2|
|minimal, distinct file paths|2|2|2|
|minimal joined, either origin mode|2|3|2|
|early-late, either mode|2,4|3,4|2,4|
|comments/blanks, either mode|4,9|5,9|4,9|
|CRLF, either mode|4,6|5,6|4,6|
|no trailing newline, shared origin|2|3|2|
|no trailing newline, distinct paths|2|2|2|
|default first/last/around/after, either mode|3,4|3,4|3,4|

Primary MANGO is `1739101 / minimal-MANGO / MANGO`; exact repeated fresh MANGO is identical. LYCHEE/GUAVA emit no records. Before-default execution is real, not just enrollment: early `1745101 / early-MANGO / MANGO` then later `1745102 / late-mango / mango`, likewise before/after and CRLF labels, with actual ordered HOST and RETAINED output. Repeated origin names do not collapse independent units. `defaults-around` and `defaults-after` accept through composed but legacy and general stream reject multiple defaults (same on both revisions); exact joined duplicate rejects through every route. See `SUMMARY.md` for all 24 configurations and `normalized.json` for all actual per-transaction lists. Before/after legacy and stream observations are exactly unchanged over this matrix.

## Reproduce

Archive layout: `evidence/` contains new Rust client, fresh runner/normalizer/reproduction shell sources, exact lockfile, manifest, raw build/run output, command index, fixture hashes and normalized outcomes. `t1745-native/` is the source/text-only subset of the original native evidence, with **unchanged exact fixtures, C++ client source, original command index, all original raw outcomes and native metadata**. Old REPORT.md describes the original artifact and refers to its executable and helper scripts; these are intentionally omitted here. The new report is authoritative for this paired run.

From an unpacked root, with a local repository that contains both exact commits and the reference image's cached dependencies:

```sh
# Inspect the source first. No archived executable is supplied or executed.
sh evidence/reproduce.sh /workspace
cat evidence/SUMMARY.md
```

This uses `git archive` to isolated `before/after` directories, copies the identical inspected `client.rs` as scratch `examples/t1745_measure.rs`, and executes the following separately for each version (full SHAs in reproduce.sh):

```
MEASURE_REVISION=<exact-sha> CARGO_TARGET_DIR=<root>/target-<version> RUSTFLAGS='-D warnings' cargo build --offline --locked -p modsec --example t1745_measure --manifest-path <root>/<version>/Cargo.toml
python3 evidence/run-paired.py
python3 evidence/normalize.py
```

Distinct physical Cargo targets, same dev profile, stable rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, Linux x86_64. Both source `Cargo.lock` hashes are `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`. Only allowlisted versions/paths/settings were collected (`metadata.txt`). Full product source is identified by exact git SHAs, not vendored into this client evidence archive; reproduce.sh exports it locally, no network.

To separately reproduce native (NOT part of this new paired execution): inspect `t1745-native/client.cpp`, compile with `c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o <new-local-client>` in that directory, then use each exact mode/file sequence from `commands.json` with that newly compiled client. Native version, component versions, paths, source checks and original commands/outcomes are retained under native raw/. No archived script or executable was executed for this work.

## Checks and limitations

- Build: both exact revisions, offline locked, `RUSTFLAGS=-D warnings`, example target, passed. Initial full builds and subsequent client-version-output rebuilds each passed; logs separate. Rebuilds changed client version reporting to compile-time Cargo metadata; no product edits. Final raw outputs/commands correspond to the final client.
- Test: 144 public client runs and host/retained order assertions passed; normalization passed. Not cargo unit/workspace tests, not independent verification. Counts cover final matrix only, not smoke runs or a previous run before the client metadata improvement.
- Clippy: not run (not assigned).
- Formatting: not run (scratch measurement client, no PR source edits).
- Initial normalizer assumed shared/path status equality; this was falsified by a real before-revision distinction. Fixed presentation to separate rows; retained failed diagnostic `raw/normalize-initial.stderr`; successful normalizer is final source. No engine rerun was required for this presentation correction.
- Initial non-counted smoke piped the before primary output to `head -20`, causing stdout broken-pipe printing panic in the client. Final runs capture complete stdout/stderr without pipes and all exit 0; no semantic engine failure inferred from that harness error.
- Normalization removes only language-specific output framing and unrelated enrollment/phase diagnostic lines; preserves acceptance, transaction index/method, ordered host id/msg/data and ordered retained id/source/line/msg/data. No removal of differing source or line. Native integer stage returns vs Rust structured outcomes remain raw, not byte-identical cross-language returns. Error wording/locations are retained raw; accept/reject is the normalized error comparison. Thus table equality means these specified observations, not full §5.3 equivalence.
- Native host source/line is available; Rust public host-log event lacks source/line, so context attribution is read through retained transaction contexts and compiled rule origins. Native/Rust host tuples are separately preserved. No product instrumentation or private state read.
- Continued syntax is an existing explicit method-unit subset limit, not fixed here. No byte-range oracle, arbitrary transformations, later phases, concurrency or unsafe evidence. Lowercase/trim controls do not prove transform multiplicity or order because these transforms commute/idempotently compose on these inputs.
- No dependency changes. Reused native offline source/license/shipped-release-note provenance checks; no current online advisory query, cargo audit/deny, or security behavior testing. No environment dumps, credentials, caches, binaries or object files in this archive.
