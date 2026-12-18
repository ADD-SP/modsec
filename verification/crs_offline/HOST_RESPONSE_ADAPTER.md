# Local host-response planner (T-2954)

`host_response.py` is a pure, offline planning adapter. It does not make HTTP
requests, start a server, provide engine observations, or establish that the
entire CRS stage harness is reproduced. `plan_stage` keeps the fixture's
explicit upstream response separate from an engine intervention and emits
unsupported input names and malformed-response faults rather than silently
discarding them. Ordered stage plans are independent transactions. When a
fixture has no response override, Albedo still returns an empty 200; the
declared local host policy plans response-header and response-body calls but
does not add response fields to the original fixture input.

## Source contract consulted

The installed profile identifies Albedo 0.3.0, go-ftw 2.3.0 and connector
archive provenance. `sha256sum /opt/crs-reference/archives/{albedo-0.3.0.tar.gz,go-ftw-2.3.0.tar.gz,connector.tar.gz}` matched respectively
`bcf8fc704efd73c92bf17a4b8bb7c8d36c4d21a0d7ff2565a17727c7347f58e0`,
`e5f94d980cd6d75e1f9ba07b6bc81126f4725b92ee37ef94c80877fdd3bbdd98`, and
`ae94a391c2701a0f11196da3af4a4ef78743c4ca0dd278e59c753091e8125e53` from
`/opt/crs-reference/SHA256SUMS` (manifest SHA-256
`e61dcc37d1616f3262c17d0f6129e233d1fb78a20e252ada0a640558a332adeb`).

Consulted Albedo `server/server.go` (`handleDefault`, `doReflect`,
`decodeBody`) and `server/server_test.go` (`TestDefaultRequest`, reflected
status/header/body controls). Ordinary catch-all response is empty 200;
explicit reflection applies headers and status, with status 0 defaulting to
200, and passes body bytes. Consulted go-ftw `runner/run.go` for ordered stage
execution and retaining `LastStageResponse`/`LastStageInput` for redirect
handling. The selected upstream implementation details do not license guessing
about arbitrary fixture fields or connector feedback.

## Limits and verification

This adapter focuses on stage response values and its caller-declared phase
plan only.
It does not implement go-ftw's full request serialization/default headers,
redirect/follow behavior, Albedo's dynamic endpoint registry, actual
net/http-generated headers, connector connection metadata/lifecycle, or
ModSecurity/nginx stop/feedback behavior. The explicit status/body mapping is
the fixture's provided upstream response, not an inferred response from a WAF
deny. The empty default 200 is source-derived from Albedo. The declared response
phases are the local `explicit_execution` host policy, not proof of the
external connector's exact callbacks. `net/http`-generated `Date`,
`Content-Length` and connection headers, and connector stop/feedback behavior
remain held.

Known-answer controls: empty default response with response phases, explicit `201 Created` with
ordered headers/body, empty request body suppression, response body without
status fault, out-of-range status fault, unsupported-key reporting, and no
cross-stage response inheritance. Run from the repository root:

```sh
python3 -m unittest discover -s verification/crs_offline -p 'test_host_response.py' -v
```

At implementation checkpoint `e3912328c9028fd756dabf39c95cf3859ae4e6f7` this
ran 5 tests successfully. These controls check planner semantics against the
pinned source behavior described above; they are not paired original CRS stage
executions and contribute zero to the original-stage tally. No Rust, unsafe,
FFI, production dependency, or network path changed. Reference environment
validation via `/opt/crs-reference/verify.py` confirmed installed
ModSecurity v3.0.17; it reported its source/suite check only, not a suite run.

## Connector intervention adapter (T-2954 follow-up)

`host_connector.py` models only the result branch in the pinned nginx connector
`src/connector/src/ngx_http_modsecurity_module.c`, function
`ngx_http_modsecurity_process_intervention` (see initialization and branches
around lines 140-235). No intervention and status 200 without URL pass through;
a URL produces status + Location; non-200 without URL returns a status
response; attempting either disruptive branch after headers were sent is a
fault. Missing request context and malformed adapter values are explicit
faults. This deliberately does not infer a denial's response body, execute a
transaction, or emulate nginx phases. Status/header behavior is source-derived;
there is no paired native connector run, and this contributes zero original
CRS stages.

Known-answer tests:

```sh
python3 -m unittest discover -s verification/crs_offline -p 'test_host_connector.py' -v
python3 -m unittest discover -s verification/crs_offline -p 'test_host_response.py' -v
```

### Faulted response plans

An explicit malformed response fixture now has `HostPlan.response = None`; a
faulted fixture cannot be mistaken for an empty/default 200 by downstream
callers. This applies to absent/invalid/out-of-range status, malformed headers,
and unsupported body types. The default empty 200 remains available only when
no explicit response fields are supplied.
