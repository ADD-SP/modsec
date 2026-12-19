# Default host response materialization (bounded)

`host_response_materialization.py` models only the application-level default
branch in pinned Albedo 0.3.0. In `src/albedo-0.3.0/server/server.go`,
`handleDefault` calls no `WriteHeader` and writes no body when no dynamic
reflection endpoint matches. Go `net/http` therefore selects the implicit
success status (200); no application header is set. This is an upstream
application result, not an engine intervention.

The module intentionally returns the known upstream result `(200, empty body,
no application headers)`, while carrying explicit unsupported markers. It does
**not** claim exact observable response headers, ordering, framing, or timing:
those depend on Go's HTTP server and Nginx proxy behavior. The pinned source
files do not provide a static exact result for a particular response. The model
refuses to interpret a stage with explicit response fields as the Albedo
non-reflection default. Dynamic reflection is outside this default model.

Pinned evidence: `/opt/crs-reference/profile.json` identifies Albedo 0.3.0
and the reference stack; `/opt/crs-reference/SHA256SUMS` verifies
`server/server.go` (`391b146c315526b7c959e183be5f1e79afa5c8bc758ec604531db368f68090e4`)
and `host/oracle-nginx.txt`
(`7d95beb71228f5b9ff963a5614f228e54ce9080669797438a3b05f7f4cf5b71a`). The
full manifest check was run with `sha256sum -c /opt/crs-reference/SHA256SUMS`.

Run its focused self-test offline:

```sh
python3 -m unittest discover -s verification/crs_offline -p 'test_host_response_materialization.py' -v
```

Six focused cases prove the known application default bytes, byte-preserving
explicit fixtures, malformed-response rejection, and refusal to fabricate
headers, generated values, or wire framing. This is not an original FTW-stage
tally and is not integrated with the bridge; the original CRS pairs therefore
remain held and no engine execution is claimed. Exact remaining information needed for full header
fidelity: paired response observations from the pinned running stack for the
relevant FTW cases, including ordered raw header fields, body/framing, protocol
and timing, plus mapping of each FTW response predicate to those observations.
