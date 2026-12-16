# T-1869 / PR #937 participating-designer paired measurements

This is author-side measurement evidence, NOT independent verification, review, safety evidence, or a merge decision. No repository files were edited. All configs are newly generated harmless local fruit-label fixtures. There was no network traffic, external Include, real ruleset, instrumentation, attack, vulnerability research, or disruptive action.

## Reproduce and locate inputs

Extract the archive so this file is `/tmp/t1869-evidence/README.md`. In a local repository containing the two commits, run `bash /tmp/t1869-evidence/commands.sh`. Offline cached Cargo dependencies and the installed reference development library are needed. Scripts write only their own `/tmp/t1869-evidence` and `/tmp/t1869-build` trees. The script uses `git archive` into scratch; no checkout edits. The temporary Rust example is an ordinary public API client, not product code.

Exact minimal input: `/tmp/t1869-evidence/fixtures/exact-harmless-lf/root.conf`, containing `Include empty.conf\r\nInclude terminal.conf\n`. Its `empty.conf` is `# harmless comment\r\n`. The terminal child is exactly `SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  "@streq GET" "id:76212,phase:1,pass,log,msg:'feijoa-95!"` with physical EOF immediately after the double quote. `exact-harmless-crlf` changes only the continuation ending to CRLF. The ordinary-comment pair is also present. `manifest.json` records every source's hex bytes, hashes, config input path, and hit method; `src/generate.py` regenerates all files byte-for-byte. Fixtures use relative local Includes only.

Native client command for the minimal input: `/tmp/t1869-build/native /tmp/t1869-evidence/fixtures/exact-harmless-lf/root.conf GET`. Rust counterpart: `/tmp/t1869-build/after/target/debug/examples/ancestry_evidence` followed by the identical input path and `GET` (or `before` for baseline). For other cases use the input path and method recorded in the manifest; most use PUT. Both clients create three fresh transactions: hit, POST miss, hit, URI `/orchard`, request-header phase only. Native `processURI` receives URI, method, version in that order. All actions are pass/log and benign TX assignments.

## Versions and scope

- Rust before: `68004842b952cd1e899bf5acdd670fe30ef3293b`, the task's actual base (not moving PR metadata). Rust after: `ebd2a4944cf974ecca9f1bed0858bc47e5c92e96`. No claim of replaying unavailable historical c99a0014, 49b00c41 or 167db8bb in this measurement.
- Public unmodified installed ModSecurity v3.0.17: `pkg-config` reports 3.0.17; every native stdout includes runtime `whoAmI`. Reference archive hash matches Appendix A: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. `environment.txt` records compiler versions, reference link resolution and allowlisted optional-component settings, not a full environment dump.
- `Cargo.lock` is unchanged between snapshots and included. No dependency addition/update; no new registry-age admission claim needed. Sources/licenses checked locally: workspace Apache-2.0; reference LICENSE Apache-2.0; installed source CHANGES v3.0.17 lists published GHSA fixes, excerpt in `local-source-license-advisories.txt`. No network advisory refresh, cargo audit or cargo deny was performed; no comprehensive advisory-clear assertion.
- Build: both `cargo build ... -p modsec --example ancestry_evidence --locked --offline` succeeded, as did the C++17 pkg-config build. Raw build stdout/stderr retained. These are client execution measurements, not cargo test/workspace/Clippy/fmt runs. No claims of those separate checks.

## Results

60 configurations: 58 accepted and 2 rejected by all three clients. Each accepted config ran three fresh transactions per client (174 per client; 522 total). Every native URI/header return was 1 and every Rust header result was `Ok(Continue)`. Before matched native in 44/60 configurations; after matched in 60/60 for the recorded observations. `summary.tsv`, `comparison.json`, and `raw/*.stdout`/`*.stderr` preserve exact outcomes. `src/validate.py` separately checks admission, phase success, exits, and after equality.

The four exact minimal fixtures all reproduce the regression. In particular native `exact-harmless-lf` rule 76212 message hex is `6665696a6f612d393521220a` (`feijoa-95!"` + LF); Rust before appends an extra CRLF (`...220a0d0a`), while after matches native. The same result occurs with CRLF continuation. This establishes actual native outcomes, not inferred expectations.

Additional scope: 12 sibling controls (continuation LF/CRLF × child EOF/LF/CRLF × earlier Include LF/CRLF), nine exact `elderberry-42!` child/parent EOF/LF/CRLF configurations, 27 deeper `rambutan` child/middle/root configurations, three fully quoted controls and three direct-file `bilberry-7!` controls. Native endings accumulate only the terminal child's physical ending and containing Includes, inner to outer, not earlier unrelated Includes. Fully quoted controls acquire no suffix. All 12 sibling controls differed before and agree after; earlier/multilevel and other controls were already equal in the before run.

Ordinary control declarations remain `apple` (98101, PUT TX.fruit=pear), `plum` (98102, URI match), `readback` (98104, TX match/logdata pear), terminal 98103 (TX.late=medlar). Ordered hit messages are 98101,98102,98104,98103; miss contains 98102 only. Public TX readbacks are pear/medlar on each fresh hit and missing/missing on miss. Exact-minimal configs contain only rule 76212. Source-to-rule mapping follows generator and manifest; no declaration is silently omitted.

Unknown action and a terminal label followed by another declaration are rejected. Native identifies the child file and line and expected action; Rust identifies the child file/line and `unsupported action unknown` or `invalid action list`. Error wording and internal columns are not equated. Raw native error text is hex encoded, Rust includes Display hex plus structured Debug.

## Normalization and limitations

`MSG` records encode retained rule id/message/logdata as lowercase UTF-8 byte hex; `VALUE` encodes public TX values, preserving missing versus present-empty. Comparison only normalizes native load count versus Rust acceptance and phase-success encoding. Native phase returns and URI returns remain raw. No timestamps or transaction IDs are needed: each raw output's TX 0/1/2 maps to that client's fresh transactions in order. Native host log callback is silent; public retained `m_rulesMessages` (`m_rule.m_ruleId`, `m_message`, `m_data`) is observed, not server/audit log formatting. Rust None logdata is normalized to native empty string; this is not proof of absent/empty equivalence in other contexts.

No memory Include, joined-file suffix/control/comment deltas, phase 2/body/response, persistent state, general loader/error equivalence, or full audit/server logs were tested. Those earlier gaps stay open; no shared root cause or global compatibility is asserted. No official unit/regression/CRS suites were run. Results apply only to these exact snapshots, configs and observations.

§6.4 affected inventory for this work: no project production changes, no added Rust unsafe or FFI wrapper. The relevant production patch is safe Rust ancestry traversal (saved in `production-scope.patch`); the scratch C++ reference client is not a production wrapper or a Safety report. Independent final-head scoping remains the author/reviewer responsibility.

Archive is source-only: clients, executable shell script, generator, literal fixtures, lockfile, raw text observations, bounded provenance, and hashes. No binaries, object files, target directories or dependency caches are included.
