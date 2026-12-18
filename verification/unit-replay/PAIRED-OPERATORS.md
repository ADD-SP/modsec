# Original UNIT operator paired observations (T-2788)

## Design and scope

Baseline: `da3a5173b552570f4a17e6f3c827643c5d0917cb`, including #1322
and verifyCC #1324. This tool-only increment adds actual pristine native calls,
not another interpretation of fixture expectations. `paired_operators.py` binds
all 29 source files and all 3,955 ordered operator occurrences to the pinned
source digests and unchanged inventory. Duplicate/missing/changed sources fail
closed. Expected results never enter either executable.

The dedicated native client calls the installed v3.0.17 operator factory,
records `init` success/error, and **continues evaluation even after init false**,
as upstream `unit.cc` does. Each case gets a fresh native transaction and real
rule. The existing Rust public byte/numeric/validation/phrase/regex component
routes execute ordinary supported cases; `IpMatch::initialize_component` retains
initialization failure separately. The new bounded `paired-operator` route uses
`Engine.load`, `Request::with_uri`, request-header processing, messages and
`tx_get` for verifyCC (and synthetic regex capture controls). No production code,
official input/expectation, Cargo dependency, or lockfile changed. Engine loading
is not represented as native component execution. Empty or unrepresentable
engine operands are explicitly held, never rewritten.

Run from repository root (only local ordinary functional and protective data):

```sh
verification/unit-replay/reproduce_operators.sh /tmp/unit-operators
```

Inherited Cargo settings are retained; build/test/Clippy use locked offline
resolution. Raw requests/stdout/stderr, exit status, original cases, effective
input/parameter bytes and original assertion outcomes are retained per occurrence.
Conversion uses upstream's repeated `replaceAll`, x pass then u pass, C-string
truncation before conversion and low-byte replacement. Indeterminate conversions
are held. No external targets, traffic generators, or security-payload execution
are part of the replay. SQLi/XSS, file resources, configured geo, remaining
checksum operators and six non-ordinary regex cases stay held with reasons.

## Measured results (not a full compatibility claim)

| Quantity | Actual count |
|---|---:|
| Original operator occurrences accounted | 3,955 |
| Paired boolean observations agreeing | 3,917 |
| Paired boolean disagreements | 0 |
| Native original `ret` assertion passes / held | 3,920 / 35 |
| Rust original `ret` assertion passes / held | 3,917 / 38 |
| Paired initialization observations | 3,692 |
| Original declared output/capture assertions | 0 |
| `re_groups` metadata occurrences | 25 |

All observed original `ret` assertions pass. `re_groups` is **not parsed or
asserted by upstream `UnitTest::from_yajl_node` / `OperatorTest::check`**; it is
classified separately, not counted as an assertion pass. The original cases have
no capture flag/output assertion. Seven independent ordinary KATs additionally
exercise positive/negative booleans and five capture-enabled cases, including
verifyCC, rx and rxGlobal TX:0. Those synthetic observations are not added to the
official denominator. Six native protocol faults must exit 2 with no observation;
six Python tests cover source/expectation tampering, framing/correlation/status,
held-policy nonexecution, missing process, timeout, and conversion controls.

`compatible` in raw rows means only equality of the actual boolean/default-or-
declared output and initialization when both adapters expose it. **It does not
mean full §5.3 engine compatibility.** Initialization is unobserved on 225 paired
Rust component cases, not silently assumed successful. Of 3,692 compared results,
3,623 are IpMatch component initialization; 69 compare native verifyCC init with
Rust ruleset admission. Full stage/log/variable effects outside this tool remain
open. Captures beyond TX:0 and capture-enabled original fixtures are not claimed.

The historical 126 residuals now have 91 paired boolean observations:
69 verifyCC, 18 rxGlobal, three noMatch, one failed-init ipMatch. The other
35 residuals stay held. The overall 38 held cases are:

* 12 verifySSN/CPF/SVNR: unavailable component/production capability at baseline;
* six detectSQLi/detectXSS: security payload/operator scope excluded;
* six pmFromFile: no admitted file initialization context;
* five geoLookup: configured database/resource semantics unavailable;
* six rx/rxGlobal occurrences 8, 11, 12: non-ordinary security-language fixtures;
* three validateByteRange occurrences 1–3: native init rejects, then its actual
  continued evaluation matches original expectations; Rust strict public parser
  rejects and has no public post-failure component API. Native observations are
  retained, paired evaluation held. No fabricated zero-table Rust result.

## Provenance, checks and limitations

Measured execution source: `2ef18ccc4c7dee1e9603a020d1b0114330500e57`;
its executable/adapter source is unchanged by `1ee6c699dd652e9a2e4d49c51d39558efdd7f568`
(offline build flags and process-fault test only). Raw source snapshot SHA-256:
`924da913a8a26666398016cf803b9d547b0af47e4a2156e4505d8604d074b297`.
Raw results SHA-256:
`84c03dc2568037a24b1de97d5d3c7d0cb4b492d4e548e930e82a52e9aaba4b8e`.
Evidence artifact `462c6b7a-e8c2-4fd3-bd10-06a7bb74dee0` (SHA-256
`e2abd2283ae89cf3612017d85342995cb6c7fa22a7a2e101dfdc9b19e3d05352`)
stores full sources, raw input/output,
KATs/faults and command/version records. Only an explicit environment-key
allowlist is collected. Archive provenance is the supplied v3.0.17 tarball
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`pkg-config` and runtime `whoAmI` both identify v3.0.17. Library, harness and
lockfile hashes and PCRE2 version are in `commands.log`. All 45 operator and
harness source files compared byte-identically with the archive; see
`pristine-source-check.json`.

Checks are separate and do not stand in for independent review:

* Targeted new Rust tests: two passed; full affected crate: 22 unit + three
  factory + 14 stage tests passed, including the §2.1 ordered transaction test.
* Six Python KAT/fault tests passed; existing Python regressions recorded in
  evidence: 56 passed, one optional transformation-client check held because
  its environment variables were not supplied (owned by T-2776). Three targeted
  existing `phase1 verify_cc` regressions passed. Seven real paired KATs and six native protocol controls passed.
* A clean container, no preheat/shared sccache/target artifacts, checked out
  `1ee6c699dd652e9a2e4d49c51d39558efdd7f568`: locked offline build and all 39
  affected Rust tests passed. Only Cargo registry sources/cache were transferred.
  An earlier discarded clean-build attempt used Cargo's automatic registry
  downloads; the retained clean run explicitly uses `--offline`. No functional
  test traffic was sent externally.
* `cargo clippy --offline --locked -p modsec-unit-replay --all-targets -- -D warnings`
  and `cargo +nightly fmt --all -- --check` passed. Ordinary source headers are
  unchanged: upstream C++ header warnings required `-isystem`, not modifications
  or suppression of project Rust warnings.

## §6.2 and complete §6.4 change inventory

No dependency additions/upgrades, build dependency changes or lockfile changes;
existing locked dependencies are reused. No new age/license/source admission
is needed. Native reference linking is verification-only; production does not
link libmodsecurity.

Directly changed Rust objects: `process_line` dispatch and the private
`paired_operators::{process,execute}` plus their safe test helpers. They contain
no unsafe function/block/impl or FFI declaration. Indirect production objects:
`Engine::load`, `RuleSet::transaction`, `Request::with_uri`,
`Transaction::{process_request_headers,messages,tx_get}`, existing regex/verifyCC
compilation/evaluation and existing byte operators. None is modified; none
contains project-owned unsafe or changes an unsafe contract/invariant. Existing
project-owned unsafe resides in `detector::{detect_sqli,detect_xss}` and its C ABI
declarations; those operators are explicitly never submitted. No unsafe impl or
project Rust FFI object is affected. Third-party PCRE2 FFI is reached through the
unchanged safe `pcre2` API, as already exercised by the existing adapter. Native
client factory/init/evaluate/TX lookup/context destruction are C++ calls against
the unchanged reference library, not a Rust FFI wrapper. They remain reference-
only and never become engine dependencies. This inventory claims no safety
proof; independent scope review must reassess it if routes/contracts change.

## Residual adaptation follow-up (T-2808)

This section supersedes only the measured coverage/remaining-scope numbers above;
all historical records and exclusions remain traceable. Starting from #1341's
38 held operator rows and #1334's transformation manifest, this verification-only
change uses the current public checksum engine implementations, a pinned local
phrase file, and **unconfigured** geo lookup. No production, official source,
original fixture/expectation, dependency or lockfile changes are made.

Measured executable revision: `d3bed59ce991c21a34b3a3c63e3f361a11581074`.
Job `job-0000000000004845`, artifact
`cd0b3be5-a691-460f-b9f1-3513ed3180e5` (SHA-256
`86e59021750f4aeae84ee0749aae422e4a266724fe458edc6e79553d947e8d38`).
The existing reproduction command above retains all 3,955 unchanged original
records and raw requests/results, the pinned snapshot, versions, runtime
v3.0.17 identity, optional GeoIP/MaxMind build configuration, local resource
hash, source/archive checks, commands and allowlisted environment. No
instrumentation, database configuration, hostname resolution or external traffic
is used. `Utils::GeoLookup::lookup` returns false at `NOT_LOADED`, before any
resolver/database call; the fresh native context loads no configuration.

| Measurement | Before | Now |
|---|---:|---:|
| Accounted original operators | 3,955 | 3,955 |
| Paired boolean agreements | 3,917 | 3,939 |
| Paired disagreements | 0 | 0 |
| Held paired results | 38 | 16 |
| Paired initialization observations | 3,692 | 3,769 |
| Native original ret pass / held | 3,920 / 35 | 3,943 / 12 |
| Rust original ret pass / held | 3,917 / 38 | 3,939 / 16 |

Actual paired gains: 12 original verifyssn/verifycpf/verifysvnr rows, six
pmFromFile rows, four geoLookup rows. Both sides' original ret assertions pass
on every newly paired row. Original checksum parameters/bytes are carried
unchanged; no synthetic identifier is substituted. The file's original relative
operand resolves on both sides against the same `/opt/modsecurity-3.0.17/test`
source context; its bytes are authenticated against the archive and explicit
`local-resources.json` manifest before dispatch. Rust constructor receipts add
55 observations on already-paired pm/rx/rxGlobal/validateByteRange rows; the
22 new pairs add 22 more, for +77 initialization comparisons. Engine admission
is explicitly labeled `public_engine_load`, not equated with native component
initialization semantics beyond the recorded accepted/rejected outcome.

The remaining 170 stateless paired Rust function calls have **no applicable
public initialization API**; they are now explicitly classified
`not_applicable_stateless_public_component`, not guessed true. Twelve excluded
rows are unobserved. Four attempted pairs retain native observations but no Rust
post-error evaluation. All 25 internal `re_groups` metadata records remain
separate; original capture/output assertions remain undeclared. Twelve independent
real paired KATs and six native protocol fault controls pass; synthetic controls
are not included in the original denominator.

### Exact remaining blockers (zero-based original positions)

`evidence/T2808/original-residuals.json` enumerates all original 38 rows with
actual paired/held state, observations and errors. Remaining **16**:

* `operators/geoLookup.json#1`: original operand `TestCase`; native init/evaluate
  succeed and return false with no database. Rust public load rejects a nonempty
  geoLookup tail (`compile.rs`); this bridge must not erase it. This is an explicit
  admission limitation, not a missing resource or invented boolean.
* `operators/validateByteRange.json#1,#2,#3`: native failed init then actual
  evaluation retained; strict Rust `ByteRange::parse` rejects. There is no public
  post-failed-initialization component handle. Do not synthesize its state.
* `operators/detectSQLi.json#0–2`, `operators/detectXSS.json#0–2`: security-language
  operator/payload execution excluded by the task's inert-only constraints.
* `operators/rx.json#8,#11,#12`, `operators/rxGlobal.json#8,#11,#12`: non-ordinary
  security-language fixtures excluded; no evaluation of these rows occurs.

Configured geographic lookup remains outside this slice; the original UNIT
context configures no database. The existence of packaged databases does not
justify changing that context. Full stage/log/state equivalence is not claimed.

`transformations/escapeSeqDecode.json#5` remains HELD, not counted as a gain:
pristine `unit_test.cc::json2bin` matches `\\xga`, then `%3x` consumes no hex
and assigns nothing to uninitialized `unsigned int p`. Both original input and
output conversions are independently indeterminate. Running this conversion
cannot produce a trustworthy deterministic reference. Original and minimized
conversion input plus a permanent no-dispatch regression are retained in
`verification/gaps/UNIT-RESIDUAL-ADAPTATION-001/`. No value is invented and no
source patch/instrumentation is used. #1334's 11 shared phpArgsNames expectation
deviations and base64Decode NUL discrepancy remain preserved, not self-closed.

### Checks, dependencies and affected-object inventory

* Locked offline affected build and 41 Rust tests (24 unit, three factory,
  14 stage) passed, including the §2.1 ordered transaction regression.
* Seven Python operator normal/error/authentication/fault tests, 12 actual
  paired KATs and six native protocol-fault controls passed in the evidence job.
* Eleven transformation tests passed with real native/Rust clients and **no
  skip**, including the original indeterminate conversion no-dispatch regression:
  artifact `b5879d68-adb2-466c-b31c-69bb07b4fcd0`.
* Clean container without preheat/shared sccache built locked/offline and passed
  all 40 pre-geo tests at `965fc4a1a2a2ba8b21a41e1a3894775cb0ab6132`:
  artifact `d4edbaa0-625f-4bf8-b259-4a46cab2a0e3`. Only registry sources/cache
  were transferred. The same clean environment then built/tested the updated
  geo Rust source, SHA-256 `21cf7578548d08096256542cc78b1e47aaae84d47aa6d0c3921436d040b44dde`,
  with all 41 tests passing: `7e87f6b6-5387-44ea-ba68-e3d8910881aa`.
* All-target affected Clippy with `-D warnings` and nightly workspace fmt check
  passed separately in the paired evidence job. No workspace test duplication
  or full coverage/compatibility assertion is made.

§6.2 direct/transitive/build/dev dependency inventory: no additions, upgrades,
dependency features or lockfile changes; existing locked dependencies only. The native
reference client remains verification-only and never links into production.

§6.4 direct modified Rust objects: private `operators::process` and
`paired_operators::execute`, plus their safe tests. `process_line` reaches them
through its unchanged dispatch. Modified Python objects: `execute`, `parse`,
`local_resource`, `summary`, constants and tests; shell reproduction/resource
manifest and C++ reference main are verification-only. No unsafe fn, safe fn
containing project-owned unsafe, unsafe impl, Rust FFI declaration/wrapper,
contract, generic constraint or lifetime/thread invariant is added or modified.

Indirect affected production inventory: `Engine::load`, `RuleSet::transaction`,
`Request::with_uri`, `Transaction::{process_request_headers,messages,tx_get}`;
existing checksum/regex compilation and evaluation; `PhraseMatcher::{from_file_relative_to,
from_file,from_file_contents,
from_phrases,is_match}`, filesystem/path loading and `regex::Regex::{new,is_match,captures_iter}`,
`ByteRange::parse` existing constructor routes; `TransactionState::lookup_geo`
only its no-database early return. These are safe Rust and unchanged. Third-party
PCRE2 FFI is indirectly reached through the unchanged safe regex API. Existing
project-owned libinjection FFI (`detector::{detect_sqli,detect_xss}`, C ABI)
is not executed by this route; the security operators remain excluded. No
project-owned unsafe/FFI object or unsafe impl is affected. Native operator
factory/init/evaluate, owned context/transaction/rule destruction and TX lookup
are unchanged library calls in reference-only C++; adding names/local resource
resolution does not add a Rust FFI wrapper. This is an inventory, not a safety
proof; independent review must recheck scope. All gaps remain open pending
independent verification and any production work.

Full existing/new Python regression run additionally passed **61 tests, no
skips**, using real transformation clients (artifact
`b7382d29-d09b-4d4b-963f-0984f0dee59a`). Its first run exposed baseline Cargo
binary ambiguity (10 failures, one error; artifact
`2621eb10-15b1-4f85-837e-d804e154455b`). The package now explicitly selects the
historical `modsec-unit-replay` default binary; both binary entry points and all
assertions are preserved. This manifest-only command-selection repair adds no
dependency or unsafe scope. See `UNIT-RESIDUAL-ADAPTATION-001.md`.
