# Inert CRS source reader

This standalone verification tool indexes original YAML as data only. It does
not import the older transaction adapters, run FTW hooks, construct requests,
open sockets, infer server defaults, evaluate predicates, or claim compatibility.
Every transaction and compatibility result remains **held**.

## Reproduce

Use Python 3.13+ and the hash-locked verification-only dependency:

```sh
python3 -m pip install --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock
cd verification/crs-source-reader
python3 -m unittest -v
python3 check.py /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/crs-source-evidence
# Optional single JSON inventory (uses more memory):
python3 reader.py /opt/owasp-crs-4.31.0/tests/regression/tests > /tmp/inventory.json
```

For offline reproduction add `--no-index --find-links=DIR` to pip, using the
archived wheel below. `check.py` writes a compressed JSONL record per source,
summary, parser metadata, command, environment and exact Git head. Preserve the
output together with the test log. No upstream harness is retrieved or run.

## Representation and scope

`ingest(raw, source)` returns a JSON-safe record. Original bytes are retained as
base64 and SHA-256 even when parsing fails. Node spans are half-open UTF-8 byte
ranges with one-based line/column marks; Unicode and CRLF are tested. The full
ordered node tree retains keys, unknown metadata, scalar YAML tags, scalar
lexical values and styles. Scalar `value` is decoded YAML Unicode, **not** a
constructed Python value or a synthesized HTTP wire representation. Binary tags
are retained without constructing or decoding a request body. Raw source spans
remain available for exact spelling and encoded bytes.

Test identity is `(relative path, source SHA-256, test ordinal)`; stage identity
adds the stage ordinal. Declared rule/test identifiers are separately retained
as typed nodes. Stage input must be a mapping. Absent, explicit-null, empty and
nonempty output expectations stay distinct. No request/expectation fields are
filled, normalized, reordered or executed. Output predicates are inert nodes.
There is no schema validation of request methods, ports or predicate semantics.

Only single-document UTF-8 YAML 1.2, string mapping keys and scalar string/integer
identifiers are indexed. YAML 1.1 directives, aliases/anchors, merge keys,
duplicate keys/declared test IDs, custom tags, nonmapping inputs, wrong structural
types and missing required identity/structure fields fail closed per source.
Explicit tags are retained, not constructed or semantically validated. Limits:
4 MiB per source, 100000 parser events, depth 80. A failed source retains its
bytes and reason, with no partial test list presented as complete. Enumeration
retains read errors and refuses symlink files. An empty/comment-only document
is held, not counted as an executed or passing test. Directory names and file
names are never interpreted as rules or requests.

## Parser/dependency decision and safety inventory

The local Rust cache contains no YAML parser (yaml-rust2, saphyr or serde_yaml).
Adding a Rust binding to a native parser would introduce unnecessary FFI for
this inert tool. CPAN YAML was already found lossy in T-2751; it is not used.
The old PyYAML adapter is not imported, installed or re-evaluated here.

Selected mature alternative: **ruamel.yaml 0.18.6**, pure-Python event parser
and composer, explicitly `YAML(typ='safe', pure=True)`, never a constructor.
Its wheel metadata records release/update date **2024-02-07**, well over 336
hours before this work (2026-12-18). Source: standard PyPI wheel, MIT license;
SHA-256 is pinned in `requirements.lock`. The wheel's metadata and exact bytes
are archived. For Python 3.13+ there are no applicable runtime dependencies;
`ruamel.yaml.clib` is conditional on CPython <3.13, and documentation/Jinja
extras are not selected. The reader rejects older Python versions. An initial
attempt to provision an old optional native wheel failed; the final pure-only
installation succeeded. `provision.log` retains both attempts.

No new/modified Rust, unsafe blocks, unsafe functions, unsafe impls, or FFI.
No existing engine/FFI code or dependency graph is affected. No native YAML
extension is installed or used in the clean check. Pure Python uses the image's
existing CPython runtime; no new native safety objects are introduced. Local
metadata, license and source/hash review were performed; no network advisory
query or vulnerability scanner was run, so no claim of an exhaustive advisory
check is made. Third-party parser behavior is bounded by source/event/depth
limits and failure-closed records, not asserted to be a safety proof.

## Evidence and limitations

At implementation checkpoint `68b2631a18d5c6d851459036a2d8158a932ec5d4`, a
clean unpreheated container installed only the locked wheel offline, compiled
Python, passed seven test methods, and parsed the local original CRS source
files without execution: **336 files, 335 ingested, 5328 tests, 5334 stages**.
`REQUEST-920-PROTOCOL-ENFORCEMENT/920539.yaml` was held as an empty/comment-only
YAML document, SHA-256
`8cc0231478fb022b720dfb16ba6dcfde7d9381d86b560c897fa552f877b6a965`.
All 5334 stage executions remain held. CRS revision provenance is the offline
image's declared `af4996c059bb1bdfc269f685b5c816d33027f242`; the extracted source
has no Git metadata, so each consumed file hash is recorded independently.

Artifacts:

- Wheel: `fad29dfe-a5bf-4012-8600-22f89274745e`.
- Exact original source bytes and parsed nodes: `23d23181-dfee-4d6a-8cc7-599384d9774a`.
- Clean logs/environment/hash index/metadata: `9df9a384-aadc-4701-841f-1582ae0c4717`.

Additional tests cover dependency/size guards and CLI archive known answers.
The final PR records their current-head evidence. No engine changes: workspace
Cargo tests, §2.1 engine example, Rust formatting and Clippy are not applicable
to this Python-only change. Existing replay tools remain unchanged and their
transaction execution is outside this assignment. Full official-test execution,
assertion results, wire encoding policy and behavioral comparison remain held.

## Explicit local wire binding (not upstream harness execution)

`wire_adapter.py` connects source-preserving records to the integrated #1329
`explicit_execution` backend. It does not reproduce go-ftw serialization. The
local image has CRS README, Python entry points, config.ini and Docker service
metadata, but no pinned go-ftw implementation, schema implementation or backend
response generator. Those files do not establish automatic headers, absent-body
semantics, source connection metadata or `/reflect` output. **No original has a
complete faithful official execution claim.** Original expectations, log predicates,
associations, persistence and compatibility stay HELD. All raw originals and each
unexecuted test/stage remain in `mapping.json`.

A caller can explicitly provide a separate *local experiment* binding. Each JSON
list item has exactly `identity`, `input`, `evidence`. Identity must equal the
reader's path/SHA-256/test ordinal/stage ordinal. `input` is the complete #1329
hex-byte input; `evidence` describes where this explicit local host materialization
came from. It is an assertion supplied by the caller, **not verified provenance
of official harness behavior**. Never use a synthetic response as an official
upstream result. The adapter never fills missing fields: it checks the explicitly
supplied full input against each declared ordinary ASCII source field. Header
order must agree exactly (no automatic insertion, duplicates or normalization).
Data maps only as explicit printable ASCII text. Binary, non-ASCII, control
characters, raw/encoded requests, unknown fields, hooks and control metadata are
held, never interpreted. Source descriptions and root metadata remain inert.

Every stage of one test must be available; otherwise that whole ordered test is
held. Ready tests are dispatched in original test/stage order, never binding
order, with fresh transactions and the backend's fixed lifecycle policy. No claim
is made about state between omitted tests or official host stage termination.
This is a usable conditional replay of declared inputs under an explicit local
host, not official suite credit or a solution to the missing harness contracts.

With #1329 integrated, from repository root:

```sh
PYTHONPATH=verification/crs_offline /opt/venv/bin/python -m unittest discover \
  -s verification/crs-source-reader -p 'test*.py' -v
/opt/venv/bin/python verification/crs-source-reader/wire_adapter.py \
  /path/to/immutable/source.yaml /path/to/explicit-bindings.json /tmp/fresh-binding \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

Omit both binary arguments for validation only. No binding is auto-generated by
the CLI. `source.yaml`, original binding bytes/hash, mapping results and explicit
records are archived, including duplicate/stale/malformed binding failures.
Actual backend raw phase/log results are under `execution/`; dispatch is not an
assertion pass. The KATs include the unchanged ordinary original POST `/post`,
body `test=value` (test ordinal 3 in 911100.yaml), declared-field conflicts,
missing responses, stale identity, ordered multi-stage atomicity and metadata
rejection. They do not execute corpus payloads or external services.

Dependency inventory is unchanged: Python 3.13+, pure ruamel.yaml 0.18.6 and
stdlib only; no Cargo.lock or engine changes. Direct unsafe/FFI objects: none.
Indirect execution inventory is the #1329 backend: existing Rust PCRE2 and
libinjection wrappers; native official API transaction/rules lifetime, borrowed
message callback and intervention-buffer release. Dedicated independent Safety
and applicable backend review are required; Python KATs are not safety evidence.

### Reproducible ordinary original profile

`fixtures/local-original-bindings.json` is the explicit shared
`local-original-host-v1` configuration, not an official input or expectation
change. It binds only test ordinals 0 (GET `/get`) and 3 (POST `/post`) from the
unchanged 911100.yaml whose digest is in each identity. The source-silent GET
body is explicitly empty **by local configuration**, not an inferred upstream
default. Both use the explicitly declared local source address/port and local
HTTP/1.1 200 text/plain response bytes; every source-specified field and ordered
header must remain unchanged. No transformations, automatic headers or response
reflection are claimed. Other tests and harness-dependent assertions remain HELD.

```sh
/opt/venv/bin/python verification/crs-source-reader/wire_adapter.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  verification/crs-source-reader/fixtures/local-original-bindings.json /tmp/fresh-originals \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

Malformed/duplicate/stale binding documents archive the failure and exit 2;
ordinary unavailable stages are reported HELD without a fabricated result.

Integrated evidence for tree `11fe58f213c6b77ecc163e732f71606a6bc922a0`:
clean locked backend build, all 19 reader/adapter methods, workspace regressions,
nightly fmt and affected all-target Clippy passed. The two ordinary original
requests completed on both clients under the declared local profile. Raw
inputs/results and exact commands are archived in
`20356060-3652-41a9-86f0-c9c77ddea881`; check logs and the unchanged direct/indirect
safety inventory are indexed in `../gaps/CRS-HOST-MATERIALIZATION-001.md`.
These are local functional results, not official assertion passes or a safety
proof. All remaining scope above stays HELD.

Main integration refresh: measured tree
`58889c16b08e57c10ababfd1c1c623cc208343fb` passed a clean locked backend
build, 19 adapter/reader methods, 9 backend controls, locked workspace tests,
nightly fmt and affected all-target Clippy. Separate logs and the baseline Geo
indirect-safety inventory delta are indexed in the gap record. No new official
assertion or Safety conclusion is claimed; existing merge blockers remain open.

## Conservative corpus-wide local host profile

`local_profile.py` is a separate, opt-in **local experiment**, not a reconstruction
of the upstream FTW host. It indexes every original source and retains failures,
bytes, typed declared IDs, test/stage ordinals and original expectations in
`mapping.json`. It selects whole tests only when all stages have supported
metadata and every declared request value belongs to a fixed, exact ordinary
vocabulary. This is not an attack detector: all unknown values are held as data;
no corpus payloads are transformed or generated. Eligibility never reads output
expectations, IDs, descriptions or filenames. There is no hook, socket, HTTP
server, Docker, external response generation or instrumentation.

The archived `profile.json` declares deterministic local values for *absent*
request fields: GET `/`, HTTP/1.1, loopback server port 80, empty ordered headers
and body. Source-present fields override them byte-for-byte, retaining header
order; empty, absent and null remain distinct in the original record (null is
unsupported). Both clients receive the same explicit loopback source
127.0.0.1:12345 and constant HTTP/1.1 200, Content-Type text/plain response body
`local ordinary response\n`. These are local configuration choices, **not
upstream defaults**. Source-present conflicts/unsupported values are held, not
replaced. No `/reflect` response or response derived from expectations is used.
The exact small accepted vocabulary is in `local_profile.py` and archived with
each run. Arbitrary printable ASCII is not sufficient for eligibility.

```sh
# Validation/inventory only (no binaries invoked):
/opt/venv/bin/python verification/crs-source-reader/local_profile.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/fresh-local-plan
# Actual identical in-process replay, using the existing explicit clients:
/opt/venv/bin/python verification/crs-source-reader/local_profile.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/fresh-local-run \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
PYTHONPATH=verification/crs_offline /opt/venv/bin/python -m unittest discover \
  -s verification/crs-source-reader -p 'test*.py' -v
```

The existing backend loads the complete unchanged ordered startup graph on both
sides. `execution/records.json`, `input.mex1`, raw stdout/stderr and `report.json`
retain the actual inputs, phase return/error/intervention and log channels,
source hashes, Rust read receipts, native loader result and environment.
`mapping.json.files[]` are the existing per-source binding reports; their stage
`execution` and `clients` links join immutable identity to execution ordinal and
actual client transaction IDs. Logs remain in their raw channels, not fabricated
from expectations. Missing/failed producer results stay held. Six reported
phases mean structural observation, **not successful behavior**. Native read
receipts, complete error/audit sinks, all log associations, official host
termination, omitted cross-test persistence and upstream expectations remain
unresolved. Neither local materialization nor dispatch earns official suite,
expectation or compatibility credit; §2.2 and the host gap remain open.

The producer/scorer boundary stays `explicit-execution-v1`; `local_profile.py`
does not change its transport or observations. Dedicated predicate work may
consume each per-source mapping plus the same execution report without treating
local status or absent callbacks as a complete upstream HTTP/error-log result.
Dependencies and direct/indirect safety inventory are unchanged from the explicit
backend; this broader ordinary execution still requires independent affected
Safety review. No production API, Cargo dependency, lockfile or Rust code changes.
