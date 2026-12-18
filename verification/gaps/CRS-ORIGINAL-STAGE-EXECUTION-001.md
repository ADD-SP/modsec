# CRS original stage pair: 911100 bounded method cases

**Status: held; actual execution and source assertions recorded, no compatibility claim.**

## Bound source and revision

- Engine source SHA: `419e8228bd43821c6ea980a1f99113eec7f5e09b`.
- CRS fixture: `/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`.
- Original fixture SHA-256: `b12c087709d7d64b6dbab1ababf71db1ad9693f9b099fdc9f2ec60d3fd0e89cf` (exact source bytes are stored in this directory).
- Parsed inventory artifact `89b04272-d1e1-4cf5-8110-c27626cff70a`, SHA-256 `ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391`.
- CRS startup: unchanged `verification/crs_offline/fixed-startup-profile.conf`, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`; both clients selected the full graph and pre/post snapshots were unchanged.
- Declared CRS source: `af4996c059bb1bdfc269f685b5c816d33027f242`. `/opt/crs-reference/verify.py` verified 1426 local files against `/opt/crs-reference/SHA256SUMS`; `/opt/crs-reference/profile.json` declares the source/archive pin. The installed tree has no `.git`, and the pinned CRS archive is absent. Therefore this evidence corroborates but cannot cryptographically bind the tree to the declared commit; provenance remains held.

## Actual paired observations

The original test file was parsed from the inventory, then its selected source bytes and `(path, hash, test ordinal, stage ordinal)` were checked before execution. Tests 1–5 (ordinals 0–4) contain one stage each: `GET /get`, `OPTIONS /options`, `HEAD /head`, `POST /post` with the original `test=value` data, and `TEST /test`. The original outputs assert absence of 911100 for ordinals 0–3 and presence of 911100 for ordinal 4. No fixture was edited.

For each case, both actual local clients loaded the fixed full-CRS profile and executed all six declared host-policy phases. Rust's transaction-owned stored message view and the reference library's stored ordered `m_rulesMessages` were snapshotted after each phase. Callback records were excluded from predicate observation. Both sides had identical final ordered rule IDs for every case; IDs were empty for ordinals 0–3 and `[911100, 949110]` for ordinal 4. All five original expectations use nonempty plural `*_ids` predicates. Their per-ID observations are retained as diagnostics, but original assertion outcomes are **held** because go-ftw combination semantics remain unresolved. The official go-ftw/server test result is also held.

The five complete per-case reports, raw producer transcripts, original inputs, phase observations, and predicate outcomes are in `report.json`. The explicit Rust/native clients and the separate Rust `engine_stage --file-profile --ftw-host` path all reported complete executions; each case's final ordered stored IDs agree across all three. The original plural predicates remain held on both engines; per-ID results are diagnostics only. Rust's explicit-client source-read receipts matched the configured profile graph. Native source-read receipts are not exposed by the unmodified public loader. The FTW host mode calls request-body processing for empty bodies, following pinned `ngx_http_modsecurity_pre_access.c`. These are five actual stage executions but **zero fully reliable paired original stages** under the completeness gate. Cumulative credited coverage is `0/5334`, not five.

## Explicit remaining holds

- `processConnection` needs local metadata; the bridge uses `127.0.0.1:12345` as an adapter value, not an observed go-ftw peer address. This is retained in each execution record.
- Native full-graph source read receipts are unavailable.
- Actual Albedo `net/http`-generated response headers and the external connector's exact response/feedback lifecycle are not materialized. The empty default 200 is source-derived; this does not prove every host-visible response header or callback.
- CRS tree-to-commit binding remains uncertain as above.
- §5.3 comparison is limited to complete phase-return order and ordered stored rule-message IDs. No compatibility pass is claimed for other applicable observables, host status, audit sinks, or official suite behavior.

## Reproduction and checks

```sh
python3 /opt/crs-reference/verify.py
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 verification/crs_offline/original_stage_pair.py <inventory.json> \
  /opt/owasp-crs-4.31.0/tests/regression/tests \
  REQUEST-911-METHOD-ENFORCEMENT/911100.yaml <ordinal> <fresh-output-dir> \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

The inventory must have the SHA above; use a new output directory for each ordinal 0–4. `cargo test -p modsec-unit-replay --locked`, `cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and the focused `test_original_stage_pair.py`, `test_stored_observations.py`, and `test_host_response.py` Python suites passed on this source revision. No production engine, dependency, or `unsafe` Rust code changed. No external network or server was used.
