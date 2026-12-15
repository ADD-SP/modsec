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

Build the Rust binary and native consumer as above, then invoke `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`. This narrow coordinator invokes only `--named-pair-kat` on both clients, passing the same physical `fixtures.rules` path. It attests exact expected bytes and SHA-256 before and after, requires exactly one POST/pass/log observation and one fresh GET nonmatch from each independently typed client, and retains each raw output separately. A missing/ambiguous output, changed bytes or nonzero client exit is unavailable, never a pass. The scope is one local synthetic KAT; it is not sufficient for `stage_projection`.

### 显式配对文件 KAT

按上文构建 Rust 二进制和原生客户端后，执行 `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`。协调器仅以 `--named-pair-kat` 调用两个客户端，并传入同一个物理 `fixtures.rules` 路径；运行前后校验精确预期字节及 SHA-256，分别保留两种客户端的原始输出，并要求各自产生一个 POST/pass/log 观测及一个新 GET 负匹配。缺失或歧义输出、字节变化或客户端非零退出均记为不可用，不能算通过。范围仅为一个本地合成 KAT，不足以支持 `stage_projection`。
