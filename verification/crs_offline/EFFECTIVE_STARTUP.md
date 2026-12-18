# Effective pinned CRS startup (T-2898)

## Design and distinct scope

Starting main: `64959e3d4ecbd8db89079f006cc0b59e92613892`.
Implementation: `b22ba344c742b1fbca3d87b89d2d3fc63feb1479`.
This extends actual loading evidence, not the official test-host provenance work.
The earlier `fixed-startup-profile.conf` includes CRS setup and 27 rules, then
five overrides; it does **not** include ModSecurity's recommended configuration.
The separate profile documented in `docs/crs-load-identity.md` does include it.
These are different configurations and their observations must not be conflated.

The newly executed profile is, in this exact order:

1. `/opt/modsecurity-3.0.17/modsecurity.conf-recommended`, unchanged;
2. `/opt/owasp-crs-4.31.0/crs-setup.conf.example`, unchanged;
3. all 27 original `rules/*.conf`, in lexical order (REQUEST-901 through
   RESPONSE-980), matching `profile.RULES` without exclusions;
4. `SecRuleEngine On`, `SecRequestBodyAccess On`, `SecResponseBodyAccess On`,
   `SecRequestBodyLimit 13107200`, `SecRequestBodyNoFilesLimit 131072`.

The tail intentionally overrides recommended `DetectionOnly`. The recommended
configuration adds seven ordinary configuration rules; the pristine native
public loader returns **861**, versus **854** for the earlier minimal graph.
Counts are native loader results, not Rust enrollment-count equivalence.
All original rule/configuration bytes remain unchanged. Referenced rule data
and `unicode.mapping` are hashed before and after. This is our declared local
configuration, not a claim to reproduce a particular upstream connector config.

## Repair and observations

The execution tool previously treated every custom profile as a single source.
Consequently genuine Rust receipts for included recommended/CRS files became
unknown-source errors and the successful paired execution was held. Recognition
now accepts only the exact fixed recommended profile, inventories its includes
and auxiliary files, validates configuration receipt order, and labels the scope
`recommended-plus-crs`. Reordering includes or adding a later override does not
receive that label. Arbitrary custom profiles are not promoted to full CRS.
Ancillary mapping/data snapshots are not fabricated loader read receipts.

Both public clients now emit nine named configuration readbacks and eight final
TX member readbacks. Missing (`-`) and present-empty hex remain distinct. Native
unset numeric configuration is emitted as `unset`, **not** treated as a zero or
an effective default. Engine mode is normalized explicitly: Off=0, On=1,
DetectionOnly=2. The report validates cardinality, names, hex and transaction
association separately from raw lifecycle completeness. These are finite public
observations, not native instrumentation or a compatibility oracle.

For ordinary explicit GET/HEAD/GET with a reused ruleset, both clients actually
load the complete recommended graph and emit six phases per transaction. The
nine explicit settings agree: engine On, both body access On, request limit
13107200, no-files limit 131072, response limit 524288, JSON depth 512,
argument limit 1000 and PCRE match limit 1000. Final TX members agree:
`crs_setup_version=4310`, both paranoia levels 1, inbound threshold 5,
outbound threshold 4, sampling 100; `inbound_anomaly_score` and
`outbound_anomaly_score` are absent (not asserted to be zero).

No production-engine discrepancy was established in this bounded observation;
therefore no speculative engine patch is included. The actual repair is the
verification omission above. A synthetic different-value/empty/missing control
establishes that readbacks are not constants reconstructed from expected CRS
values. Invalid/incomplete/duplicate/misassociated producer records are held.
Existing GET/POST/GET 403 isolation, body/logging and load/transport/launch failure
controls remain in the same shared test suite.

## Reproduce

Use the isolated offline development image. No sockets, hooks or external inputs.
Preserve inherited Cargo settings; no shared-target cleanup or flag replacement.

```sh
export CARGO_NET_OFFLINE=true
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/effective-native
PYTHONPATH=verification/crs_offline python3 - <<'PY'
from pathlib import Path
from identity_manifest import write_startup_profile
write_startup_profile(Path('/tmp/effective-startup.conf'),
    Path('/opt/owasp-crs-4.31.0'),
    Path('/opt/modsecurity-3.0.17/modsecurity.conf-recommended'))
PY
python3 verification/crs_offline/explicit_execution.py \
  verification/crs_offline/fixtures/explicit-execution/ordinary.json \
  /tmp/effective-results --profile /tmp/effective-startup.conf \
  --rust target/debug/modsec-explicit-execution --native /tmp/effective-native
python3 -m unittest discover -s verification/crs_offline -p test_explicit_execution.py -v
python3 -m unittest discover -s verification/crs_offline -p test_identity_manifest.py -v
cargo test --locked -p modsec-unit-replay
cargo test --locked -p modsec --test phase1
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
```

Use fresh output directories. The actual report retains input, MEX1 bytes,
source revision, argv, allowlisted tool versions, source/binary hashes,
configuration/source identities and both raw streams. Independent reviewers
must reproduce rather than treating author observations as independent evidence.

## Remaining scope and engineering inventory

`CRS-EFFECTIVE-CONFIG-2898` remains OPEN. Nine settings and eight TX members do
not establish all loaded rules' behavior, all directive effects, logging/audit
sinks, body/MIME/processor error paths, Unicode transformation behavior, PCRE
resource behavior, exclusions, persistent state, or full configuration parity.
Native parser source explicitly leaves `SecTmpDir`, `SecDataDir`,
`SecStatusEngine` and `SecPcreMatchLimitRecursion` inert; accepting them is not
proof of storage, telemetry or recursion enforcement. Existing gaps, including
`PCRE-LIMIT-001`, are not closed. Native source reads are not instrumented.
No official test case, original assertion, full-suite completion, random campaign,
coverage threshold, or §2.2 switch is claimed. Host provenance remains separate.

No dependency/lockfile, production API, production engine or project unsafe code
changes. §6.2 admission ages are inapplicable: no added/upgraded direct,
transitive, build or development dependency. Existing advisory/license scope is
unchanged, not newly certified. Tests use Python stdlib and existing local tools.

Direct §6.4 changed object: native client `main` now reads public RulesSet
properties and `Transaction::m_collections.m_tx_collection->resolveFirst` after
logging. The transaction retains the rules/engine and collection for the entire
read; each returned owning string is consumed before destruction. No borrowed
pointer is retained. Existing `callback`/`phase` are not modified but their
lifecycle is exercised. Indirect project-owned objects remain engine detector
safe wrappers `modsec::detector::{detect_sqli,detect_xss}` and their C bridge
boundaries; ordinary full CRS traversal also reaches safe `modsec::regex::Regex`
construction/matching/capture wrappers and native PCRE2/libinjection. No project
unsafe impl is added. Independent per-object Safety evidence for the current
head is still required; ordinary tests are not a safety proof. Miri cannot
qualify the real C++/PCRE2/libinjection paths.

## Revision-bound self-test evidence

Job `job-0000000000005019` ran from a fresh dedicated checkout of
`737339a78ff6f1f79c981f12aee9cb053a195875` (source status empty), offline,
with inherited Cargo settings and warmed artifacts preserved. Artifact
`c27742ab-7965-44b1-bf5e-68de9aed9534` is the complete checks/paired archive
(SHA-256 `ee541993b7a44e231b120328a3758479afbd308c660e673e69b765f384e4c1a1`).
Artifact `3ae84154-ecc7-48b6-8507-4b59b233835c` separately retains commands,
revision and exit status. All ten listed steps exited 0:

| Scope | Outcome |
| --- | --- |
| Locked affected Rust binary build | pass |
| Locked replay package tests | 25 + 3 + 14 passed; explicit binary has no Rust unit tests |
| Locked engine phase1 regression including §2.1 | 131 passed |
| Explicit execution Python KAT/integration tests | 13 passed |
| Identity manifest Python tests | 3 passed |
| Affected package all-target Clippy with `-D warnings` | pass |
| Nightly whole-workspace formatting check | pass |
| Replay-package LLVM coverage command | pass; **74.80% lines**, not final acceptance |
| Native C++17 public client with `-Wall -Wextra -Werror` | pass |
| Actual paired recommended-profile GET/HEAD/POST/GET | four observed lifecycles; nine settings and eight final TX readbacks agree |

Coverage is Rust-package-only: the explicit binary reports 0% in that command
because its external Python integration tests were not instrumented. Python and
C++ coverage are not measured; no exclusion or threshold claim is made.
The POST uses only `fruit=pear`, with explicitly supplied form content type and
length. This is not an official test. Expectations and general compatibility
remain held in the retained report, even when the finite readbacks agree.

The archive retains both raw streams, MEX1, exact input records, profile and
report. Extract it under `/tmp` and replay its four records with the CLI above,
substituting `/tmp/t2898-checks/paired/records.json` for the fixture and
`/tmp/t2898-checks/recommended.conf` for the profile, using rebuilt clients and
a fresh output directory. The job's complete argv also retains the construction
and finite assertions. Toolchain: rustc/cargo 1.100.1, x86_64 GNU; pkg-config
and native runtime both report ModSecurity 3.0.17. The original source tarball
SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
This evidence does not establish upstream test-host provenance or an official
suite pass, and does not close the remaining effective-semantics Gap.

## T-2931 receipt join (current implementation)

The additive `startup_receipt.py` builds a fail-closed, machine-readable receipt
from an `explicit_execution.py` output directory. It inventories the unchanged
recommended config, setup file, and all 27 rule files in the profile's include
order; retains source digests/sizes and the Rust loader's ordered source-read
receipts; preserves native `LOAD` count/parser diagnostic and native public
configuration rows; and joins the existing nine configuration and eight final
TX readbacks without deriving values from the manifest. Use:

```sh
python3 verification/crs_offline/startup_receipt.py \
  /tmp/effective-results/report.json /tmp/effective-results/startup-receipt.json
```

A missing/duplicate/malformed native `LOAD` or `CONFIG` row, incomplete graph,
changed source snapshot, or incomplete producer readback holds the receipt and
returns nonzero. The output records CRS expected commit
`af4996c059bb1bdfc269f685b5c816d33027f242`, while explicitly stating that the
installed CRS export lacks Git metadata and that commit identity is therefore
not verified. It records the Appendix A ModSecurity archive SHA-256 and release;
verify the actual archive independently in the prescribed environment.

The native v3.0.17 public loader exposes no per-file read telemetry. Therefore
native source-read evidence is explicitly unavailable: the ordered source
inventory is a pre/post digest snapshot, not proof the native loader read each
file. Native return count 861 is retained as a loader result, not semantic
admission count or equivalence. The receipt only reconciles the finite settings
and transaction members observed by both clients; it cannot establish all
configuration effects, rule applicability, or compatibility. `status=observed`
means these bounded receipt fields are structurally present, not §2.2 readiness.
Gaps remain open.

## Appendix A host and source-provenance reconciliation (worker profile)

The later offline worker image adds `$CRS_REFERENCE_DIR=/opt/crs-reference`.
Its `profile.json` SHA-256 is
`2ce9a35bb6dd7a184010df8d3c8113c324f0239307245b5479b20de28c3c7823`; the
relevant files below were verified against that directory's `SHA256SUMS`:
`host/oracle-version.txt` (`b3f6b079...`), `host/oracle-load.txt`
(`f6beee0a...`), `host/oracle-link.txt` (`12f10aa3...`),
`host/oracle-nginx.txt` (`7d95beb7...`), `host/nginx-build.txt`
(`83221067...`), the four `host/modsecurity/*.conf` files, and
`src/connector/src/ngx_http_modsecurity_module.c` (`76f5502c...`). The
manifest pins CRS 4.31.0 to archive SHA-256
`e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0` and
upstream commit `af4996c059bb1bdfc269f685b5c816d33027f242`; the extracted
`/opt/owasp-crs-4.31.0` has no `.git`, so its identity is supported by this
archive provenance, not locally verified Git metadata.

The oracle files identify the behavior-reference runtime as ModSecurity
3.0.17 and the connector as ModSecurity-nginx 1.0.4. The related host-load
record reports `0/872/0` inline/local/remote rules. This host load is not the
receipt's local public-API run: the latter uses the unchanged recommended
configuration, CRS setup, 27 CRS rules and explicit tail settings, and returns
861. The host's expanded Nginx configuration and its `modsecurity_rules_file`
path document a different integration configuration; neither count implies
equivalence or full effective-configuration parity. The worker profile also
labels its separate upstream configuration-only material as ModSecurity
3.0.16. That is provenance only, not the behavior oracle. The existing receipt
is bound to the locally verified `/usr/local` ModSecurity 3.0.17, not the
3.0.16 upstream files.

These sources improve provenance context but do not add paired original test
stages. On this fixed T-2931 SHA, newly completed paired original stages are
**0/5334**; these startup probes are not official stages. No cumulative
paired-stage count is asserted because no stage-level combined report was
available to reconcile here. Official assertion outcomes, host-vs-local
configuration parity, and native per-file source-read evidence remain open.

## T-2997 fixed-head reproduction (00b7c8e8157936cb7abd0bc8e87f732201116268)

This is author evidence on the exact task baseline, not independent verification.
The declared profile and order above were regenerated from `/opt` and run through
both public clients without modifying source rules. The permanent benign fixture
`fixtures/explicit-execution/recommended-get-head-get.json` supplies synthetic
GET/HEAD/GET requests. Reproduce from repository root:

```sh
export CARGO_NET_OFFLINE=true
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/effective-native
PYTHONPATH=verification/crs_offline python3 - <<'PY'
from pathlib import Path
from identity_manifest import write_startup_profile
write_startup_profile(Path('/tmp/effective-startup.conf'), Path('/opt/owasp-crs-4.31.0'),
                      Path('/opt/modsecurity-3.0.17/modsecurity.conf-recommended'))
PY
python3 verification/crs_offline/explicit_execution.py \
  verification/crs_offline/fixtures/explicit-execution/recommended-get-head-get.json \
  /tmp/effective-paired --profile /tmp/effective-startup.conf \
  --rust target/debug/modsec-explicit-execution --native /tmp/effective-native
python3 verification/crs_offline/startup_receipt.py \
  /tmp/effective-paired/report.json /tmp/effective-paired/startup-receipt.json
```

At this revision the command completed with three `dispatch=observed` lifecycles
and both public clients exit 0. The receipt reports nine named public settings and
eight final TX members equal for all three transactions. Native LOAD returned
861 (not a semantic rule count). Rust returned LOAD=ok and reported ordered
source receipts; the public runner does not expose a total admitted-rule or
instruction count, so no such figure is asserted. The receipt inventories the
recommended file, setup, all 27 lexical CRS rule files and auxiliary data; its
Rust receipt includes the source file reads. No explicit error/skip diagnostic
was emitted. This does not prove every directive's effect: native source-read
telemetry is unavailable, and accepted inert directives listed above remain
limitations. The paired report marks expectations and compatibility held, not
passed; it is a load/readback observation, not a complete behavior comparison.

The independently reproducible tests previously reported for this exact baseline
include `python3 -m unittest discover -s verification/crs_offline -p
test_explicit_execution.py -v` (13/13); rerun along with the commands above for
fresh confirmation. Gap 2898 remains OPEN: bounded criterion-1 candidate evidence
exists, but semantic effects, full rule behavior, logging/body/processor/Unicode/
PCRE/exclusion/persistent-state parity remain unverified. Independent review and
verification are pending; this report does not claim closure or stage switching.
