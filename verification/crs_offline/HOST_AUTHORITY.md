# Offline CRS host authority selection

`host_authority.py` adds a **configuration evidence binding**, not an HTTP host.
It recovers the explicitly selected regression target, YAML-merged environment,
digest-pinned server/backend references, backend command, workflow steps,
entrypoint, mounts, port declarations and selected override file from installed
versioned files. Exact source bytes, hashes and implementation hash accompany
each receipt. Commands remain inert data. No sockets, Docker, hooks, environment
interpolation, upstream assertion edits or reference-engine instrumentation.

## What is authoritative, and what is not

At the supplied CRS snapshot (`af4996c059bb1bdfc269f685b5c816d33027f242` per image
provenance), `.github/workflows/test.yml` declares **go-ftw 2.3.0** for regression.
The separate quantitative workflow declares **2.5.0**. Legacy
`tests/regression/requirements.txt` declares Python **ftw==1.3.0**. They are three
different harness selections, not interchangeable sources of request defaults.
The resolver selects only the regression job; it does not silently prefer the
legacy file or the newer quantitative version.

`tests/docker-compose.yml` really declares DetectionOnly, response-body access
and MIME types, Native/Serial audit settings, backend URL, marker enablement,
server/log paths, and (nginx only) one worker. It pins albedo 0.3.0 and server
image digests. These are **configured values**, not proof of rendered SecLang,
loaded engine configuration, working log sinks or implemented host behavior.
The selected `nginx-overrides.yaml` or `httpd-overrides.yaml` is archived but
**never applied to original assertions**. The matrix, environment and override
metadata are decoded with the existing locked pure ruamel.yaml 0.18.6 parser;
unknown tags, duplicate keys, recursive/oversized graphs and unpinned images
fail closed. No new dependency or lockfile change.

#1367 correctly records declaration provenance without deriving defaults.
#1372 deliberately implements a local host with invented/explicit local values;
its Host/Content-Length insertion, constant response and HEAD policy do not
establish upstream semantics. Neither supplies the missing implementation.
This module leaves both contracts intact. Tests use harmless synthetic
configuration controls only to test the tool, **not** as official substitutions.

## Smallest missing inputs and permitted alternative

Bounded installed-file/package searches under `/opt`, `/usr/local` and
`/usr/bin` found no go-ftw/ftw implementation, albedo implementation, nginx
connector implementation or rendered image configuration. No network retrieval,
service invocation or untrusted imports were attempted. This is not proof that
no copy exists anywhere; it is the exact searched scope.

For a single ordinary original GET stage, the first missing contract is the
**selected go-ftw 2.3.0 Input/defaults + serializer**, in particular absent body
versus empty/null body and implicit headers. A dependency version or marker
request cannot supply that contract. Running that original through both engines
would additionally require the pinned backend's route response bytes and
headers, server/connector parsing and lifecycle/feedback policy, connection
metadata, and log/marker association. HEAD requires the backend/server HEAD
contract, not just an HTTP convention. Image hashes identify unavailable
implementations; they are not implementations themselves.

Permitted next input: trusted offline source/binary plus matching effective
configuration for those exact references, or a trustworthy versioned contract
covering the same specific observations. Start with the serializer for the first
ordinary GET; do not fetch/run arbitrary hooks or substitute another version.
Until available, use the inert evidence receipt to route the missing input.
Existing explicitly local records remain usable only as separately labeled local
experiments, not official originals. This change does not repeat those experiments.
No new paired original execution was justified: **zero new engine executions,
zero official assertion passes**, no §2.2 claim, and all existing Gaps stay open.

## Reproduce and checks

With the existing hash-locked parser installed offline (see
`verification/crs-source-reader/requirements.lock`):

```sh
/opt/venv/bin/python verification/crs_offline/host_authority.py \
  /opt/owasp-crs-4.31.0 /tmp/nginx-authority.json --target modsec3-nginx
/opt/venv/bin/python verification/crs_offline/host_authority.py \
  /opt/owasp-crs-4.31.0 /tmp/apache-authority.json --target modsec2-apache
/opt/venv/bin/python -m unittest discover -s verification/crs_offline \
  -p test_host_authority.py -v
PYTHONPATH=verification/crs_offline:verification/crs-source-reader \
  /opt/venv/bin/python -m unittest test_reader test_host_provenance \
  test_local_profile test_wire_adapter.MappingTests -v
```

Outputs must be fresh paths. Exit 0 means declarations were resolved, **not**
that official dispatch is authorized: `dispatch`, `official_assertions`,
`compatibility`, request defaults, response/HEAD and lifecycle remain `held`.
Missing/malformed input or parser produces an error receipt and exit 1; already
read bytes survive. Existing output is never overwritten. No engine is called.

Code revision `ade48e4f4ae53aaf4003d3e1ca0192c1b71ec09c` on base
`960803a7f41c46230d80b8ed88a07e58c821bc21`:

| Check | Configuration/scope | Outcome/evidence |
| --- | --- | --- |
| Clean locked tool build | clean=true base container + exact two-file overlay; Python 3.13.5, pure 0.18.6, offline hash-locked install, `py_compile` | pass; `abdc205c-e35d-4ecf-bf46-fbf0a645f6a5` includes actual output and file hashes |
| New tests | 6 normal/boundary/fault methods, including actual CLI, merge resolution, unchanged expectations, missing parser/files, duplicate selection/keys, tags and cycles | pass in workspace and clean container; same artifact |
| Existing regression | 28 inert source/provenance/profile/mapping tests at prior code revision `6d0dfab681e184b64f74c4a3c50e0e63688cfe71`; later graph bound affects only new module | pass; `fb055f10-803c-43c3-817b-45f011d14a1e` |
| Actual installed declarations | both selected targets, same final code | nginx `8faa8737-d59e-406c-9214-00f2662fe43e`; Apache `7ee1eacf-0633-43d1-a4a8-80e4bdeccf1e`; errors empty, dispatch held |
| Formatting | `cargo +nightly fmt --all -- --check`, unchanged Rust scope | pass |
| Rust build, Clippy, §2.1, native/FFI, Miri | no Rust/API/engine/dependency or execution-path change | not applicable to this inert Python tool; no backend calls |

Initial source-test discovery without the documented PYTHONPATH failed imports;
the corrected targeted 28-test command passed. No result was discarded or
converted to an official test result. No workspace-wide or coverage percentage
claim. No direct or indirectly affected project-owned §6.4 unsafe object: the
new module imports only stdlib and pure YAML, and never either engine client.
Safety must independently confirm that scope. Existing engine safety findings
are neither changed nor substituted by this tool's tests.
