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
