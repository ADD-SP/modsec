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

## Runtime observation availability and channel boundary (T-3389)

This checkout does not contain a runnable pinned Nginx/connector host: `nginx`
was not found on `PATH` or as a regular file in the filesystem search, and
`docker info` exits 127 (Docker CLI absent). The pinned data provides config
and source, not a live host executable or captured paired HTTP transaction.
Consequently no actual connector-to-upstream exchange or response seen by
`/usr/local` was observed here; do not count this as an execution or claim the
full connector behavior is reproduced. No request was sent externally.

Useful grounded boundary from verified local inputs: profile records Albedo
0.3.0, connector source archive and pinned host config. Albedo's ordinary
(non-reflection) handler calls neither `WriteHeader` nor body/header writes,
so its application-level result is empty body and implicit 200. This does not
specify what ModSecurity received after net/http and Nginx proxy processing.
Connector source's response-header/body filters are distinct callbacks; the
connector config and source are not a transcript of their invocation. Nginx's
`proxy_buffering off` and `proxy_pass http://backend` are configuration facts,
not evidence of specific fields delivered to ModSecurity.

The module therefore exposes only sourced application status/body/headers and
marks generated headers, proxy transformations and wire framing unsupported.
It does not materialize absent response metadata as an engine input. The exact
missing resources for the requested attributable observation are (1) the
pinned runtime Nginx + ModSecurity connector deployment (the OCI image/runtime
is unavailable in this environment), and (2) a captured offline transaction
or runnable local fixture binding a concrete benign case through that connector
to the unmodified `/usr/local` v3.0.17 public transaction API. Installing or
substituting a different Nginx/connector would not establish pinned behavior.

The installed `/usr/local/lib/libmodsecurity.so.3.0.17` is present and its
checksum is in the verified manifest. Its presence alone is not an observation:
the direct transaction API requires response protocol/status/headers/body to
be submitted by the caller, so it cannot establish what a missing connector
actually submitted. Existing `host_response_materialization.py` remains a
source-bounded partial adapter, not a connector observation. Response channels
beyond application-level empty-200 remain explicitly held rather than
fabricated; no original stage count is changed by this evidence note.
