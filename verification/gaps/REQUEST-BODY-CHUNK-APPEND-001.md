# REQUEST-BODY-CHUNK-APPEND-001

- Category: host API behavior boundary; status: bounded, native observations recorded.
- Scope: ordinary request-body bytes supplied with public v3.0.17 `Transaction::appendRequestBody`, then phase processing; no response body, files, or network traffic.
- Reproduction: native public-API harness bundle `62e1d4e4-2d01-4da1-96df-c63af7ba821b` (SHA-256 `2f93d27aad1bedd9f743a27726d6f1e7e9acd4553adc090461ed50e13e97ce3e`) contains source, fixtures, config, commands, runtime details and raw output. Runtime and pkg-config report v3.0.17; transactions use synthetic localhost data. Readable report artifact `15d094f1-e60c-443e-afbf-504a542678bb`. No product instrumentation or real traffic.

## Raw observation matrix (native public API)

All inputs had successful phase-1 and phase-2 calls except where noted. All append calls returned 1. The phase-1 control enabled `forceRequestBodyVariable`; body readback was checked after phase 2. Fruit-match control was phase 2 and used `@streq banana`.

| Host input | Append results | Phase-2 readback | `banana` match | Status / intervention |
|---|---|---|---|---|
| whole `banana` | `1` | `banana` | yes | 200 / none |
| `ba`, `na`, `na` | `1,1,1` | `banana` | yes | 200 / none |
| `ba`, empty, `nana` | `1,1,1` | `banana` | yes | 200 / none |
| empty-only | `1` | empty (length 0) | no | 200 / none |
| no append | n/a | empty (length 0) | no | 200 / none |
| whole `bananaaa` (limit 8) | `1` | `bananaaa` | no | 200 / none |
| split `bananaaa` at limit 8 | each `1` | `bananaaa` | no | 200 / none |
| `bananaaaa` (9 bytes, limit 8, Reject) | crossing append `1` | empty | no | 403 / intervention |
| `bana` then `naaaa` (limit 8, Reject) | crossing append `1` | `bana` | no | 403 / intervention |
| `bananaaa` then `a` (limit 8, Reject) | crossing append `1` | `bananaaa` | no | 403 / intervention |
| `bananaaa` then `a` (limit 8, ProcessPartial) | crossing append `0` | `bananaaa` | no | 200 / none |

For Reject cases, the crossing append was followed by an intervention query, which consumed/observed the 403. The harness then continued to phase 2 solely to inspect retained bytes; its later phase status 200 does not undo or characterize an unconsumed intervention sequence. `INBOUND_DATA_ERROR=1` for the beyond-limit cases; `REQBODY_ERROR=0`. Fresh follow-up banana transactions read back/matched banana, showing no cross-transaction residue. Within limit, whole and split ordinary bytes yield identical content and match. On Reject crossing, retained data depends on chunk boundaries: the over-limit chunk is omitted. ProcessPartial rejects the crossing append and retains the prefix.

## Consequence for Rust API

`RequestBodyBuffer` is fallible caller-side staging, not a native append emulation or streaming limit guard. Appending staged chunks intentionally performs no rule evaluation, observer notification or transaction state mutation. Attach the completed contiguous bytes once via the existing `set_request_body`; that preserves the borrowed whole-body interface and defers policy evaluation to normal transaction processing. Therefore native append-time limit rejection/partial-retention semantics are not claimed for staging chunks; callers requiring those native semantics must not infer them from per-chunk staging. Whole-body `set_request_body` behavior remains unchanged.
