# T-891 — Native regression request metadata

- **Category/status:** verification adapter defect; corrected on current PR head, focused synthetic KATs pass; not an engine compatibility claim.
- **Scope:** `verification/reference-regression/run_fixture.py` to `smoke.cpp`, only supplied request HTTP version and harness-level client/server connection values.
- **Found on:** `35617aeb4329681083f46296a15d159c9ed42cd4` (PR #499 initial published head).
- **Prior evidence limitation:** that head preserved version/address/port fields, but did not include synthetic public-observation KATs; the prior broader suite had failures and one attempt ran without first building the native runner. Those results did not establish metadata behavior. No corpus records were read or executed for this gap.
- **Correction and evidence:** added synthetic actual-producer KATs in `test_runner.py`. Distinct `REQUEST_PROTOCOL`, `REMOTE_ADDR`, `REMOTE_PORT`, `SERVER_ADDR`, and `SERVER_PORT` rules demonstrate that supplied values alter the native public transaction observation (deny status). Omitted-value cases independently exercise the `1.1` protocol, empty client/server addresses, and zero client/server ports through matching rules. Invalid types (including boolean-as-port) fail closed before invoking the producer. Values are documentation-only reserved IPs, ordinary port labels, and benign method/URI controls.
- **Reproduction:** build first: `g++ -std=c++17 verification/reference-regression/smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner`; then `python3 -m unittest verification.reference-regression.test_runner`; then focused dependent suites `python3 -m unittest verification.reference-regression.test_batch_inventory verification.reference-regression.test_rust_batch verification.reference-regression.test_stage_projection`.
- **Observed result:** built the native runner first with the command above, then all four unittest modules passed: 108 tests total (runner KATs plus inventory, Rust-batch, and projection checks). Tests are synthetic KATs and reporting-tool checks, not fixture/corpus runs.
- **Limitations:** KATs establish these fields through the native producer's public API path only. They do not establish upstream harness parity for all fixture configuration, other fields, or full-corpus assertions. No corpus records are read or executed.

## 中文范围与复现

本记录仅覆盖 `run_fixture.py` 到 `smoke.cpp` 的离线合成适配器路径，不修改生产库。分别用实际原生生产器验证显式 HTTP 版本、客户端/服务器地址与端口，以及省略时的默认版本、空地址和零端口；畸形类型须在运行器调用前拒绝。使用保留文档地址、普通标签及无攻击性的合成请求。先执行上述 `g++` 构建命令，再执行四个 `python3 -m unittest` 模块；当前结果为 108 项通过。未读取或运行语料；不代表完整夹具兼容性。
