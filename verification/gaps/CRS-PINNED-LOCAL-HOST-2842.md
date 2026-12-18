# CRS-PINNED-LOCAL-HOST-2842 — bounded executable host, upstream still held

- Category/status: verification capability missing, **OPEN / HELD**.
- Baseline: `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284`.
- Related: CRS-HOST-MATERIALIZATION-001 and CRS-ORIGINAL-PREDICATES-001.
- T-2842 adds executable `ordinary-local-http-host/1`; provenance-only #1367
  remains separate with no overlapping modified code files.
- `verification/crs_offline/PINNED_HOST.md` and its Chinese counterpart document
  exact contract, commands, output and limits. Current code self-tests execute
  actual paired full CRS GET/HEAD/POST, retaining all six phases. This is local
  host behavior, not official original assertion execution or compatibility.
- Source-present ordered bytes and original expectations are retained; appended
  Host/length and HEAD suppression are explicit local materialization changes.
  The HTTP wire model is not sent to an HTTP parser or server. Actual execution
  uses both public APIs, uninstrumented and without sockets/external traffic.
- Missing trusted go-ftw/backend implementation, upstream defaults/serialization,
  reflect generation, host stop/feedback, full error/audit sinks, source-marker
  semantics and durable persistence remain HELD. Metadata and container digests
  are not implementations. No official suite/pass or §2.2 claim.
- Eleven substantive methods cover normal, boundary, error, actual execution and
  failed producer paths. New direct code is Python stdlib; dependency/unsafe
  inventories unchanged. Independent review and applicable Safety remain needed.
- Evidence package/results will be appended after fixed-checkpoint execution.
