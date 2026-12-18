# T2888: actual configured audit subjects

Author evidence, not independent verification, full compatibility, §2.2 completion,
or Gap closure. Base: `960803a7f` (verified parent of implementation commit).
Implementation: `b3c508ae96afeb960205a39905b8855a125a53ed`;
final scoring: `7b6ba7a2add39858cdfabdbfc9ed5231641d6b51`.
The Rust binary is identical across these revisions (manifest SHA-256 retained).

## Design and scope

Read the current public configured-audit writer, replay client, pristine upstream
REG harness and prior T2812/T2843 evidence. Choose the audit channel first: the
existing public `RuleSet::with_configured_audit` can expose real configured output
without changing production code. No RegState, production audit implementation,
dependency, lockfile, upstream source/input/expectation or instrumentation changes.
State/audit overlap owners were contacted; this change remains verifier-only.

`--ordinary-audit` selects eight manually screened unchanged ordinary originals:
`auditlog.json#5-9`, `issue-2000.json#1`, `issue-2196.json#1`, and
`action-ctl_audit_engine.json#1`. These use ordinary synthetic local requests,
logging/ctl/match metadata, not exploit, bypass, stress, malformed-body, hook,
remote-resource, XML or multipart probes. The pinned archive is verified; each
side runs in its own disposable root with network creation denied. Actual audit
path comes from the public engine configuration, not expected text. The Rust
client explicitly authorizes configured output beneath `/tmp` only in this mode.
Legacy selections remain unchanged. This is a bounded execution mode, not an
admission sandbox for arbitrary rules.

Capture exact file bytes after execution. Missing file is separately recorded
from existing empty file; both yield upstream ifstream's empty predicate subject.
Keep real initialization/runtime diagnostics and typed engine failures separately.
A public serializer with synthetic context remains a labeled candidate only and
never supplies the actual-file assertion subject. Missing/duplicate/corrupt frames
or effects are faults, not empty files. Even after a typed logging failure, score
the original audit predicate against the reliably captured file and retain the
incomplete phase sequence separately; a predicate pass does not erase that error.
No normalization or transaction-ID merging is applied. Full semantic audit
comparison stays HELD; raw equality alone does not imply compatibility.

## Actual results

All 780 inventory records retained; eight paired executions, no tool faults;
772 unexecuted originals remain HELD. All eight native original audit predicates
pass. Rust: **one passes, seven fail, none held** on actual file subjects:

| Originals | Native file | Rust file / execution | Original audit result N/R |
| --- | --- | --- | --- |
| auditlog #5-9 | Nonempty | Existing empty; typed logging `ConfiguredAudit(UnavailableRecord)` | pass/fail (5) |
| issue-2000 #1 | Nonempty | Existing empty; same typed logging failure | pass/fail |
| action-ctl_audit_engine #1 | Nonempty | Absent; phase sequence completes | pass/fail |
| issue-2196 #1 | Existing empty | Existing empty; phase sequence completes | pass/pass |

These are preserved observations, not root-cause equivalence claims. The six
logging errors are engine failures, not process faults or unavailable capture.
The ctl result additionally retains the supplemental serializer's UnsupportedSection(C)
diagnostic, which is not itself a configured-writer error. Server-error rendering
is still unavailable on Rust; no production formatter was invented. Original
debug assertions and other observables keep their prior contracts. All raw phase,
message, input, configuration, original expected objects, diagnostics, headers,
bodies, association and file-effect evidence remain in `paired-evidence.tar.gz`;
`case-index.json` indexes the eight audit predicates and execution results.
Do not infer full §5.3 coverage, full audit compatibility or suite completion.

## Reproduction and evidence

Use the offline Appendix A image (root/chroot and libseccomp required):

```sh
git checkout 7b6ba7a2add39858cdfabdbfc9ed5231641d6b51
export CARGO_NET_OFFLINE=true
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-audit \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-audit-new
# Expected exit 1: scored original failures, not a tool fault. Output must be new.
```

Archive SHA-256 `741050c91f0bb470cd222348b8dd38f093e6e753aec521dfdbd26b96addd45cb`.
Compiled clients omitted; source, hashes, exact original inputs/frames, versions,
linkage, allowlisted environment and build commands are in the archive manifest.
Pristine runtime reports 3.0.17; official archive hash is Appendix A's pinned hash.
No live server or external traffic. Do not run complete-inventory mode under
this task's restricted input scope.

## Checks (command, revision, configuration, scope, outcome)

All Cargo commands use `CARGO_NET_OFFLINE=true`, inherited Cargo/RUSTFLAGS and
`--locked`. `checks.tar.gz` retains logs; job `job-0000000000004999` at b3c508ae
ran the commands below independently of the local development invocation:

- Build: `cargo build -p modsec-reference-regression-replay --locked`, b3c508ae,
  affected client, PASS. Additional clean no-sccache container build PASS;
  `clean-build.log`. Its initial checkout was base 960803a7f, then exact current
  crate/client/manifests copied (client SHA-256
  `cd6a595083538661f735b2daf47f4809e01c96f7fb792a25573026383597278b`).
- Tests: `cargo test -p modsec-reference-regression-replay --locked`, b3c508ae,
  10 Rust client tests, PASS.
- Regression: `cargo test -p modsec --test phase1 --locked`, b3c508ae,
  131 tests including §2.1 reusable-rule transaction isolation, PASS.
- Python: `python3 -m unittest discover -s verification/modsecurity-regression`,
  b3c508ae, 66 tests PASS; final scoring change 7b6ba7a2, 67 tests PASS.
  Known-answer controls cover actual two-engine output versus synthetic candidate,
  absent/empty/binary files, missing/duplicate/corrupt capture, engine-failure
  predicate pass/fail, and existing wrong-status/process/PCRE/isolation controls.
- Clippy: `cargo clippy -p modsec-reference-regression-replay --all-targets --locked
  -- -D warnings`, b3c508ae, PASS.
- Format: `cargo +nightly fmt --all -- --check`, b3c508ae, PASS.
- Actual originals: reproduction command, 7b6ba7a2, eight pairs, exit 1 as above.

Later changes after b3c508ae affect Python scoring/tests only; Rust checks remain
applicable. No engine code changed, so full workspace rerun is not claimed.
No dependency versions introduced/upgraded (direct/transitive/build/dev), so §6.2
age admission has no new objects. Existing dependencies remain pinned.
No new or modified Rust unsafe objects. New calls authorize the existing safe
configured writer; its implementation and audit formatters contain no Rust unsafe.
Existing operator FFI is unchanged; affected call paths use existing legal local
inputs. Independent Safety must assess indirect scope, including existing Python
ctypes isolation/libseccomp calls; this author statement is not §6.4 clearance.
No new Miri claim or coverage threshold claim; final-acceptance coverage is not
measured by this bounded tool change. Gaps remain open pending independent work.
