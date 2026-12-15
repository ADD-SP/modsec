# Minimal logged-label paired examples

These fixed standalone consumers use the same `fixtures.rules` and synthetic requests only; there is no runtime input, external traffic, CRS, or cross-language FFI. The shared rule matches `REQUEST_METHOD` equal to `POST`, with `pass,log`, ID 6501, message, logdata, and two ordered tags. Four fresh transactions use the same URI and synthetic fruit header: GET/pear (negative method control), POST/pear (match), GET/pear (ruleset reuse after the different method), and GET/apple (negative method and fruit control). Each API client reads the exact same fixture bytes from the shared file. Phase 1 is invoked once per transaction; output retains the Rust outcome and native phase return, and match assertions require non-disruption. The invalid-engine control separately checks load rejection and creates no transaction.

From a clean checkout at the repository root, with the local unmodified reference library installed:

```sh
pkg-config --modversion modsecurity  # must report 3.0.17
cargo run --locked -p ordinary-labels-rust
g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ordinary-labels-native
/tmp/ordinary-labels-native
```

Each consumer asserts (or checks and exits nonzero) one POST match with exactly one message and each GET control with zero messages; matches must have exact ID/content/tag order and `Continue`/non-disruptive behavior. `LOAD_ERROR` / Rust `Error: LoadError` is a rule-load failure; `INVOCATION_ERROR` / Rust processing error is a transaction API failure. Neither means “no message.” A valid run explicitly prints `messages=0` for the negative transaction. The invalid-rule control must report a parser/load error and `transaction=not-created`; it is not the negative transaction. Native ModSecurity may emit server-log warnings when no server log callback is configured; those are not invocation errors. Rust exposes `logdata` as `RuleMessage::logdata`; native public C++ API exposes it as `RuleMessage::m_data`. They are intentionally read from their respective native APIs, not guessed field names.

The local run observed matching ID 6501, `fruit method`, `method-data`, tags `fruit:synthetic` then `fruit:ordered`, on POST; GET produced no message. Both loaded the same fixture and rejected the invalid mode. These fixed observations are not a general parity claim. Native phase raw return is printed but not equated to Rust `Outcome`; interpretation is limited to the fields actually captured.

## 中文说明

这两个固定独立消费者只使用相同的 `fixtures.rules` 和合成请求；没有运行时输入、外部流量、CRS 或跨语言 FFI。规则匹配 `REQUEST_METHOD` 等于 `POST`，包含 `pass,log`、ID 6501、message、logdata 和两个有序 tag。四个全新事务使用相同 URI：GET/pear、POST/pear、GET/pear（不同方法后复用规则集）以及负匹配 GET/apple。另有独立的无效引擎配置控制，用于检查加载拒绝，不创建事务。

在仓库根目录的干净检出中，安装本地未修改的参考库后，执行上述命令：`pkg-config --modversion modsecurity` 必须报告 `3.0.17`，随后运行 Rust 命令、原样的 `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` 编译命令及原生程序。

两端均断言（或检查并以非零状态退出）POST 匹配有一条消息，两个 GET 控制均为零条；匹配项必须具有精确 ID、内容、tag 顺序，并保持 `Continue`/非干预行为。`LOAD_ERROR` / Rust `Error: LoadError` 表示规则加载失败；`INVOCATION_ERROR` / Rust 处理错误表示事务 API 调用失败，二者都不代表“没有消息”。有效运行会对负事务明确打印 `messages=0`。无效规则控制必须报告 parser/load 错误并显示 `transaction=not-created`，它不是负事务。未配置服务器日志回调时，原生 ModSecurity 可能输出服务器日志警告；该警告不是调用错误。Rust 使用 `RuleMessage::logdata`，原生 C++ 公共 API 使用 `RuleMessage::m_data`；示例分别读取各自实际公开类型字段，而非臆测字段名。

本地观测为 POST 匹配 ID 6501、`fruit method`、`method-data`，tag 依次为 `fruit:synthetic`、`fruit:ordered`；两个 GET 控制均无消息。两端均加载同一夹具并拒绝无效 mode。这些固定观测不构成一般性等价声明。原生 phase 原始返回值会打印，但不与 Rust `Outcome` 直接等同；结论仅限实际捕获字段。

### Explicit paired file KAT

Build the Rust binary and native consumer as above, then invoke `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`. This narrow coordinator invokes only `--named-pair-kat` on both clients, passing the same physical `fixtures.rules` path. Its embedded expected byte literal and SHA-256 are independent of the mutable fixture. Each client reports the length and complete hex encoding of the bytes it actually read; the coordinator verifies that measured identity and checks the fixture is unchanged before/after. It requires exact typed POST/pass/log and fresh GET nonmatch observations, separately for each client. Missing/ambiguous binding, absent/substituted output, changed bytes or client errors are unavailable, never a pass. Negative coordinator checks: `python3 -m unittest verification/reference-regression/ordinary-labels/test_named_pair.py` covers changed-input identity and missing/ambiguous binding or substituted output. Both measured records are projected through `stage_projection.project_pair` separately for POST (source index 0) and fresh GET (source index 1), with each side bound to stage and transaction identity. The report retains raw stdout/stderr/status and file identity. Focused tests exercise missing, swapped, ambiguous, mismatched stage output and unequal measured fields. The native API provides a measured integer phase return, while the native `expected_outcome=Continue` label is only an expected-state assertion and is recorded separately (native engine outcome enum is unavailable). Rust `outcome` and `rust_result` are measured return/outcome information. Host effects are narrowly checked from each client’s own public/native transaction observations; assertion labels are never treated as measured outcomes. Native outcome enum, engine phase identity, HTTP status, and any unobserved intervention fields remain unavailable; this is not general compatibility evidence.

### 显式配对文件 KAT

按上文构建 Rust 二进制和原生客户端后，执行 `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`。协调器仅以 `--named-pair-kat` 调用两个客户端，并传入同一个物理 `fixtures.rules` 路径；独立嵌入预期字节和 SHA-256，不从可变夹具推导；每个客户端报告实际读取字节的长度及完整十六进制内容，协调器核验该实测身份并检查夹具前后未变。分别要求精确类型化的 POST/pass/log 和新 GET 负匹配输出。绑定缺失或歧义、输出缺失或被替换、输入变化及客户端错误均不可用，不能算通过。负向测试命令为 `python3 -m unittest verification/reference-regression/ordinary-labels/test_named_pair.py`，覆盖改变输入、缺失/歧义绑定及替代输出。两个实测记录分别通过 `stage_projection.project_pair` 投影 POST（源索引 0）和新 GET（源索引 1），并按两侧阶段及事务身份绑定。报告保留原始 stdout/stderr/状态和精确文件身份。针对性测试覆盖阶段输出缺失、交换、歧义、不匹配及实测字段不等。原生 API 提供实测整数 phase 返回值；原生 `expected_outcome=Continue` 只是预期状态断言，单独记录（原生引擎 outcome 枚举不可用）。Rust `outcome` 和 `rust_result` 是实测返回/结果。Host effect 仅根据各客户端自身公开/原生事务观测进行窄范围检查；断言标签绝不冒充实测结果。原生 outcome 枚举、引擎 phase 身份、HTTP 状态及未观测到的干预字段仍不可用；这不构成一般兼容性证据。
