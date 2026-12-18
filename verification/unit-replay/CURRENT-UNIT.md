# Current cumulative ordinary UNIT pairs (T-2909)

## Design and reproduction

Run `bash verification/unit-replay/reproduce_current_unit.sh /tmp/current-unit`
from a fixed checkout in the offline reference image. This executes the cumulative
public adapters, not an inventory-only report. Source snapshots authenticate all
4,336 occurrences (3,955 operators, 381 transformations). Identity is the value
triple `(category, source path, zero-based ordinal)`, not dictionary keys (#1398).
The four recovered public cases from #1385 are included through the existing
initialization/evaluation bridge. No per-row native UNIT membership receipt or
speculative historical 4,329 selection is required for adapted observations.

`current_unit.py` joins authenticated declarations and actual producer records,
reparses raw child receipts through the original executor, rejects changed
requests/source/observations, duplicates and orphans, and retains missing rows.
Native and Rust assertions remain distinct from actual behavior agreement.
It does not weaken original expectations or change either engine. Known-answer
and fault controls cover identity siblings, omissions, shared wrong results,
source/request/raw-result tampering, real initialization/capture and transport
errors. Production and upstream source are unchanged; there is no instrumentation.

## Measured evidence

### Fresh unmodified official runner execution (T-2955)

In the same offline Appendix A image, from `/opt/modsecurity-3.0.17/test`, ran
the unmodified release-built `./unit_tests test-cases/secrules-language-tests/operators`
(the upstream default operator path causes the runner itself to add the
transformations directory). The runner emitted 4,336 UNIT occurrences and 11
failed assertions. Raw stdout, including each runner-reported source filename,
case name and all failure details, is preserved as artifact
`1224ac1f-093a-4806-9088-c8c2246a18e0` (426,429 bytes, SHA-256
`198c1f93bcef6560a0b8ef24f66c74f59f59f4cbcfafd59fd25667b1cd97c24c`).
Reproduce with the command above; this is an official runner execution, not the
public-adapter replay. The checked-in source inventory has 4,336 source
occurrences and the runner's emitted per-file counts/case labels are the fresh
runner registration crosswalk basis. Reconcile individual identity by category,
relative source path and zero-based source ordinal; repeated case labels are
distinct occurrences. The 11 runner failures are transformation output
assertion deviations, not passes. The runner total does not authenticate the
undocumented historical selection of 4,329: that historical number remains
unresolved, and the seven-count difference is not assigned to specific cases.

The official runner's printed `Total` is a count of parsed tests from the
discovered files, not proof of all behavior or source registration semantics.
The held security-language and indeterminate-conversion cases in the safe
component campaign remain explicit non-passes; running the official UNIT suite
does not make their Rust adapter observations reliable or within assignment
authorization.

Fixed execution revision: `9c2c5b7684b448a0501754a34494d690abd76f69`, based on
`e004aee19701ef9de863d23c588474fc4e8ffa43` (includes #1385 and #1398).
Job `job-0000000000005037` passed; archive artifact
`6b73eb8b-00a9-4d0f-85e4-d876d39b199b`, SHA-256
`0bf5620547e43f507c561b4ce10305772caaa2f63b19fd5a684f8d1764b8690a`.
It contains all 4,336 indexed rows, per-side original requests/stdout/stderr,
converted inputs, expectations, initialization/evaluation/capture/output results,
source snapshots, commands, compiler/library versions and allowlisted metadata.
Tracked `evidence/T2909/summary.json` and `exceptions.json` preserve counts and
all exceptional original cases/receipts. Reproduce commands and exact byte inputs
are retained in the archive, not reconstructed from expectations.

* **4,323 actual pairs agree** in the adapted component scope; zero disagreements.
* Each side: 3,943 operator boolean assertions pass; 369 transformation output
  assertions pass and **11 fail**. These are phpArgsNames ordinals 2–12: the
  native generic factory fallback preserves input bytes, as does Rust; original
  expected transformed outputs remain failures. Prior native-harness confirmation
  is retained in `UNIT-SELECTION-IDENTITY-001` / T2890. This run uses pristine
  public factory calls, real clients and independent synthetic byte controls.
* Capture expectations are absent on these operator fixtures. The 25 operator
  `re_groups` metadata and 381 transformation `ret` entries are not upstream
  asserted observable checks; they remain separately classified, not passes.
* **13 omissions**, individually retained: detectSQLi/detectXSS ordinals 0–2
  each (six restricted security-language cases); rx/rxGlobal ordinals 8,11,12
  each (six outside established ordinary policy); escapeSeqDecode ordinal 5
  (one indeterminate upstream sscanf conversion). None receives compatibility
  or pass credit. No indeterminate conversion is executed.

This is not full UNIT completion, full §5.3 engine compatibility, regression/CRS
completion, or §2.2 satisfaction. Historical 4,329 selection is not asserted.
For the restricted fixtures, retain original evidence and use safe synthetic
component controls within authorization; they do not replace official coverage.
For indeterminate conversion, retain the source and hold it rather than invent
bytes, alter input, or invoke unsafe upstream conversion. Gaps remain open.

## Checks and scope

On the measured code revision, inherited Cargo settings and offline locked mode:
`cargo build --locked -p modsec-unit-replay` passed; affected Rust tests passed
(25 unit + 3 factory + 14 stage); Python replay tests passed (69, no skips),
including real clients; identity/report regressions passed (21).
`cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings` and
`cargo +nightly fmt --all -- --check` passed separately in the same job.
Rust 1.100.1, Cargo 1.100.1, Python 3.13.5, g++ 14.2.0, native v3.0.17,
PCRE2 10.46; archive/source comparison checked 836 pristine files.

An uncached clean container initially lacked the offline json-event-parser
registry entry. Transferred **only registry sources/cache/index**, not target
artifacts; clean locked affected build then passed with default inherited flags,
no shared sccache. Log artifact `640fa3eb-e02b-44a1-8477-c98aed3dab18`.
No engine code changed, so §2.1 engine-specific retesting is not triggered;
existing public-stage regressions still ran. Coverage thresholds are final-only;
no new coverage percentage is claimed.

§6.2: no dependency, feature, manifest, lockfile or direct/transitive/build/dev
version changes. §6.4 direct changes are Python accounting/tests and shell
orchestration only. Indirect calls use existing public component adapters:
factory transforms; regex/IP/byte-range/phrase and ordinary operator paths;
existing init/error, TX capture and local fixture resource paths. No project-owned
unsafe function, safe wrapper containing unsafe, unsafe impl, FFI declaration,
contract, lifetime or thread invariant is added or modified. Existing third-party
PCRE2 calls are unchanged; restricted libinjection operators never dispatch.
Native verification-only clients are unchanged. Independent Safety review must
recheck this per-object direct/indirect inventory, not infer safety from tests.
