# Offline CRS Regression Adaptation

### Pinned host profile evidence

`python3 verification/crs_offline/effective_host_profile.py` verifies the
SHA256SUMS entries and derives host facts from `profile.json`, the captured
ModSecurity files, entrypoint rule mapping, and oracle Nginx/load/version
records. It expands captured setup includes in order, records missing runtime
targets, and derives the CRS setup TX values from the captured v4 environment
mapping. The verified maximum is `SecRuleEngine DetectionOnly` with
`BLOCKING_PARANOIA=4`; these are distinct controls, and threshold 4 does not
enable blocking. The receipt is not a claim of complete live host expansion:
the startup script edits files at runtime and CRS plugin/rule files are absent
from the pinned host directory. The receipt lists exact absent include globs
and other unobservable runtime inputs rather than assigning invented values.
The actual paired public clients currently accept only the fixed test profile;
their existing paired fixed-profile invocation is not evidence of loading the
derived host profile.

Verification-only load probes can pass the captured root
`host/modsecurity/setup.conf` to both public engines without executing host
scripts: compile `host_profile_native_probe.cpp` with `pkg-config --cflags
--libs modsecurity`, then invoke it with
`/opt/crs-reference/host/modsecurity/setup.conf`; run `cargo run --quiet
--manifest-path verification/crs_offline/host_profile_probe/Cargo.toml --
/opt/crs-reference/host/modsecurity/setup.conf` for Rust. Both first reject
the same external `Include /etc/modsecurity.d/modsecurity.conf` because that
absolute runtime path is absent in this offline workspace. This is a paired
first-rejection observation for the captured setup file, not successful loading
of the derived profile and not a parser-compatibility discrepancy.

Run `python3 -m unittest discover -s verification/crs_offline -p
'test_effective_host_profile.py'` for positive and negative KATs.

This directory defines the offline adaptation boundary for the supplied OWASP CRS regression fixtures. It does not alter the fixtures or run the upstream FTW client/server harness. The harness in `tests/regression/CRS_Tests.py` sends HTTP requests to a server, uses Docker discovery, and evaluates server logs; those mechanisms are not suitable for this project's no-network verification constraint.

## Source and inventory

### Fixed startup declaration bridge

`fixed_declaration.py` binds only the immutable checked-in startup-profile bytes
to the checked-in `initial-profile-manifest.json` declaration (including its
canonical declaration digest, ordered 28 file digests, and five trailing
settings). Run `python3 verification/crs_offline/fixed_declaration.py` and
`python3 -m unittest discover -s verification/crs_offline -p 'test_fixed_declaration.py'`.
The bridge verifies fixed local metadata; it does not load selectable paths,
read included CRS files, establish upstream provenance, or prove native reads,
actual loading, or later-stage use. Generated-root and harness declarations
remain separate. YAML/PyYAML is not a prerequisite for this metadata-only
check.

The local CRS export may lack `.git`; exact clean Git verification remains
available when Git metadata exists, while `source_provenance.py` also accepts
an exact worker-tree match to the independently pinned archive manifest. The
reference `profile.json` binds commit `af4996c059bb1bdfc269f685b5c816d33027f242`
to archive SHA-256
`e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0`;
`SHA256SUMS` is itself bound by a code-pinned digest. The deterministic tree
digest (sorted relative paths and file content SHA-256 values) for the verified
682-file export is
`994c0c04d75d1634eb18c9f6dbacc62d685c98a55e9ea0a26e8d4be59fdac2cc`.
Run the verifier and inspect its status and per-file discrepancy lists:

```sh
python3 verification/crs_offline/source_provenance.py /opt/owasp-crs-4.31.0
```

The command exits successfully when it reports either verified or held provenance (missing source exits nonzero); consumers must inspect `status`. A pinned manifest route checks the exact file set and each worker file's SHA-256, and holds on missing, changed, extra, or incorrectly pinned files. It establishes equality to the trusted manifest, not direct Git verification; the archive itself was verified against the profile on the host and is not rehashed by this worker command. Neither archive identity nor manifest equality proves native per-file reads or rule loading/use. Regression test the behavior with `python3 -m unittest discover -s verification/crs_offline -p 'test_source_provenance.py'`.

```sh
python3 verification/crs_offline/inventory.py /opt/owasp-crs-4.31.0/tests/regression/tests
```

The structural inventory uses the existing safe YAML parser and does not execute fixture content. For each relative path it retains the source SHA-256, parsed test ordinal and label, every ordered stage ordinal, original inputs and expectations. Duplicate labels/IDs remain separate by path and ordinal. Read, parse, and unsupported conditions are explicit statuses rather than omitted rows. Output is path-sorted and repeatable. This identity inventory complements the `(suite, revision, source, ordinal, hash)` reconciliation contract in `RECONCILE.md`; it does not itself produce runner comparisons or assert exhaustive discovery. The `engine_stage.py` invocation ledger remains the record of actual calls and outcomes, not a substitute for declared test/stage inventory. A later coordinator must join those ledgers by stable source identity and ordinal/hash, preserve unmatched/error rows, and must not infer coverage from counts. Synthetic KATs exercise this boundary only; this is not CRS replay or compatibility evidence.

## Local stage adapter

### Source-bound original paired stage runner

`original_stage_pair.py` consumes the existing parsed inventory JSON without a
YAML runtime dependency, then verifies both the inventory digest and the exact
selected original YAML bytes before using source path, test ordinal and stage
ordinal. It preserves the original input and expectation mappings, applies only
the documented go-ftw defaults, and uses `host_response.plan_stages` for the
Albedo response. Complete request inputs remain executable when response
materialization is unavailable: both local clients run a request-prefix
transaction through CONNECTION, REQUEST_HEADERS, and REQUEST_BODY, with no
response fields supplied. Such records and observations are explicitly
`partial_request_prefix`, all original assertions remain held, and they never
increment complete/reliable stage counts. Unsupported request semantics still
hold execution; subsequent stages in a multi-stage case additionally record
that prior host-response/session state is unavailable.

The explicit clients emit a `STORED` record after every phase: Rust reads the
public transaction-owned stored message view; the reference client snapshots
the unmodified v3.0.17 transaction's stored ordered rule messages. `CALLBACK`
records remain a separate channel and cannot fill or replace an absent stored
snapshot. `stored_observations.py` validates transaction and phase ordering,
message order, count, IDs, and complete empty snapshots before original
ID-predicate evaluation. A distinct three-request-phase `PREFIX_END` boundary
is accepted but is never treated as a complete six-phase transaction; all
original assertions for a prefix remain held. Other expectation families remain held. Run a bounded
source-bound case with the already parsed inventory artifact:

```sh
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution --bin modsec-unit-replay
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 verification/crs_offline/original_stage_pair.py \
  /path/to/crs-4.31-local-inventory.json \
  /opt/owasp-crs-4.31.0/tests/regression/tests \
  REQUEST-911-METHOD-ENFORCEMENT/911100.yaml 0 /tmp/crs-911100-0 \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

The inventory SHA-256 must be the pinned `ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391` unless the caller deliberately updates the source-binding contract. Reports include actual per-engine stage results and original assertion outcomes. Each stage retains its exact source-file identity and the source-tree provenance result. `verified_pinned_archive_tree` means the full tree matches the trusted pinned archive manifest/profile; it is not Git proof and does not prove that either engine read each file. Git provenance, archive provenance, and runtime read receipts remain distinct. Evidence completeness is distinct from assertion success and from agreement: complete failing assertions and observed disagreements remain reliable observations; missing native read receipts, local connection metadata, generated host response headers/connector details, unverified source-tree provenance, or other explicit holds remain unresolved. Per-stage `stored_log_ids` remains a list. The comparison scope is engine-stage versus explicit-Rust ordered IDs, six phase returns, and ordered stored-message snapshots; it does not claim comparison of every §5.3 result class.

The runner also consumes these pre-parsed inputs through `engine_stage.encode_stage_records` and launches `modsec-unit-replay --stage --file-profile … --ftw-host`. This host mode follows the pinned connector's request-body processing call after reading a request even when its body chain is empty (`ngx_http_modsecurity_pre_access.c`). The legacy generic stage policy is unchanged by default. The report keeps this file-profile result separate from the six-phase explicit paired-client observations; observed disagreements are reported as disagreements, not converted to holds solely because the outcomes differ.

### Rust public-API lifecycle control (partial)

`cargo test -p modsec-unit-replay --locked` includes a benign known-answer
control against the public `Engine`, `RuleSet::transaction`, and
`process_request_headers` APIs. It loads one synthetic label rule once, then
runs GET/POST/GET transactions in order and asserts both outcomes and each
transaction's stored message IDs. A separate malformed-rule control asserts
the engine's line-specific load diagnostic. This is a wiring regression only;
it does not execute CRS rules or imply support for the supplied CRS setup.
The executable stage bridge now accepts `RESPONSE_STATUS`, ordered `RESPONSE_HEADER` (including duplicate/empty values), and `RESPONSE_BODY` frames and invokes response-header/body phases via the public engine API. Response fields require an explicit status; invalid status/hex and orphan frames are terminal errors. Executable known-answer tests assert rule IDs 73101–73103 for positive phase-3/4 results, negative controls, invalid controls, and absent response controls. This narrow bridge check does not imply fixture assertions are evaluated. The Python fixture encoder accepts textual `response_status`, `response_headers`, and `response_body`; it reports unrelated fields and unevaluated assertions as unsupported. Earlier attempts lacked PyYAML; the pinned dependency was subsequently installed in a disposable venv and the scoped tests reported below ran.

The existing Python/native fixture adapter remains unchanged. An ordered
fixture-to-Rust stage bridge, full observable record alignment, and the
unchanged setup plus 27-file Rust-loader profile remain unavailable; do not
count those as passing or infer acceptance from this control.

Install the pinned parser from the committed requirements file in the verification environment (not the production engine):

```sh
python3 -m pip install -r verification/crs_offline/requirements.txt
python3 -m unittest discover -s verification/crs_offline -p 'test_*.py'
```

PyYAML 6.0.2 is an established release (published 2024-09-29), MIT licensed; it is used because YAML semantics cannot be faithfully recovered with indentation regexes. The fixture adapter uses `yaml.safe_load`, not constructors for arbitrary Python objects. The dependency is not a Rust/runtime dependency. For reproducible environments install exactly the pin above; retain normal package-manager provenance and hash output in the run record.

`adapter.py` materializes each case and ordered stage with source/test/rule identity, the full decoded FTW `input` mapping and the original `output` predicate mapping. Textual request/response values have UTF-8 byte views; absent fields remain absent, and arbitrary nested values remain available in `input`. Preserve and hash original fixture files for byte-exact evidence; decoded YAML is not a substitute. v3.0.17 `processURI` expects only a numeric version (`1.0`, `1.1`, `2.0`): its implementation constructs `HTTP/` + version for `REQUEST_PROTOCOL`. The offline test runner explicitly maps FTW `HTTP/1.1` to `1.1`, and accepts numeric forms unchanged; malformed or other tokens are rejected. Because the public API requires a version argument, absent fixture versions use the explicit API-required mapping `1.1`; each report marks `version_synthesized: true`. Thus `REQUEST_PROTOCOL` remains `HTTP/1.1`, rather than spuriously becoming `HTTP/HTTP/1.1`. This mapping is test-adapter-only. Absent method, URI, or version makes a stage unreplayable and is rejected rather than filled in. Absent headers/body are sent as empty API values, with supplied-presence flags in the report. Response body without response_status is rejected; a supplied response status is required to invoke response APIs. FTW dest_addr/port are connection metadata passed to processConnection, not contacted destinations; omitted values use explicitly reported local API-required metadata defaults.

## Faithful local playback contract

Each YAML `tests[]` entry is one case, in source order. Its `stages[]` are sequential stages in the same case; preserve all stages, including response inputs. Feed each stage's `input` through the engine's in-process transaction API. Do not use `dest_addr`, `port`, HTTP clients, subprocesses, Docker, live services, or fixture-defined external destinations. Preserve method, URI, protocol version, headers, body/data, and any supplied response fields as bytes/values accepted by the engine API. Missing fields remain absent; do not inject ordinary harness defaults unless the engine contract itself requires them, and then record the distinction.

Evaluate each stage's `output` predicates against the corresponding in-process observable record. In particular, `output.log.expect_ids`/`expect_id` and `no_expect_ids`/`no_expect_id` assert rule-ID presence or absence in that stage's transaction log; `output.status` and other output fields remain independent predicates, not substitutes for log predicates. Preserve test/case/stage identity and report unsupported predicates as unsupported (not pass). Run the complete fixture inventory even when an engine cannot implement a predicate or input field.

The adapter must capture the whole observable record required by §5.3 (load outcome/config/rules; each stage's host result, error/early termination, match/capture, rule/action effects, variables/collections, interventions and logs). Compare Rust and the v3.0.17 reference using identical local fixture/config/initial state and stage ordering. The reference caller must be an in-process API binding, not the upstream network harness. No reference adapter or engine exists in this initial repository snapshot; therefore this document describes the contract, not a completed compatible runner.

## Setup separation

The upstream regression defaults are not engine startup configuration. `conftest.py` selects `modsec2-apache` by default, `config.ini` has harness/log locations, and tests assume the documented DetectionOnly setup and other CRS tuning values. An adapter must explicitly model CRS setup, inclusion order, engine startup configuration, and per-case stage input as separate records. Never infer a startup setting from an FTW fixture or silently inherit a harness default. Record the exact setup and effective rule inclusion in the run report.

## Reference sources examined

- `tests/regression/README.md`: upstream FTW requirements and DetectionOnly test setup.
- `tests/regression/conftest.py`: default harness profile selection.
- `tests/regression/CRS_Tests.py`: one FTW test iterates every case stage; log checker uses server markers and an HTTP request.
- Example `tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`: each `test_id` contains ordered stages and explicit `expect_ids`/`no_expect_ids` assertions.

These observations are from the supplied fixture copy; the unavailable `.git` metadata is a provenance limitation.

## Pinned native reference profile (experimental)

`profile.py` emits an explicit configuration with the official CRS setup example followed by all 27 official request and response rule files in their intended numeric inclusion order. It refuses missing inputs; it does not alter CRS content. Example:

```sh
python3 verification/crs_offline/profile.py /opt/owasp-crs-4.31.0 /tmp/crs-profile.conf
g++ -std=c++17 verification/crs_offline/native_runner.cpp -o /tmp/native_runner $(pkg-config --cflags --libs modsecurity)
/tmp/native_runner /tmp/crs-profile.conf
```

This is a test-only reference profile, not the FTW harness's DetectionOnly server configuration. Runner currently demonstrates profile load and one benign synthetic GET; incomplete request modeling can cause CRS matches, so output is an observation and not a clean-request compatibility result. The profile itself loads in the supplied environment (27 rules files; load return 854). No claim of complete CRS test execution is made.

The runner registers the documented public `ModSecurity::setServerLogCb` callback with `RuleMessageLogProperty`. It emits callback observations separately from `m_rulesMessages`, retaining callback message bytes as hex and attaching rule ID, phase, and transaction ID. `log	` records represent callback data only. They are not the transaction's stored ordered `m_rulesMessages` channel. The runner must emit those stored messages separately, preserving order, duplicates, rule ID, and phase; replay log-ID predicates use that stored channel. Callback absence or emptiness must not be treated as stored-channel emptiness. Missing native records remain unavailable, not an empty observation. Likewise, omitted FTW fields remain missing: do not synthesize method, URI, headers, body, or response values; surface fields the runner cannot model as unsupported/missing observations.

`test_native_runner.py` compiles the adapter against the installed unmodified
v3.0.17 public API and tests synthetic POST-match/GET-nonmatch outcomes,
exact rule IDs, `nolog`, and malformed-rule load failure. Prior no-ID observations made without a registered callback are not valid log assertions: they conflate an empty observation with an unavailable channel. These synthetic tests are narrow callback known-answer tests, not CRS compatibility evidence.

`test_replay.py` replays authentic FTW test 16 from `944140.yaml` against the
locally loaded CRS profile. Its sole stage expects rule 944140 to be absent;
the native callback observation contains no logged IDs and the assertion
passes only when the callback channel is available. Explicit controls assert that the opposite expected-presence predicate
fails when absent, and unexpected-presence fails when present. This is a narrow
log-ID check, not full stage compatibility. Request header mappings are passed
to `Transaction::addRequestHeader` as ordered name/value pairs, including repeated
calls when represented as distinct input pairs; no Host value is substituted.
The FTW YAML object model cannot preserve duplicate identical mapping keys, and
the fixture adapter currently accepts only string-to-string header mappings.
The runner accepts binary `MRQ1` request-only and `MRQ2` request/response frames: length-prefixed method,
URI and HTTP version, an ordered count and length-prefixed header name/value
pairs, then a length-prefixed request body. This preserves embedded NUL bytes
and repeated header names without argv or YAML-map key loss at the native
boundary. The replay helper encodes these frames and includes data/body when
 decoded as text. The native runner processes request headers, appends the full
body byte range and runs request-body processing when nonempty. `MRQ2` adds a
numeric response status, protocol, ordered response headers, and length-prefixed
response body; the runner forwards those via public response transaction methods
and emits response-stage results separately. Replay maps textual
`response_status` by its leading status code plus `response_body`/`response_data`.
Arbitrary response-header encodings and byte-valued YAML scalars remain
unsupported. A discriminating response-phase KAT passes a NUL-bearing body alongside a
body token, and two ordered duplicate headers whose later value is observed.
This proves transport fidelity at the adapter boundary, not end-to-end CRS
fixture compatibility. Fixture dest_addr/port are passed only as transaction connection metadata to processConnection; no network destination is contacted. Reproduce after
creating `/tmp/crs.conf` and `/tmp/nrunner` as above with
`python3 -m unittest discover -s verification/crs_offline -p 'test_*.py'` in
the pinned PyYAML virtual environment.


### Stored transaction observations and missing fields

#### Paired producer report (synthetic controls only)

`paired_report.py` provides `native_observations(replay_json)` and
`rust_observations(identity, assessment)` adapters for the actual producer
records, then `paired_report(inventory, native, rust)` joins by fixture path,
source SHA-256, fixture ordinal, stage ordinal, and producer. Keep the raw
producer transcript in each record. A completed empty stored channel is `[]`;
missing completion, stored-channel evidence, or stage boundary is unavailable,
never an empty result. Callback registration/observations and host phase status
are retained separately. Duplicate producer rows remain separate observations.
When `load_declarations` is explicitly supplied, its exact source/stage identity
must resolve to one declaration: missing declarations remain unavailable, while
repeated identical or conflicting declarations are reported as ambiguous and
cannot bind a producer or earn predicate credit. Distinct stage ordinals remain
independently joinable regardless of declaration order. Because declaration
ambiguity changes binding/completeness and aggregate `run_status`, prior reports
that selected or accepted one duplicate assertion are invalidated; unrelated
observations and legacy embedded-declaration mode are unchanged.
The report evaluates only stored-channel ID predicates after completion and
boundary evidence; it does not infer outcomes from callbacks or assertions.

中文：`paired_report.py` 提供 `native_observations(replay_json)` 与
`rust_observations(identity, assessment)` 适配器，并通过
`paired_report(inventory, native, rust)` 按路径、源 SHA-256、用例序号、阶段序号和
producer 配对。每条记录保留原始 producer transcript。已完成但为空的存储通道为
`[]`；缺少完成、通道或阶段边界证据时为不可用，绝不视为空。回调及宿主阶段状态
分别保留；重复 producer 记录不合并。只有完成且边界明确后才检查存储通道 ID，
不从回调或断言推断结果。

显式提供 `load_declarations` 时，必须按精确来源/阶段身份唯一匹配声明；缺失声明仍为不可用，重复的相同声明或冲突声明均标为歧义，不可绑定 producer 或取得断言分数。不同阶段序号仍按各自身份独立、有序关联，声明输入顺序不影响结果。声明歧义会改变绑定、完整性及汇总 `run_status`；此前择取或接受重复声明之一的报告失效。无关观测及旧式嵌入声明模式不变。

`producer_conversion.py` accepts the current Rust `LOGGING` row with its explicit
`audit=true|false|unavailable` and final stored-ID channel, plus the older
five-field ID-only logging row (whose audit result remains unknown). Stage rows
must arrive chronologically and exactly once through logging; malformed,
unknown, incomplete, or reopened-stage transcripts are rejected. Verify with
`cd verification/crs_offline && python3 -m unittest test_producer_conversion.py`.

Rust `LOGGING` 记录须包含当前格式中明确的 `audit=true|false|unavailable` 和末尾存储
ID 通道；亦兼容旧五字段 ID-only 记录（其 audit 结果仍为未知）。阶段记录必须按实际
时间顺序且恰好一次到达 logging；畸形、未知、不完整或重新打开阶段的转录均拒绝。
验证命令：`cd verification/crs_offline && python3 -m unittest test_producer_conversion.py`。


The opt-in `association_trial.py --named-fruit-kat` report attaches validated
startup getter rows to each synthetic stage, with a logical profile label, SHA-256
of the supplied declaration bytes (not a native read digest), producer-specific
load instance, and separate declared versus measured setting fields. Native
configuration-presence readback remains unavailable; no FNV observation is
promoted to SHA-256. Raw phase records are retained. This limited trial does not
prove engine file-read provenance or full profile admission.

The generic `paired_report` consumer requires an inventory `load_identity` and
an explicit transaction association receipt for every comparable observation:
producer load instance and logical profile identity must match exactly, and
startup observations must be present. Missing, undeclared, or cross-profile
receipts make the observation unusable for IDs, predicates, and comparison.
There is no unbound legacy-comparable mode; older records remain visible but
unavailable. Effective measurements and declaration
presence remain separate evidence; absent, explicitly unset, unknown, and a
measured false value must not be collapsed.

### Rust Engine stage bridge (limited known-answer path)

#### Executed public-API transaction input contract (T-2740)

This reproducible offline control sends actual rule bytes and one explicit request
through the existing Rust public-API stage bridge. It creates a fresh transaction,
runs request-header and logging phases, and retains raw phase and message-association
output. It supplies no headers, body, response, or connection metadata; none are
defaulted. The caller stage ID and emitted observer transaction ID are both kept.
This synthetic fruit-label control is not a CRS case or reference comparison.

```sh
cargo build --locked -p modsec-unit-replay
python3 - <<'PY' | target/debug/modsec-unit-replay --stage --retain-v1
from pathlib import Path
rules = Path('verification/crs_offline/fixtures/retained-fruit/fruit.conf').read_bytes()
print('RULES\t' + rules.hex())
print('STAGE\tcase-1\t474554\t2f6672756974\t485454502f312e31')
PY
```

Input contract: `RULES<TAB><hex exact rule bytes>` once, followed by
`STAGE<TAB><stage ID><TAB><method hex><TAB><URI hex><TAB><protocol hex>`;
optional ordered `HEADER` and `BODY` frames apply to the immediately preceding
stage. The bridge also accepts explicitly supplied response status/header/body
frames (response fields require status). Output includes per-phase host
result/error, IDs and transaction ID, plus retained message context (rule ID,
phase, message bytes and transaction association); callback logs are a distinct
channel. Preserve stdout and stderr as raw output.

This producer does not cover §5.3 exhaustively. Omitted or unestablished fields
include complete match/capture data; variable/collection history and persistence,
expiry or deletion; complete action/intervention parameters and ordering;
reference-compatible load configuration/provenance; and audit/error-log
equivalence. Do not infer missing facts. Cases requiring unsupported assertions
or unavailable inputs remain held, not passed or compatible.

`engine_stage.py` consumes the same parsed stage records as the offline adapter
and emits a UTF-8-safe hex-framed stream to the Rust `modsec-unit-replay
--stage` executable. Rules are sent once, stages remain ordered, and the Rust
consumer loads one immutable ruleset and creates a transaction per stage. Run
with locally supplied benign fixtures only:

```sh
cargo build --locked -p modsec-unit-replay
python3 verification/crs_offline/engine_stage.py fixture.yaml rules.conf TEST_ID \
  --runner target/debug/modsec-unit-replay
```

This wire-through supports method, URI, version, ordered request headers, and
text request body/data. Header pair lists preserve repeated names and empty
values; ordinary YAML mappings remain constrained by YAML's duplicate-key
model. Inputs are UTF-8 encoded as bytes and hex-framed without normalization.
The BODY frame preserves absent versus explicitly empty input; arbitrary bytes
are carried as hex. The Rust bridge invokes request-body processing only for
non-empty bytes, matching the supplied v3.0.17 runner declaration
(`appendRequestBody` and `processRequestBody` are guarded by `!body.empty()`).
Header and body processing use the public Rust `Request` and `Transaction` APIs.
Unsupported fields and unevaluated predictions are explicitly listed; the Rust
output reports actual load diagnostics, header/body outcomes and stored message
IDs. Replay evidence is limited to selected supplied benign fixtures and known
answers; it does not claim full FTW or CRS compatibility. No corpus transactions
are part of this bridge. The general FTW adapter/native reference runner is
unchanged.

The native transaction `m_rulesMessages` collection is the ordered stored rule-message channel. Server callback records are a distinct host callback channel and may be empty even when transaction messages were stored (or vice versa); retain and report them separately. A missing field in a fixture is not equivalent to an explicit empty value or the FTW harness default. Reports must distinguish unsupported input/predicate, unavailable observation, observed empty value, and failed assertion; only evaluate a predicate against a channel with a confirmed observation.

## Selected multi-stage observation (not a parity result)

The scoped offline sequence run covered two selected multi-stage cases (8 expected log-ID assertions total) using the generated 27-file profile and native v3.0.17 runner. All 8 expected-ID assertions failed. This records only the observed assertion outcomes for those selected fixtures; it does **not** establish CRS parity, official divergence, or a complete suite result. Cause and attribution remain pending. Preserve the raw run report and fixture inventory alongside any reproduction; do not infer an engine defect from these assertions alone. Adapter/profile/native known-answer controls pass locally, but establish transport and observation behavior only, not fixture compatibility.

The public-engine stage bridge now invokes phase-five logging after each transaction's available request/response stages. Its `LOGGING` observation reports the actual engine outcome, audit eligibility (`true`/`false`/`unavailable`), and accumulated message rule IDs; it does not dispatch or write audit records. A failed rules load remains a failed load, and fixture assertions remain explicitly unobserved unless separately evaluated.

The real Rust stage producer has a fruit-only known-answer control in
`verification/unit-replay/tests/stage_stream.rs`:
`cargo test --locked -p modsec-unit-replay --test stage_stream fruit_controls_bind_supplied_protocol_headers_and_phase_five_to_each_stage`.
It supplies two ordered stages, HTTP/1.0 request protocols, repeated `X-Fruit`
response-independent request headers (including an empty value), and checks
apple/pear rule IDs. Negative controls alter the supplied protocol and pear
header bytes and require their corresponding rule IDs to disappear. A phase-5
only message is absent from earlier phase observations and appears in each
`LOGGING` transcript after headers. This proves bridge transport and producer
behavior against synthetic rules, not FTW fixture assertions or v3.0.17 parity.
The existing load-failure/partial-transcript controls remain separate: failed
load emits no phase-5 observation; missing rows are unobserved, policy-skipped
empty body is `not_called`, and observed empty message lists are empty rather
than unavailable. Neither stored transaction messages nor host callback
records stand in for the other channel. Direct response-protocol mapping is
not implemented by this bridge; the supplied protocol control here is the
request protocol. No corpus was opened or run.

## Reporting-only inventory join

`prepared_ingress.py` provides a pure ingress for already-prepared synthetic producer records. Call `ingress(inventory, records, root=..., digest_source=...)` with explicit caller attestations; records must repeat both bindings. Absolute paths are accepted only beneath that root, relative paths are root-relative, and exact inventory digest plus a strict nonnegative integer ordinal are required. Basenames are never joined. Original records, unknown assertions, failures, duplicate rows, and producer/native return codes remain visible; unbound records carry reasons and never become passes. This module does not execute runners, replay, fixture parsing, or predicates. KAT: `python3 -m unittest discover -s verification/crs_offline -p 'test_prepared_ingress.py'` (synthetic fruit labels only).

`join_ledger.py` joins a saved inventory JSON document and an array of already-recorded stage reports (`--inventory` and `--reports`). It does not invoke an engine, parse fixtures, or evaluate predicates. Exact path/ordinal/source-hash identity is used; repeated identities remain repeated and are flagged. The full source reports (including raw transcript encodings), inventory status, stage ledger rows, transcript completeness assessments, transport/read/timeout/parse indicators, and prepared assertion states remain available in output. Missing and extra reports are explicit. Transport reliability, transcript completeness, and assertion evaluation are separate; a zero process exit does not establish completeness or success. Predicate support/evaluation is a later increment.

Focused synthetic KATs: `python3 -m unittest discover -s verification/crs_offline -p 'test_join_ledger.py'`. No engine executable or corpus is needed.

### Replay identity and prepared stage metadata

`replay.py` captures fixture bytes once per invocation and feeds that exact immutable byte string to both the parser and SHA-256 evidence field. The source path is resolved beneath the selected evidence root and emitted root-relative (including in each stage identity); missing and out-of-root files fail explicitly. Thus equal basenames in different subdirectories remain distinct. The CLI uses the current directory as evidence root; invoke it there with a relative fixture path. Programmatic callers may pass `root`; when omitted, the filesystem root (`/`) is the shared evidence root, preserving directory components for the existing entry point. It rejects missing labels and ambiguous duplicate `test_id` labels; `--ordinal N` selects a matching zero-based test position. Decoded metadata, stage order, input and expectations remain available. The synthetic fruit-label stub-runner KATs exercise this identity boundary only; they do not inspect corpus content, establish compatibility, or authorize replay of official data.

#### Producer-to-predicate KAT and evidence invalidation

`test_engine_stage_kat.py::test_predicate_projection_consumes_real_producer_output_and_changed_evidence` builds a synthetic fruit-label case, invokes the actual Rust `--stage` producer, and passes its stdout to predicate projection. Changing only the fruit header changes stored IDs and turns both the positive and negative ID predicates from passed to failed; the phase-five marker remains separately observed. Create the pinned disposable Python environment using the `pip install -r verification/crs_offline/requirements.txt` instructions above, and build the producer using `cargo build --locked -p modsec-unit-replay`. Rerun this Python KAT and the Rust `fruit_controls_bind_supplied_protocol_headers_and_phase_five_to_each_stage` test if producer transcript framing, stored-message channel, projection semantics, or rule/stage framing changes. These synthetic checks do not validate host status predicates, corpus behavior, full-suite behavior, or engine compatibility.

The adapter's optional `--file-profile-root` path exercises only the fixed local fruit profile (`main.conf`, then `a.conf`, then `b.conf`); it invokes Rust with `--stage --file-evidence` and retains the producer's raw stdout/stderr and source receipt. A result is incomplete unless the ordered resolved paths, exact expected bytes, lengths, and producer identities match. Default inline `RULES` mode is unchanged. The entry-point KAT also verifies ordered-file mismatch and failed-load outcomes. This is synthetic adapter conformance, not corpus or engine compatibility evidence.

#### Paired stored-ID report (reporting only)

`paired_report.py` independently binds native and Rust observations using exact source path, SHA-256, test ordinal, stage ordinal, and producer identity. Raw producer records are retained. Valid keys that do not match inventory appear in `unmatched` with their key, raw record, and index; malformed-key records remain in `malformed`. Duplicate records remain distinct. Identity matching does not prove producer authenticity or source attribution. Completed logging, explicit stored-channel observation, and the native stage boundary are required before any ID predicate is evaluated. A completed empty ordered ID list is meaningful; absent rows, callback-only records, or incomplete logging/boundaries are unavailable, not empty. Duplicate IDs and order are preserved. Expected predicates, status, callbacks, and transport never stand in for actual IDs.

`producer_conversion.py` adds a narrow transcript-to-report path. `discover_source(inventory, path, ordinal)` resolves a unique inventory source identity, including its digest; `convert_native` and `convert_rust` validate LF framing, load completion, lifecycle/stage records, then extract only each producer's stored rule-ID channel. Feed those rows separately to `paired_report`. Conversion is not runner orchestration, authenticity attestation, general FTW support, or a claim that arbitrary source attribution is proven. Synthetic fruit KAT: `python3 -m unittest discover -s verification/crs_offline -p 'test_producer_conversion.py' -v`.

Run ordinary synthetic fruit controls (no corpus or runner): `python3 -m unittest discover -s verification/crs_offline -p 'test_paired_report.py' -v`. The report now keeps `missing`, `unsupported`, and incomplete/unattested observations separate from complete records, and reports an actual-ID comparison only when exactly one complete record exists for each producer. Assertion disposition is independent of that comparison: matching failed assertions can still have equal actuals, or different actuals. KATs cover overlapping ordinals across distinct source files, reordered producer rows, both-same and both-different failed actuals, duplicate ambiguity, and unavailable statuses, alongside the existing stage, empty, and unmatched controls. `paired_report` accepts normalized rows; the bounded `producer_conversion` APIs convert producer transcripts, but do not attest authenticity, run fixtures, or establish compatibility. Earlier conclusions that substituted predicates/callbacks/status/transport for actual ordered IDs, treated missing logging/stage boundaries as empty, or dropped unmatched producer records are invalid; retain their raw references but mark assertions unsubstantiated pending fresh paired records. The Chinese-language instructions follow.

Run the ordinary synthetic fruit controls (no corpus or runner): `python3 -m unittest discover -s verification/crs_offline -p 'test_paired_report.py' -v`. Five KATs cover distinct IDs in two stages, a swapped second-stage ID (both assertions fail), completed-empty versus missing/incomplete logging, distinct actual orders with the same predicates, and valid wrong-digest/ordinal observations retained as unmatched. This is not observation production or compatibility evidence. Earlier conclusions that substituted predicates/callbacks/status/transport for actual ordered IDs, treated missing logging/stage boundaries as empty, or dropped unmatched producer records are invalid; retain their raw references but mark those assertions unsubstantiated pending fresh paired records. The Chinese-language instructions follow.

## Initial profile provenance manifest

Generate a deterministic source-only record (no FTW scenario/rule payloads are read) with:

```sh
python3 verification/crs_offline/initial_manifest.py /opt/owasp-crs-4.31.0 verification/crs_offline/initial-profile-manifest.json
python3 -m unittest discover -s verification/crs_offline -p 'test_initial_manifest.py'
```

The manifest hashes setup, ordered include sources and upstream regression README/conftest/config.ini. It reuses `profile.py`, records its 27-file generated load order, and distinguishes it from FTW's documented DetectionOnly plus SecAction 900005 settings. Upstream `conftest.py` defaults to modsec2-apache; this record explicitly selects the `modsec3-nginx` metadata section and its log path. README describes tuning injection into setup, but this does not prove injection/application in this locally generated profile. Effective installed runtime setup is unavailable here and marked unavailable; no applied state is inferred from filenames. The CRS version and commit are assignment-pinned metadata, not independently verified from local git metadata.

The generator extracts the documented 900005 settings from README and validates conftest default plus the selected config section before writing; changed/missing facts fail closed. It validates the observed generated include sequence against the expected sequence. KATs use temporary synthetic fruit data to exercise ordered control, reorder/missing drift rejection, missing metadata, wrong version, changed setting and wrong harness selection. They do not run scenarios or rules; controls are not engine behavior evidence.

#### Explicit local file-profile startup (synthetic KAT only)

The Rust stage executable also has an opt-in file-backed mode. The root is a
local CLI argument, never read from a fixture or stage frame; `RULES` frames are
rejected in this mode. Memory mode (`--stage` plus one `RULES` frame) remains
unchanged. For an isolated benign tree, run `target/debug/modsec-unit-replay
--stage --file-profile /absolute/local/root.conf` and send ordinary `STAGE`
frames on stdin. It calls public `Engine::load_file`, so local `Include` order,
configuration, and missing-include errors are real engine effects. A separate
stderr `file_profile` marker identifies the selected root; it does not alter
the existing stdout transcript. The paired native runner accepts the same
`--file-profile LOCAL_ROOT` selector (`native_runner --file-profile
/absolute/local/root.conf`). Never pass corpus paths or stage-controlled paths.
The scoped KAT is `explicit_file_profile_loads_in_include_order_and_reports_missing_include`:
synthetic fruit rules assert both include-order outcomes and an actual missing
include error. It is not a corpus or compatibility run.

Reproduce the executable paired KAT (requires the locally installed native
v3.0.17 development library, `pkg-config`, C++17 compiler, and Cargo):

```sh
python3 verification/crs_offline/file_profile_pair_kat.py
```

It builds the existing native stage producer and Rust public producer, creates
only temporary benign fruit-label files, and checks actual ordered rule IDs,
reversed include order, fresh matching/nonmatching transactions, and an explicit
missing-include failure before either producer emits transaction output. File
configuration inputs, successful load counts, and effective rule observations
are checked separately. No corpus, network, or security scenario is used.

### Synthetic paired file-profile KAT

`test_static_file_profile_pair.py` runs both local producers against the same immutable fruit fixture bytes and one fixed three-file profile tree. Each producer loads that tree once and observes two ordered stages in fresh transactions. The Rust source receipt is checked independently; native invocation, loader output, stdout, stderr, and exit status remain separate evidence. A single `paired_report` joins both observed sides by fixture digest, test ordinal, and stage ordinal. Producer assertion dispositions are distinct from comparison of retained ordered IDs. This narrow local KAT is not a compatibility claim and does not establish that Rust proves native file reads. Missing, malformed, altered, or absent evidence remains unavailable, not a verified pairing.

### Ordered measured stage outcomes (synthetic fruit KAT)

The Rust stage assessment retains each actual process-call result and the
separate terminal audit decision as ordered observations with raw records.
Native replay likewise retains actual request/response call-group return values
and the phase-5 logging return value under `native_api_call_return`, distinct
from transaction rule messages and callback logs. These are runner/API return
values, not HTTP statuses and not interchangeable Rust phase outcomes. A
missing call group remains absent; native return-code and stage boundary
records remain separate evidence. `test_replay` includes absent and positive
controls. Run the targeted tests with the pinned Python environment described
above; invoke child adapters using that environment's interpreter (`sys.executable`)
so its pinned PyYAML is inherited.

The static file-profile KAT additionally captures actual native output from
the same two-stage fruit producer, then changes only emitted request and
logging numeric fields to malformed values before passing those bytes through
the replay parser. It verifies raw-row retention and invalid-stage evidence,
plus an absent request-row control. The producer does not emit a response-call
row for this request-only profile; that channel is explicitly checked as
unavailable rather than fabricated or claimed tested by mutation.

The public native runner also emits additive `PHASE` rows at each actual
lifecycle call site. Each row includes the transaction's public `m_id`, the
specific call, and its integer return value; a call skipped after an earlier
error or because its body was empty is explicitly `unavailable`. This differs
from the legacy `BOUND/HEADERS` request aggregate, which can include request
body processing. The native KAT covers a two-stage response case with successful response-header
calls and a nonempty first-stage response body. It binds each actual return row
to that stage's `TX` transaction ID; the empty second-stage response body remains
`unavailable`. This is a real replay producer KAT, but not yet a cross-producer
association-report channel.

## Transaction association KAT (named synthetic cases only)

`association_trial.py --named-fruit-kat` is a producer/consumer association
known-answer test, not a CRS replay. It invokes only the explicit local native
and Rust producer modes with two fruit-labeled request transactions per
producer, preserving raw streams and per-client JSON records. Public transaction
IDs bind construction, startup getters, actual phase/logging returns, and
retained message context; native callbacks are independently joined by their
public transaction ID and checked against raw message bytes. The consumer rejects
missing, duplicate, swapped-stage and conflicting associations, including equal
rule IDs, and reports valid but different retained messages as a difference.
Declared settings and effective getter observations remain distinct. Run only
with a private output directory and built producer binaries:

```sh
python3 verification/crs_offline/association_trial.py --named-fruit-kat \
  --native /tmp/native_runner --rust target/debug/modsec-unit-replay \
  --out /tmp/fruit-association
```

The producer consumer feeds the validated phase/value receipts into
`paired_report.py`; the emitted `paired_report` keeps each client's transaction
ID, raw phase results and retained-message records, while pairing only on
fixture/stage identity. Raw outcomes remain distinct from expected-predicate
verdicts. A complete/equal report is possible only after both client-bound
logging observations pass association validation. Synthetic fruit labels are
ordinary local data, not persistent identities. Public response/body phase
binding remains outside this narrow KAT; it makes no claim about any official
suite run.

The named `synthetic-local-loader-kat-v1` uses `fruit-loader-manifest.json` as an external source-only declaration of the common profile root, engine setting, exact local fixture sources and include order. Rust's measured `SOURCE` receipt carries requested and resolved path bytes, canonical ancestry, ordered index, byte length and FNV byte observation from the actual loader reads. The validator checks all of these against the manifest-backed expected profile; FNV is not a cryptographic claim. Raw output remains retained. Native execution currently has no measured per-source read/ancestry receipt: native fixture/configuration identity is not proof of its actual file reads. This KAT is only benign synthetic local conformance. Full-profile integration still requires binding the applicable external profile manifest, settings and include order and obtaining appropriately measured Rust/native source evidence; it does not satisfy full CRS integration or compatibility obligations.
# Fixed-profile enrollment aggregate comparison

Run `python3 verification/crs_offline/compare_fixed_aggregates.py` for the
fixed-name, hash-verified, load-only comparison of the native public-API probe
and Rust enrollment readback. It builds/runs only these bounded startup modes,
prints compared-field and difference names only, and reports a single-side
failure as unavailable (the failing side is named). It never starts
transactions, emits rules/IDs, accepts a profile path, or runs corpus tests.
The current local run reports all 10 aggregate fields available and equal;
this observation is specific to the installed sources and configuration.

# 固定配置登记汇总比较

运行 `python3 verification/crs_offline/compare_fixed_aggregates.py`，即可对
native 公开 API 探针和 Rust 登记回读执行固定名称、哈希校验、仅加载比较。
它只构建/运行受限启动模式，仅输出比较字段及差异名称；单侧失败报告为不可用
并标明失败方。不会创建事务、输出规则/ID、接受配置路径或运行语料测试。
当前本地执行结果为 10 个汇总字段均可用且相同；此观察仅适用于当前安装源码
和配置。

### Fixed-profile same-load metadata association

`same_load.py` exposes `same_load(profile, inventory, run_id, receipts)` for a
reporting-only join of the immutable fixed declaration to externally collected,
per-producer load receipts. A receipt must repeat the run identifier, canonical
source root, fixed declaration SHA-256, producer, measured load-instance ID and
observations. Different instances stay separate even for identical profile
bytes. `native_read_receipts` is rejected until a validated receipt schema exists; current clients provide none, so source-read evidence remains `unavailable` and is never synthesized from manifest entries.
Effective settings and provenance remain unavailable unless separately measured.
This does not attribute transactions, prove source reads, or claim multiple loads
are one load. It accepts only the fixed profile (2165 bytes; SHA-256
`0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`).

Run metadata KATs with `python3 -m unittest discover -s verification/crs_offline
-p 'test_same_load.py'`. These use synthetic receipts plus the actual fixed
profile declaration; they establish join behavior, not an engine load or CRS
compatibility. No fixture corpus is emitted.

`python3 verification/crs_offline/actual_same_load.py` is the bounded actual
load-only demonstration: it invokes the existing fixed-profile Rust and native
clients once each, records their process-scoped load-instance identifiers and
allowlisted aggregate observations, and joins them to this declaration. The
Rust client reports its existing 29-read count and verified root-byte match;
this adapter does not expose per-source bytes. Native source-read receipts and
transaction provenance remain unavailable. These are two separate loads, not
one shared load. The report emits only aggregate metadata and digests.

#### Retained measured fields and T1050 correction

#### Two-producer fruit retained-label KAT

The synthetic public-native fixture is also routed through the ordinary `convert_native` entry point, then into the existing paired report alongside the checked-in Rust stage producer. The adapter validates observed return records, engine states, transaction IDs, message positions and snapshot/message counts before setting availability fields. Reproduce the locked fixture run with:
`PYTHONPATH=verification/crs_offline python3 -m unittest test_producer_conversion.ProducerConversionTests.test_two_measured_fruit_producers_join_without_invented_load_receipts`.
The broader scoped regression is `PYTHONPATH=verification/crs_offline python3 -m unittest test_producer_conversion test_paired_report`. Evidence and limitations are in `verification/gaps/CRS-RETAINED-FRUIT-PAIR-001.md`; these synthetic observations do not supply load/association receipts, so comparisons remain unavailable. No compatibility, authenticity, or coverage claim is made.

The earlier #768 implementation joined the measured process/load identities but retained only a subset of each client’s aggregate. That loss made the joined result insufficient to review complete phase counts, ID digest, chain totals, and effective settings. `actual_same_load.fields()` now requires exactly one well-formed instance of every required field and keeps the complete observation on that original instance: all phase-array entries (including whitespace-separated Rust/native forms), the SHA-256 key, chain count, and five effective Rust settings. Contradictory duplicates, malformed values, and partial settings fail closed; parsing does not fill values from the declaration. Unavailable native read receipts and provenance remain explicitly unavailable, and no source provenance or parity is inferred from aggregate counts.

Run the exact-format synthetic KATs with `python3 -m unittest discover -s verification/crs_offline -p 'test_actual_same_load.py'` and association regressions with `python3 -m unittest discover -s verification/crs_offline -p 'test_same_load.py'`. The KATs exercise complete Rust and native client records and missing, malformed, duplicate, and contradictory-field negatives. The retained §5.5 record is `verification/gaps/T1050-startup-aggregate-retention.md`. Actual joined output is restricted to the reviewed fixed-profile startup load-only clients; no scenario content or transactions are read or run.

Each same-instance observation now also carries `raw_aggregates`, containing only the validated original lexemes for the allowlisted fields emitted by that producer (`load`, `receipts`, `id_buckets` for Rust; `profile_loaded` and `marker_placements` for native, plus the shared aggregates and settings). Typed fields remain unchanged. Phase accounting follows both producers: valid histogram bins exclude invalid phases, so `sum(bins) + invalid_phase == groups`; invalid phases are preserved and do not invalidate this accounting identity. Unknown output tokens and other process output are never retained. Native read receipts/authentication remain unavailable. The exact current fixed-profile fields and reconciliation of the earlier native projection/digest are documented in both adjacent `verification/enrollment-readback/README.md` language versions: historical `0,0,182,294,43,105,13` / `85aa…` belonged to the pre-`eb6b1ef8` lifecycle-phase probe, while this run emits `0,182,294,43,105,13,0` and digest `037e…` on both producers. This is source-backed projection history, not an inferred parity claim.
#### Producer transcript converter contract

`producer_conversion.py` accepts the current Rust `STAGE ... audit=<decision> <IDs>` logging record and the explicitly supported older `STAGE ... <IDs>` record. It preserves the current audit decision (`true`, `false`, or `unavailable`) and ordered stored IDs; older records expose audit as unknown (`None`), never a default. The native converter accepts the current PHASE/TX/BOUND/RETAIN stored-message receipts and the older request/rule/stage projection. Callback `log` messages stay a distinct channel. Both converters reject malformed or incomplete receipts and chronological gaps/regressions; they do not sort producer output into apparent validity. Compatibility here concerns converter framing only, not engine parity or suite verdicts. Reproduce using `cd verification/crs_offline && python3 -m unittest test_producer_conversion.py` (synthetic fruit-label KATs only).

# Paired report expectation coverage

`paired_report.py` currently evaluates only `log.expect_id(s)` and
`log.no_expect_id(s)`. Other original expectation families and unknown log
predicates are retained as `not_evaluated`; a mixture yields `partial_pass` or
`partial_fail`, never a full assertion verdict. An empty or absent assertion
set is unavailable. Full stage completeness still requires a unique complete
observation from each producer and attributable records. Legacy output remains
a reporting subset, not evidence that an original suite stage fully passed.

Run deterministic hand-built controls with:

```sh
cd verification/crs_offline && python -m unittest test_paired_report
```

### Stage linkage and startup evidence (PR #913)

Current native PHASE/TX/BOUND/RETAIN conversion preserves observed startup state separately from any caller-supplied effective-load receipt. Pairing requires those startup facts to agree; contradiction withholds comparison and assertions. The two-stage end-to-end synthetic KAT includes repeated IDs and a receipt mutation. Older transcript shapes only establish their emitted fields and do not manufacture startup provenance. Historic records depending on ambiguous or shifted stage association are unverified for the affected stage; no historic run was rerun or reclassified. See `verification/gaps/T1050-stage-receipt-linkage.md`. These are offline adapter controls, not producer/engine or suite results.

**T1051 partial slice:** `bind_load_observations` links caller-supplied startup/load facts by exact path, digest, test ordinal, explicit stage ordinal and producer. It rejects missing, duplicate, extra, malformed, or conflicting bindings; equal load labels do not erase stage position. Rust LOAD/STAGE transcripts contain no independent ENGINE_STATE witness, so legacy rows stay unknown unless separately supplied. Native registration remains a separate native-only observation. These synthetic KATs are not producer authenticity, suite, or compatibility evidence; unmeasured fields remain unknown.

### Separate load declaration input (T-1830)

`paired_report(..., load_declarations=...)` accepts declarations independently
of inventory expectations. Its `entries` list binds `path`, `sha256`, case
`ordinal`, and `stage_ordinal` to a `producers` mapping. A position must resolve
exactly once; absent or duplicate positions remain unavailable. This establishes
linkage only, not authenticity. Measurements are never derived from declarations.

Reproduce using the verification-only pinned dependency (Python 3.11):

```sh
python3.11 -m venv .venv
. .venv/bin/activate
python -m pip install --requirement requirements.txt
python -m unittest discover -s . -p 'test_producer_conversion.py'
```

### Cross-adapter admission boundary (unavailable)

Converted positions in this adapter are not admitted by `verification/reference-regression/inventory_report.py`'s `receipt_admission.admit`. The interfaces do not share a declared identity/position contract: this adapter uses its own inventory and producer-association shape, while reference-regression admission requires `files[].tests[].identity` and paired native/Rust row envelopes. No checked converter-to-admission bridge supplies side-specific source, stage, and registration evidence. Consequently these converted positions remain unavailable for reference-regression receipt admission; no field renaming or inferred identity is performed. The first missing boundary is an explicit typed mapping from converted position records to retained inventory positions, validated against each side's actual source identity/digest and stage evidence. This is not a suite result.

The scoped negative-boundary component KAT is `python3 verification/reference-regression/test_cross_adapter_admission_kat.py` (one test; passed). It calls the current `_identity` and `inventory_report.report` interfaces with hand-authored synthetic fruit records, confirms that the converted-side identity has no admitted inventory join, and checks the receipt's unpaired/ambiguous disposition. It does not call the converter/binder pipeline or implement the missing bridge, and establishes no positive cross-adapter admission, engine behavior, or suite coverage.
## Native retained-message observations

Current native transcript conversion preserves each supplied `RETAIN` record, in order, as `stored_messages` with rule ID, transaction ID, phase and original message hex bytes. `actual_ordered_ids` remains the existing ID-only projection/judgment. Callback `log` records remain separately available as `callback_logs`; the converter makes no equivalence claim between callback and retained channels. Hex framing is validated, but empty bytes are preserved. This is transcript conversion evidence only; it does not authenticate a producer or establish undocumented Rust-side behavior. See `verification/gaps/CRS-RETAINED-BYTES-001.md`.

The earlier broad discovery disclosed three failures outside this focused check. Their tested revision, test identities, command/environment limits and unknown causes are recorded as open verification issues in `verification/gaps/CRS-RETAINED-BYTES-001.md`; they are not suite credit and were not rerun during the scoped follow-up.

### Optional supplied retained-message labels

`convert_rust(raw, source, retained_messages=...)` accepts only an explicit caller-supplied sequence of inert data records (`stage_ordinal`, `position`, `phase="LOGGING"`, `rule_id`, nonempty `label`). It validates exact positional correspondence to transcript IDs, including repeated IDs, then carries the separate channel through load binding and paired reporting. Omitting the argument means unavailable; supplying `[]` means an explicitly observed empty sequence (valid only where the ID list is empty). This channel never derives bytes from bridge output, callback text, rule messages, or engine execution; it does not establish authenticity or alter ID-only comparisons. KAT: `python3 -m unittest test_producer_conversion test_paired_report` from this directory.

### Legacy schema compatibility correction

The initial opt-in implementation added default keys to report observations without an explicit retained-message channel. The corrected implementation preserves the exact prior observation key set on that path; retained-message keys appear only when the Rust converter receives an explicit observation argument. Independent static counting found **11 + 20 = 31** test methods in the two named modules; an earlier 11 + 21 statement was erroneous. Of 23 independent legacy-shaped differential observations, 11 had the unintended added keys (not behavior/judgment changes); 12 were byte-identical. This correction removes the keys when unavailable. Historical discovery failures remain unknown and unclassified; they were not rerun and receive no suite credit.

### Retained Rust message bridge KAT

`python3 -m unittest test_producer_conversion` includes an isolated integration KAT that runs the built `modsec-unit-replay --stage --retain-v1` executable on internally authored fruit-only phase-1 rules and two fresh transactions. Its actual transcript passes through `convert_rust` and `paired_report`; the fixture asserts actual stored message bytes, ordered repeated tags, a present empty tag vector distinct from omitted tags, transaction-local IDs, and a no-match empty observation. It does not invent the native side: the report's paired comparison remains unavailable. This is a local producer/decoder/report regression, not suite credit or an engine compatibility claim. §6.4 affected object: verification `modsec-unit-replay` stage producer; no unsafe was added or changed.

### Native retained-fruit report receipts

The fixed native retained-fruit conversion path carries measured load input bytes,
load return, load-instance label, and transaction ID into each paired-report
observation. These are raw producer observations, not inventory identity or proof
of profile equivalence. Without independent binding evidence, the report keeps
actual comparisons unavailable. The integration KAT asserts preservation through
conversion and reporting.

### Supplied Rust load and transaction receipts (synthetic consumer)

`bind_rust_receipt_bundle(rows, bundle)` binds a caller-supplied
`modsec-rust-load-receipts-v1` object: an exact `source_identity` (path, SHA-256, and source ordinal) matching every supplied Rust row, one exact load input (hex, where `""`
means explicitly empty and a missing field is invalid), one successful load
instance, and one transaction receipt per stage ordinal tied to that instance.
It preserves these inert supplied values on converted Rust rows and through
`paired_report`. This is not producer output or a measurement claim. The report
keeps comparison unavailable unless the independent inventory declaration,
profile, startup observations, and transaction linkage also validate. Legacy
rows without receipts retain their former shape and receive no fabricated
receipt. Synthetic KAT: `python3 -m unittest test_producer_conversion
test_paired_report` from this directory.

### Strict measured Rust receipt binding (opt-in)

`bind_measured_rust_receipts(rows, bundle, load_bytes)` is an opt-in stricter
consumer: it requires the legacy receipt structure, exact independently supplied
LOAD bytes, and equality of each receipt transaction ID with the corresponding
already-parsed observer ID. Stage ordinals must map uniquely through the binder;
reordering receipt-array entries is harmless. Missing observer IDs, swapped or
duplicate IDs, detached stages/loads, missing bytes, or unequal bytes are
rejected. Present-empty bytes remain distinct from absent bytes. The legacy
`bind_rust_receipt_bundle` remains caller-supplied association only and preserves
its prior shape/behavior; it is not silently upgraded. Neither API authenticates
who produced the sidecar or proves filesystem identity. Fixed Rust smoke command
and complete converter/binder/report KAT, using only the checked-in synthetic
retained-fruit inputs and inert in-memory receipt mutations: build with
`cargo build -p modsec-unit-replay --locked`, then
`python3 -m unittest test_producer_conversion test_paired_report` from this
directory. No native runner, general suite, policy, network, or intervention is
used. These checks do not establish native equivalence or broad compatibility.
The actual producer smoke is `target/debug/modsec-unit-replay --stage --retain-v1
--load-receipts-v1 < verification/crs_offline/fixtures/retained-fruit/rust-input.txt`.
It exercises exactly the checked-in two synthetic GET stages and their fixed
rules; the consumer KAT also passes a measured row through `paired_report` and
rejects a swapped ID before reporting. The smoke demonstrates observer IDs and
receipt emission for this run only: IDs are process-local, repeated runs may
reuse them, and the sidecar is neither authenticated nor proof of filesystem
identity or engine compatibility.
# Ordinary-request construction authority boundary

## Ordinary-request construction authority boundary

Inspection of the mounted `/opt/owasp-crs-4.31.0` export found that its
`.github/workflows/test.yml` declares `GO_FTW_VERSION: '2.3.0'`, downloads the
`coreruleset/go-ftw` release asset, and invokes `ftw check` and `ftw run` for
three regression targets. Its `quantitative.yaml` separately declares 2.5.0
and invokes `ftw quantitative`. The export has no `.git` metadata, so these
observations do **not** establish that it is commit
`af4996c059bb1bdfc269f685b5c816d33027f242`; that commit's workflow contents
remain unverified. In the same export, `tests/regression/requirements.txt`
pins Python `ftw==1.3.0`, and `CRS_Tests.py` imports that package and uses its
`TestRunner.run_stage`. This establishes a separate Python harness in the
export, not which implementation constructs requests for CI's go-ftw run.
Neither workflow nor these Python entry points establish effective request
bytes.

No local go-ftw 2.3.0 executable or version-matched implementation source is
available. Therefore ordinary request completion remains unresolved: this
adapter does not infer automatic headers, `Content-Length` behavior, or method
and body serialization. It preserves explicitly supplied fixture values and
absence separately, but does not treat either as effective wire fields. A
bounded implementation of effective request semantics requires both (1) a
locally verifiable CRS export at the pinned commit (or trusted pinned workflow
source) and (2) the go-ftw 2.3.0 implementation source or binary accompanied by
trusted provenance/version evidence. Python ftw 1.3.0 is not a substitute for
that consumer. Until then no defaults are materialized; no request is
dispatched and no network activity is performed.

### Full-profile source-bound receipt

`full_profile_evidence.py` verifies the mounted reference package (`SHA256SUMS`
using isolated Python), checks its declared CRS release/Appendix A commit/archive
pin, fingerprints every regular file in the local CRS export, and joins those
facts to a successful `startup_receipt.py` result. It re-hashes every source
snapshot against current bytes, and requires the exact setup plus 27 ordered
rule-file paths. The command emits `crs-full-profile-evidence-v1` and fails
closed on held/incomplete receipts or any mismatch:

```sh
python3 verification/crs_offline/full_profile_evidence.py \
  /path/to/startup-receipt.json /path/to/full-profile-evidence.json
```

This establishes local source identity and observed Rust ordered file reads
when the joined receipt contains them. `/usr/local` ModSecurity v3.0.17's
unmodified public API does not expose per-file include telemetry; a successful
load plus public finite readbacks are reported, never promoted to native
per-file reads. The fixture export lacks `.git` and the pinned archive bytes,
so the authoritative pinned commit provenance is recorded, but the local tree
cannot be cryptographically proven identical to that commit. A measured tree
hash is an identity for this run only. No full semantic compatibility or stage
readiness follows from a startup receipt.

### Bounded actual-run batch coordinator

`actual_batch.py` is a separate coordinator over `original_stage_pair.py`; it
runs only explicitly selected `(source_path, ordinal)` pairs and never selects a
profile implicitly. Its inventory bytes are SHA-256 pinned in the batch report,
per-row commands/stdout/stderr/return codes and complete child reports are
retained, and duplicate selections, missing/unparsed identities, incomplete
reports, nonzero exit and any held child make the batch incomplete. The bound
`--limit` prevents accidental corpus-wide execution. `effective_host_claim` is
always false: the profile supplied is configuration provenance, not evidence
of effective host state. Batch `complete` means every selected original stage
has attributable complete observations, not that fixture assertions passed or
that clients agreed. Complete disagreements and failing assertions are kept as
evidence distinct from holds and execution faults.

KATs: `python3 -m unittest discover -s verification/crs_offline -p 'test_actual_batch.py'`.
A batch invocation takes a JSON selection array and explicit executables/profile;
see `python3 verification/crs_offline/actual_batch.py --help`.
