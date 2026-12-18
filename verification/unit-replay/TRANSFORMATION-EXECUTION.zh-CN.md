# 经过认证的普通转换 UNIT 执行

这是独立于历史 `replay_transformations.py` 报告及 operator 工作的验证工具。
不修改引擎、hook、原始源码、清单、期望、Rust 依赖或原生包装器；不宣称完整 UNIT 完成或全面兼容。

## 复现

在授权离线镜像的仓库根目录运行：

```sh
bash verification/unit-replay/reproduce_transformations.sh /tmp/transform-evidence
```

脚本使用继承的 Cargo 参数、锁定依赖、未修改的 `reference_runner.cpp` 和真实
Rust `factory-transform-*` 字节接口。原生端使用原版 v3.0.17 组件和独立测试上下文/事务。
没有网络流量或 hook。保留运行时 whoAmI、pkg-config 版本、库/源码/发布包哈希、
编译器版本、白名单环境、命令、源码快照及原始请求/结果。客户端源码在 Git 中。
故障注入只验证判定器，不冒充原生结果。单独运行 Python 测试必须同时设置
`TRANSFORM_RUST` 和 `TRANSFORM_NATIVE`，否则真实客户端 KAT 明确跳过。
复现脚本设置两者，并保存十二个合成 KAT 记录。

## 绑定、转换和断言

采用 #1313 的 `modsec-unit-source-snapshot-v1`：原始字节 base64、SHA-256 和来源。
每个源码必须匹配固定 sources.json 校验和及数量。每个清单条目必须匹配原始零基位置，
不允许重复或缺失；另存历史一基序号。认证全部 35 个文件、381 次出现，不改写源码。

转换遵循 `test/unit/unit_test.cc`：JSON 解码后的 UTF-8，先反复替换首个文本
`\xHH` 匹配的所有出现，再处理 `\uHHHH`，取已消费十六进制前缀的低字节。
YAJL 的 C 字符串赋值先截断 JSON 解码产生的 NUL；转换产生的 NUL 保留。
无确定 sscanf 结果的转换标记 HELD，不猜测。原字段与转换后输入/期望 hex 分开保存。
测试包括空值、UTF-8、高字节、低字节截断、部分十六进制、重建转义及无确定结果。
没有名称白名单、ASCII 限制或任意长度上限。

`TransformationTest::eval` 丢弃组件布尔返回并构造 `{1, output}`；check 仅比较输出。
原始 ret 保留为内部未断言期望，不由字节变化推导。原生客户端同样不暴露组件布尔值；
component_return 为 null/未观察。独立保存子进程退出码。两端各自与原期望比较断言；
兼容性另比较可靠实际字节，因此双方同样断言失败也可能兼容。

校验原生关联 ID、回显输入、记录数、帧、状态及 hex。启动失败、超时、畸形/截断输出、
非零退出为 held/error，绝不通过。原始 stdout、stderr、请求保存为 base64。
不支持的形状明确标记 HELD；所有未执行项的兼容性为 null，不推测输出。
源码认证失败终止，不发布套件结果。

## 扩展执行与实测（T-2776）

基于已合并 #1322、#1323，修复后的 factory 传输在两端解析相同原始名称，
包括未知名称的原生通用回退。执行所有合格普通原始字节夹具。名称中的协议分隔符及
不支持形状仍有明确 HELD 原因，原始名称没有触发此限制。仅转换元数据不计执行。

在 `e0e6d8be933755fbaf9209a8788407b0466f984e`，任务
`job-0000000000004802` 实测 35 个来源：**381 次出现中执行 380，字节兼容 379，
不兼容 1，HELD 1**。原生输出断言 369 通过/11 失败；Rust 368 通过/12 失败。
十一项共同失败是 phpArgsNames：原生通用回退保留输入，与夹具期望不同；
这些属于原生偏离期望，不计通过；不修改夹具。

base64Decode.json#5 转换引入 NUL 后：原生返回 TestCase，Rust 保留含 NUL 的编码输入。
详见 `verification/gaps/TRANSFORM-BASE64-NUL-001.md`。
escapeSeqDecode.json#5 保持 HELD：`\xga` 匹配转换正则，但 sscanf 不消费十六进制数字，
原生值不确定。分别保存输入和期望转换失败，不捏造确定字节或兼容性。

证据 artifact `d59c73b9-3657-4134-a5bb-ecd803217146`，SHA-256
`fe1339e3b1091d85f4ee21a4c2c8f1e5f17ac9ba9a36773c6869916a3969729e`，
含原始源码快照、逐项原始请求/结果/断言、十二项真实客户端 KAT、四项畸形请求诊断、
命令、版本、白名单环境及发布包与本地源码比较。发布包 SHA-256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；
pkg-config/运行时确认 v3.0.17。不宣称完整 UNIT 完成。
证据版本与发布版本只差误入库的根目录诊断文件删除及文档/证据补充。

## 检查及边界

- 上述任务中锁定构建和受影响 Rust 测试通过：20 + 3 + 14。
- Python 正常/边界/错误、认证、故障注入和真实客户端控制共 10 项通过。
- 干净容器锁定构建证据：`13382c84-993c-4167-91df-28cdadb74679`，
  基线 41cff9b5c，Rust 源码及 Cargo.lock 相同（本任务不改 Rust）。
- `cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings`
  在 bba90103dd43b0c4be5f181dfa4d2780bfbe372e 通过。
- `cargo +nightly fmt --all -- --check` 通过，无 Rust 改动。
- 不改生产引擎，§2.1 引擎回归不受影响；不宣称 workspace 全面完成、随机兼容性或覆盖率。

## 安全与依赖

§6.2：没有新增/升级直接、间接、构建或开发依赖，Cargo.lock 不变。
§6.4 直接及间接受影响对象清单为空：仅改 Python 夹具转换、进程调度、结果判定及 shell
证据收集。没有新增或修改 unsafe 函数、含 unsafe 的安全函数、unsafe impl、FFI 包装器、
契约、泛型不变量或依赖。版本查询 C++ 程序调用 whoAmI，不改包装器或上游。
Rust 转换继续使用现有安全公开 API，原生客户端使用不变的自有上下文/事务生命周期。
没有改变指针、缓冲区、并发或生命周期边界。链接引擎中既有 FFI 不构成新增覆盖或安全证明。
Reviewer 和 Merger 必须独立核对对象范围。

### T-2808 剩余转换复核

原始 `escapeSeqDecode.json#5` 待测记录新增绑定来源摘要的禁止调度回归及最小转换
输入，不猜测字节。原始输入与输出转换分别保持不确定。详见
`verification/gaps/UNIT-RESIDUAL-ADAPTATION-001.md` 与 `PAIRED-OPERATORS.md`
跟进部分。11 条转换测试在真实客户端下通过，无跳过；不覆盖既有转换兼容或预期偏离记录。
