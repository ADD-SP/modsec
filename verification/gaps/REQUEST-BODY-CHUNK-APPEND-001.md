# REQUEST-BODY-CHUNK-APPEND-001

- Category: host API behavior boundary; status: bounded, native observations recorded.
- Scope: ordinary request-body bytes supplied with public v3.0.17 `Transaction::appendRequestBody`, then phase processing; no response body, files, or network traffic.
- Reproduction: from `verification/gaps/native-request-body-matrix/`, run `./run.sh` in the prescribed reference image. It compiles the public-API C++ harness via `pkg-config modsecurity`, runs the reject and ProcessPartial configurations twice, and checks repeat transcript consistency. `check-results.txt` records 22 fixture/config executions and 22 repeat runs passing. Runtime and pkg-config report v3.0.17; transactions use synthetic localhost data. No product instrumentation or real traffic. The complete source, configs, commands, environment, raw outputs and integrity checks are retained in that directory (bundle SHA-256 `2f93d27aad1bedd9f743a27726d6f1e7e9acd4553adc090461ed50e13e97ce3e`).

## Raw observation matrix (native public API)

All inputs had successful phase-1 and phase-2 calls except where noted. All append calls returned 1. The phase-1 control enabled `forceRequestBodyVariable`; body readback was checked after phase 2. Fruit-match control was phase 2 and used `@streq banana`.

| Host input | Append results | public length after append(s) | Phase-2 readback | `banana` match | Status / intervention |
|---|---|---|---|---|
| whole `banana` | `1` | 6 | `banana` | yes | 200 / none |
| `ba`, `na`, `na` | `1,1,1` | 2,4,6 | `banana` | yes | 200 / none |
| `ba`, empty, `nana` | `1,1,1` | 2,2,6 | `banana` | yes | 200 / none |
| empty-only | `1` | 0 | empty (length 0) | no | 200 / none |
| no append | n/a | n/a | empty (length 0) | no | 200 / none |
| whole `bananaaa` (limit 8) | `1` | 8 | `bananaaa` | no | 200 / none |
| split `bananaaa` at limit 8 | each `1` | 4,8 | `bananaaa` | no | 200 / none |
| `bananaaaa` (9 bytes, limit 8, Reject) | crossing append `1` | 0 | empty | no | 403 / intervention |
| `bana` then `naaaa` (limit 8, Reject) | `1,1` | 4,4 | `bana` | no | 403 / intervention |
| `bananaaa` then `a` (limit 8, Reject) | `1,1` | 8,8 | `bananaaa` | no | 403 / intervention |
| `bananaaa` then `a` (limit 8, ProcessPartial) | `1,0` | 8,8 | `bananaaa` | no | 200 / none |

For Reject cases, the crossing append was followed by an intervention query, which consumed/observed the 403. The harness then continued to phase 2 solely to inspect retained bytes; its later phase status 200 does not undo or characterize an unconsumed intervention sequence. `INBOUND_DATA_ERROR=1` for the beyond-limit cases; `REQBODY_ERROR=0`. Fresh follow-up banana transactions read back/matched banana, showing no cross-transaction residue. Within limit, whole and split ordinary bytes yield identical content and match. On Reject crossing, retained data depends on chunk boundaries: the over-limit chunk is omitted. ProcessPartial rejects the crossing append and retains the prefix.

## Consequence for Rust API

`RequestBodyBuffer` is fallible caller-side staging, not a native append emulation or streaming limit guard. Appending staged chunks intentionally performs no rule evaluation, observer notification or transaction state mutation. Attach the completed contiguous bytes once via the existing `set_request_body`; that preserves the borrowed whole-body interface and defers policy evaluation to normal transaction processing. Therefore native append-time limit rejection/partial-retention semantics are not claimed for staging chunks; callers requiring those native semantics must not infer them from per-chunk staging. Whole-body `set_request_body` behavior remains unchanged.

## T-2885 bounded implementation (independent verification pending)

The earlier staging-only consequence above remains true for `RequestBodyBuffer` and
`RequestBodySegments`, but is no longer the only public option. A scoped
`Transaction::begin_request_body_append` session applies per-append ordinary limits,
retains prior prefixes, latches inbound error and reports host intervention independently
of phase processing. First retained bytes remain borrowed; caller-owned storage is used
only on coalescing. Finishing or normal drop attaches retained bytes. See
`request-body-append.md` and its Chinese counterpart for lifecycle/ownership and limits.

Actual paired evidence: `REQUEST-BODY-CHUNK-APPEND-001/t2885/` (source checkpoint
`cd03d2e8fd3ab54d21ce65e7f93001639777efde`; evidence commit records the Cargo example
registration). Run `./run.sh` there. It reuses the unchanged native harness/configs,
records 22 paired executions and separately tests the comparator's fault detection.
The comparison covers append returns, lengths, consumed interventions, phase returns,
body readback, inbound/processor error flags and ordinary fruit matching. It does not
establish all processor, log/audit or arbitrary lifecycle compatibility. The permanent
`request_body_contracts::append_lifecycle` tests add prior-prefix/fitting-after-reject,
empty/binary input, ownership, thread transfer and lifecycle/error regressions.

Status remains bounded/open pending independent review and integrated reproduction;
no self-closure. Incremental parsing, disk/file input, response append, scatter/gather
phase evaluation and general processor/limit equivalence remain outside this slice.
