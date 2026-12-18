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
- Executed code SHA: `55b1f333309f9146be028d8f8a26d3bbafb3b838`.
  Corpus artifact `21ce3028-b888-4b97-93f1-c5e01d0ae029` (SHA-256
  `27c18c4c9d082a7ebefae2d35f30113da35fe6459ec8eea13abe768fad0448d1`),
  summary `cca36677-2e64-4d2c-a775-f178937ca0a9`.
  All 336 files / 5328 tests / 5334 stages indexed, 26 ordinary stages with
  paired local observations, zero official assertion passes. Eleven host and
  26 reader methods passed. Locked build/regression/fmt/Clippy and clean build
  evidence are detailed in PINNED_HOST.md. This gap remains OPEN / HELD.
