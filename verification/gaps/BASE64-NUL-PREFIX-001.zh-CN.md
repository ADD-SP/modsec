# BASE64-NUL-PREFIX-001 — 严格 Base64 在 NUL 处结束输入

- 类别：语义差异；任务 T-2790。
- 状态：实现已修正；独立复验、审查、安全验证和集成仍为 **HELD**，未关闭。
- 原始观察：PR #1334 / T-2776，版本
  `58d1629e7c78b98d97de72707387fe1134b732cc`。
- 复现基线：`5eac8011e6b3a0ae3a59c93b4ce746bd466910e6`。
- 修正源码 `0966a87cd`；完整可执行证据版本
  `f01ff1226ac16a6b73ac362e895ec2bd850ba140`。
- [英文完整证据、命令、逐项清单](BASE64-NUL-PREFIX-001.md)；
  父记录 [UNIT-TRANSFORM-001](UNIT-TRANSFORM-001.md) 保持开放。

## 输入、根因与方案

官方零起始 `base64Decode.json#5` 的 JSON 文本为
`VGVzdENhc2U=\u0000VGVzdENhc2U=`。官方 UNIT 的 json2bin 按 x 后 u
转换文本转义，得到 25 字节：
`5647567a64454e686332553d005647567a64454e686332553d`。
官方期望及未经修改 v3.0.17 的实测输出均为 8 字节
`5465737443617365`（TestCase）。旧 Rust 返回原始 25 字节；修正后返回 8 字节。
原始记录、文件摘要和转换均保存在同名证据目录，未修改官方输入或预期。

v3.0.17 严格解码器向 mbedtls 传入 strlen，而不是字符串总长度。
Rust 现在仅把首个 NUL 前的切片送入原有解码流程；前缀无效时仍返回完整
原值（包括 NUL 和后缀）。这不是全局删除或截断 NUL，不改变宽松解码器。
解码得到的 NUL 仍保留为数据；空前缀得到空输出。不识别特定测试或规则。

## 复现、覆盖与限制

从仓库根目录执行：

```sh
verification/gaps/BASE64-NUL-PREFIX-001/reproduce.sh /tmp/base64-nul-prefix
cargo test -p modsec --lib base64_decode --locked
cargo test -p modsec --test phase1 base64 --locked
```

脚本仅使用离线普通惰性数据，编译临时官方 C++ 客户端和 Rust Cargo 示例；
不依赖适配器集成，无插桩、外部流量或生产官方库链接。版本、摘要、工具链、
原始输入和两端输出在证据目录。官方归档摘要符合附录 A；相关两份源码还与
归档条目逐字节比较。旧版基线在独立临时容器仅复制示例和输入后实测，
未改生产引擎。原始问题及事务控制均可区分新旧行为。

20 组组件字节/长度结果及 40 次公开事务规则链结果一致。覆盖空值、
NUL-only/开头/结尾/重复 NUL、有效或无效后缀、完整及截断编码量子、
无效前缀、NUL 前空格/折行、解码后 NUL/高字节，以及相邻 SOH/高字节/tab
负控制。事务执行 decode→uppercase→hexEncode→streq，再匹配 GET 链条件；
GET 的 apple 命中返回 409/27901，POST 链失败。共享规则集逐次新建事务。
两端拒绝未知转换。原生转换 bool 和阶段返回另存，不伪造 Rust 对应标志。

校验器检查长度、已知答案和负控制；故意损坏输出和事务结果均须被拒绝。
最初独立 rustc 尝试因 Cargo 依赖布局失败，改为 Cargo 示例后成功重跑，
失败尝试不计覆盖。永久回归包括借用/拥有数据、完整回退、后续 removeNulls、
转换链、宽松解码对照、事务隔离和加载错误；集成到已有 phase1 测试二进制。

已执行组件测试 4 项及 phase1 定向测试 5 项均通过。无预热/共享 sccache
的 clean=true 容器对完整修正源码执行锁定构建通过。继承 GNU
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-D warnings`，未覆盖设置、
清空 target。完整 workspace 回归（含 §2.1）、all-target Clippy 和 nightly
fmt 的最终结果分别等待任务记录，当前 **HELD**。独立复验、审查与 Safety
不由自测替代。全套官方测试、CRS、随机验证、覆盖率及最终验收均未执行，
保持 **HELD/超出本修复范围**，不宣称完整兼容。

## 依赖与安全范围

Cargo.toml/Cargo.lock 以及全部直接、间接、构建、开发依赖未变；无需新增
依赖准入。C++ 官方库仅用于验证。新增/修改 unsafe 函数、块、extern、
unsafe impl 均无；转换及调用路径使用安全切片和向量，无受影响的项目
unsafe 标记实现。

间接受影响的项目对象完整清单：
1. `modsec::detector::detect_sqli` 安全函数及内部 unsafe extern
   `modsec_detect_sqli` 调用、crates/modsec/detector_abi.c 桥及固定 SQLi 实现。
2. `modsec::detector::detect_xss` 安全函数及内部 unsafe extern
   `modsec_detect_xss` 调用、同一桥及固定 XSS 实现。

其输入字节/长度可能变化；契约、切片生命周期、空值本地字节、并发假设、
C 源码和构建未变。外部 pcre2 和摘要依赖经既有安全接口接收字节，版本未变；
无项目 XML FFI 包装。验证客户端在作用域内拥有字符串、规则集和事务，
并释放 intervention 字符串。已通过 Driver 请求第二审查员和专职 Safety，
仍须以当前完整 head 的独立报告作为合并条件。

## T-2837 记录核对

指定主线 `f0f4cdafcf2447e3d4be0454cd8eaad6e0a6c284` 已通过 PR #1340
包含此修复。[TRANSFORM-BASE64-NUL-001](TRANSFORM-BASE64-NUL-001.md)
现已关联修复来源、新增边界回归以及原版原生配对自测证据。
两项记录均未自行关闭；仍待独立核对及复验。T-2837 不修改生产解码器。
