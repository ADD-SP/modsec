# Original local REG pairs

`paired.py` adds real pristine installed v3.0.17 public C++ API runs to the staged
original records. This is an incremental **partial-observable** executor, not
suite completion or a full compatibility verdict. `execute.py` remains the
legacy Rust-only path. CRS clients are separately maintained by T2767; no shared
client conflict was identified.

```sh
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection verification/modsecurity-regression/local-functional-files.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-pairs
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
cargo test -p modsec-reference-regression-replay --locked
```

Output must be new. Exit 1 means an original scored assertion failed on either
side, **not a tool malfunction**; exit 2 means selection/inventory/process or
predicate faults. Raw outputs, exact frames, original predicates and their exact
subjects/outcomes remain in `results.jsonl`. Every original inventory ID remains
present; unselected, disabled, source-condition, projection and admission failures
stay held. Original inputs and expected objects are not rewritten. Each selected
source JSON file is copied byte-for-byte; `(case_id, source_sha256)` binds records.
The manifest saves binary/source/archive/lock hashes, commands, compiler versions,
runtime library linkage and allowlisted non-sensitive build metadata. Each native
result includes `whoAmI()`; non-v3.0.17 runtime results are faults. Reproduction
requires the pinned offline Appendix A image and recorded repository SHA.

## Explicit in-memory includes

For synthetic adapter KATs only, a replay record may add `include_source_map`:
`{"allowed":["rules/a.conf"],"sources":{"rules/a.conf":"..."}}`.
Only exact `Include logical/name` lines are expanded, recursively, from these
caller-provided strings; no path is opened or normalized. Names must be safe
relative logical names and explicitly allowlisted. A missing source or a name
outside the map rejects the record before either engine is invoked. Successful
reads are emitted as `include_source_map.receipts` in encounter order. The
resulting resolved rule list is framed identically for the native and Rust
replayers. The field is optional and does not alter existing official records,
their source hashes, assertions, or held-row inventory. These KATs do not claim
that arbitrary upstream include semantics or the seven historically held rows
are implemented.

## Semantics

Both sides use only public APIs, in-memory logs and synthetic local transactions;
no HTTP, shell hooks, file operators, persistent collections, audit destinations,
remote rules, includes or XML/multipart body processors are admitted. Explicit JSON
and form processor controls are admitted. This grammar is
not a general SecLang sandbox. All multipart requests are held to exclude possible
processor file effects; environment macros and unknown variables/actions/operators
are held. For selected fixtures, numeric HTTP versions use the source-preserved
JSON number lexeme on both sides, without numeric reformatting or defaulting. An
explicit version with an absent, unsafe or unavailable numeric token remains held.
Original metadata and expectations remain unchanged. Missing fields use the
documented upstream empty/zero defaults only.

Native loads the upstream debug prelude separately and the exact LF-joined rules
with the original basename as the source label. Request/response ordered duplicate
headers survive. Bodies preserve upstream per-chunk C-string truncation. The
native runner follows connection, URI, request headers/body, response headers/body,
logging; it polls interventions after every original poll point, not logging.
Actual intervention status is fed into response-header processing. Rust's new
opt-in mode defers request body, response metadata/body attachment to those same
phase boundaries, using `attach_request_body` and `attach_response_*`. It updates the
host response status from actual request-phase outcomes. Errors preserve completed,
attempted and skipped phases; late host attachment errors remain public API failures, not process or framing
faults. The distinct request attachment API permits host input after intervention
or with the engine disabled without relaxing the legacy setter. Legacy mode and
its existing entry points are unchanged.

Each original/default assertion is independently accounted for, rather than
short-circuiting away later diagnostic results. Assertions not reached by the
upstream load-error branch are `not_reached`, not passed. A nonempty expected
parser error also makes other assertions not reached if loading succeeds; any
retained transaction observations in that unusual branch are supplementary, not
an original harness execution claim. Empty debug/error predicates match any stream;
empty audit predicates are upstream no-ops. Native debug uses the original
CustomDebugLog formatting through public virtual methods; error bytes combine
original server callback and intervention messages. PCRE2 searches use the
existing source-pinned helper, compiled into the evidence directory. Original
Rust debug predicates are scored against the actual bounded public stream with
`subject_contract=public_bounded_debug` and `compatibility_claim=false`. Missing
original text fails that predicate, not automatically full logging compatibility.
Nonempty Rust error and audit predicates remain held. Native audit is explicitly
empty only after checking that the actual audit destination is empty, matching
upstream getAuditLogContent(""). No audit destination is admitted. Unknown assertion families stay held. Diagnostic predicates are
separate from host predicates; no diagnostic failure is automatically called an
internal-only engine defect. No admitted assertion has been proven purely
internal-only, so none is silently waived on that basis.

Comparison includes load acceptance, every phase intervention/status/redirect,
final host status and ordered **ordinary native-retained** message phase/ID,
message/logdata strings and tags. The Rust projection uses `retained_messages()`,
not the differently gated legacy `messages()` observer. String absence normalizes
to the native empty string, with original expectations preserved. The opt-in observation contract associates each retained record by complete public
message plus phase with legacy message contexts and actual ordinary delivery.
Consistent effective decisions classify ordinary/disruptive; missing or conflicting
association stays held. Ordinary and all classified projections are compared
separately, without inference from rule syntax or ID alone. Native integer
phase returns are retained separately from typed Rust Outcomes; no false integer
mapping is invented. Full debug/error/audit semantics, severity/version/revision,
complete disruptive-message metadata, unexposed captures/collections and separate Rust connection/URI
returns remain explicit blockers. Equal measured channels **never mean full
compatibility**. Engine rejections, original-reference assertion deviations,
API/projection blockers and tool faults are reported separately.

## Quality and scope

Controls cover real two-engine success and deliberately wrong original status,
load rejection versus missing-process/predicate faults, incomplete native frames,
actual early-intervention continuation and legacy setter rejection, original record/hash binding,
immutable inputs, duplicate headers, chunk boundaries and unsafe-effect admission.
The only production change is the safe borrowed host attachment API; dependencies
and lockfile are unchanged. No new/modified/indirectly
affected project-authored Rust unsafe function, safe-internal-unsafe entry point,
or unsafe impl: the changed Rust client uses safe APIs; the standalone
C++ verifier calls the pristine public C++ API, not a Rust FFI wrapper. Existing
engine FFI contracts and dependencies are unchanged.

## T2791 extension

The measured 243-original-pair follow-up, preservation audit, lossless numeric
HTTP-version/diagnostic-byte mapping, distinct open roots and checks are in
[evidence/T2791/REPORT.md](evidence/T2791/REPORT.md). That historical selection
contained 79 functional files; only admitted records execute. Nonempty incomplete
Rust logging predicates and all unexecuted originals remain HELD.

## T2809 execution extension

The current selection contains 108 functional files. A fixed-revision run executes
**311 original pairs**, including all prior 243 plus 68 additional originals. All
ten previously incomplete host continuations now reach five Rust phases. **469
originals remain unexecuted**, and log/channel limitations remain explicit. See
[evidence/T2809/REPORT.md](evidence/T2809/REPORT.md) for exact scope, original
assertions, provenance, open roots, checks and reproduction. No suite completion,
Gap closure or full compatibility is claimed.

## T2812 extension

Original predicate scoring, public decision association, 243 actual pairs, the
780-record preservation audit and remaining observables are documented in
[evidence/T2812/REPORT.md](evidence/T2812/REPORT.md). No full suite or compatibility
completion is claimed.

The known `redirect_url` expected field is parsed but not asserted by pristine
v3.0.17's regression harness: record `not_asserted` with the actual concatenated
intervention URLs and separately labeled supplemental exact comparison. Do not
count that metadata as an original passed assertion. Actual phase URL comparison
remains required. Legacy parser path restrictions remain unchanged by T2812.

## T2843 pinned inventory mode

For the exact Appendix A inventory, `--complete-inventory` enables isolated local
resource/script/multipart/audit execution, validates archive-bound originals and
denies network creation. It requires root/chroot and libseccomp; do not use it for
arbitrary rules. It retains all 780 records and executes 776 actual pairs on fixed
main `f0f4cdaf`, holding four forbidden remote-resource originals. Full observation
mapping is still incomplete; **this is not suite completion or compatibility**.
See [evidence/T2843/REPORT.md](evidence/T2843/REPORT.md) for reproduction, controls,
per-case index, immutable raw evidence, failed assertions and outstanding limits.

For the manually admitted incomplete-execution subset and typed error evidence,
see [bounded follow-up](INCOMPLETE.md). Do not use complete inventory mode where
current operator constraints exclude originals.

## T2888 ordinary actual-audit mode

`--ordinary-audit` executes eight screened unchanged ordinary originals using
isolated actual configured audit files on both engines. Missing versus empty
files, capture availability, predicate inequality and engine failures are kept
separate. Synthetic serializer candidates are not assertion subjects. Seven Rust
audit predicates fail; one passes. Server-error rendering and semantic full audit
comparison remain incomplete. See [report](evidence/T2888/REPORT.md) for exact
commands, versions, evidence, controls and exclusions; no Gap closure is claimed.

## T2895 ordinary server text

See [ordinary-server-text.md](../../ordinary-server-text.md) for the bounded public
renderer and `--ordinary-server-logs` screened-original mode. Available ordinary
streams now score original error predicates; unsupported or incomplete streams
remain held in full, with raw unavailability retained. This supersedes the earlier
blanket statement that all nonempty Rust error predicates are held. Configured
audit files and complete runtime/intervention logs remain separate work.
