# CRS-HOST-RESPONSE-1435 — FTW host response materialization

- **Category / status:** verification gap; open (host response fidelity incomplete).
- **Scope:** default Albedo response materialization used by original FTW cases in PR #1435; exact status/header observations and phase timing at the host/connector boundary.
- **Discovery SHA:** `d4c3991481a8b15ef1b3b8046d5039767cc95e98` (T-2979 implementation checkpoint).
- **Pinned inputs:** `/opt/crs-reference/profile.json`; `/opt/crs-reference/SHA256SUMS`; Albedo source `src/albedo-0.3.0/server/server.go` SHA-256 `391b146c315526b7c959e183be5f1e79afa5c8bc758ec604531db368f68090e4`; Nginx source snapshot `host/oracle-nginx.txt` SHA-256 `7d95beb71228f5b9ff963a5614f228e54ce9080669797438a3b05f7f4cf5b71a`.
- **Source-derived positive:** `server.handleDefault` does not write status/body/application headers in the non-reflection branch; the known application result is implicit 200, empty body, no application-set headers. Focused local regression: `python3 -m unittest discover -s verification/crs_offline -p 'test_host_response_materialization.py' -v` (3 tests pass).
- **Paired observation:** none claimed. No original-stage tally or integration observation performed by this task.
- **Fault controls:** explicit stage response fields must not silently resolve to default; regression asserts refusal (`source=not-materialized`). No malformed-fixture or transport fault is converted to fabricated wire output.
- **Known unsupported:** Go `net/http` emitted headers, Nginx proxy-added/normalized header values/order, transfer framing, connection semantics, and response timing; dynamic Albedo reflection. The static pinned source/profile is not sufficient to claim exact per-response observable values.
- **Required next evidence:** bridge/integration owner must capture paired original-stage observations for each relevant FTW case from the pinned stack, including ordered raw headers, status, body/framing, protocol and phase timing; link each original predicate to the captured field and rerun the original-stage suite after integration. Preserve original predicates. Close only after these observations support faithful general materialization or exact unsupported boundaries are accepted as gaps.
- **Implementation:** PR #1436, current reviewed candidate head `d4c3991481a8b15ef1b3b8046d5039767cc95e98`.
