# 固定 CRS 的实际生效启动配置（T-2898）

## 设计与独立范围

起始主线：`64959e3d4ecbd8db89079f006cc0b59e92613892`。
实现：`b22ba344c742b1fbca3d87b89d2d3fc63feb1479`。
本项扩展真实加载证据，不替代官方测试宿主来源验证。
旧 `fixed-startup-profile.conf` 包含 CRS setup、27 个规则文件和最后五项覆盖，
**不**包含 ModSecurity 推荐配置；`docs/crs-load-identity.md` 描述的另一配置包含它。
二者不是同一配置，不可混用观测结果。

本次实际执行配置严格依次包含：

1. 原样的 `/opt/modsecurity-3.0.17/modsecurity.conf-recommended`；
2. 原样的 `/opt/owasp-crs-4.31.0/crs-setup.conf.example`；
3. 字典序的全部 27 个原版 `rules/*.conf`（REQUEST-901 至 RESPONSE-980），
   与 `profile.RULES` 完全对应，无排除；
4. 最后依次设置 `SecRuleEngine On`、`SecRequestBodyAccess On`、
   `SecResponseBodyAccess On`、`SecRequestBodyLimit 13107200`、
   `SecRequestBodyNoFilesLimit 131072`。

尾部有意覆盖推荐配置的 DetectionOnly。推荐配置额外提供七条普通配置规则，
原版公开加载接口返回 **861**，旧最小配置为 **854**；这不是 Rust 编译登记数量
等价的声明。所有原版规则和配置字节均未修改；前后记录所引用的数据文件及
`unicode.mapping` 哈希。本配置是明确约定的本地配置，不声称复现某个上游连接器。

## 修复与观测

原执行工具将所有自定义配置仅视为根文件，导致推荐配置及 CRS 包含文件的真实
Rust 读取回执被误判为未知来源，成功的双端执行也被标记为保留待验。
现在仅识别完全固定的推荐配置，登记包含文件与辅助文件，验证配置读取顺序，
标记 `recommended-plus-crs`。包含顺序变化或尾部新增覆盖均不得取得该标签；
任意自定义配置不会被自动提升为完整 CRS。映射和数据文件快照不冒充读取回执。

两端公开客户端输出九项配置和八个最终 TX 成员的读取结果。缺失（`-`）与存在但
为空的十六进制值区分；原版未设置的数值配置输出 `unset`，不得当作零或生效默认值。
引擎模式明确规范化为 Off=0、On=1、DetectionOnly=2。报告分别验证数量、名称、
十六进制及事务关联，不与原始生命周期完整性混为一谈。这些是有限公开观测，
不是原版插桩或完整兼容性判定器。

复用规则集依次执行明确输入的普通 GET/HEAD/GET，两端均真实加载上述完整配置，
每个事务均输出六个阶段。九项显式配置一致：引擎 On、两类 body access On、请求
限制 13107200、非文件限制 131072、响应限制 524288、JSON 深度 512、参数数量
1000、PCRE 匹配限制 1000。最终 TX 成员一致：`crs_setup_version=4310`、两个
paranoia level 均为 1、入站阈值 5、出站阈值 4、采样 100；
`inbound_anomaly_score` 和 `outbound_anomaly_score` 均缺失，未断言其值为零。

此有限观测未确认生产引擎差异，因此没有推测性的引擎修改；实际修复的是上述
验证工具遗漏。不同值、空值、缺失值的合成控制证明读取值不是由预期 CRS 常量
拼装。非法、缺失、重复及错误关联的生产者记录均保留待验。原有 GET/POST/GET
403 隔离、body/logging 和加载、传输、启动失败控制仍在同一共享测试套件中。

## 复现

仅使用隔离离线开发镜像，不使用 socket、hook 或外部输入。保留继承的 Cargo 设置，
不清理共享 target，不替换编译参数。英文文档的 shell 命令完整适用于本说明：
构建 `modsec-explicit-execution`，用 C++17 与 `-Wall -Wextra -Werror` 编译
`explicit_native.cpp`，通过 `identity_manifest.write_startup_profile` 写入上述推荐
配置，再运行 `explicit_execution.py`，新增选项为
`--profile /tmp/effective-startup.conf`；输入为
`fixtures/explicit-execution/ordinary.json`。使用新的输出目录。

验证命令：

```sh
export CARGO_NET_OFFLINE=true
python3 -m unittest discover -s verification/crs_offline -p test_explicit_execution.py -v
python3 -m unittest discover -s verification/crs_offline -p test_identity_manifest.py -v
cargo test --locked -p modsec-unit-replay
cargo test --locked -p modsec --test phase1
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
```

实际报告保留输入、MEX1 字节、源码版本、argv、允许列出的工具版本、源码和二进制
哈希、配置及来源身份和两端原始输出。独立审查者必须自行复现，不得把作者观测
视为独立证据。

## 剩余范围与工程清单

`CRS-EFFECTIVE-CONFIG-2898` 保持 OPEN。九项设置和八个 TX 成员不能证明全部已加载
规则行为、其他指令效果、完整日志和审计输出、body/MIME/处理器错误路径、Unicode
转换、PCRE 资源行为、排除规则、持久状态或完整配置一致。原版 parser 明确将
`SecTmpDir`、`SecDataDir`、`SecStatusEngine`、`SecPcreMatchLimitRecursion` 留作
无作用配置；接受它们不能证明存储、遥测或递归限制已生效。包括 `PCRE-LIMIT-001`
在内的现有 Gap 均未关闭。不对原版源码读取进行插桩。不声称官方用例执行、原始
断言通过、完整套件跑完、随机验证、覆盖率达标或 §2.2 阶段切换。宿主来源另行验证。

未改依赖或锁文件、生产 API、生产引擎或项目 unsafe 代码。§6.2 无新增或升级的
直接、传递、构建或开发依赖，故无新增版本年龄准入；现有漏洞及许可证范围不变，
并非重新认证。测试只用 Python 标准库和现有本地工具。

§6.4 直接变化对象：原版客户端 `main` 新读取公开 RulesSet 属性，并在 logging 后
调用 `Transaction::m_collections.m_tx_collection->resolveFirst`。事务在整个读取期间
保有 rules、engine 和 collection；返回的拥有所有权的字符串在析构前消费，不保留
借用指针。现有 `callback`、`phase` 未修改但被执行。间接项目对象仍包含
`modsec::detector::{detect_sqli,detect_xss}` 及 C bridge 边界；普通完整 CRS 路径也
到达安全的 `modsec::regex::Regex` 构造、匹配、捕获封装和原版 PCRE2/libinjection。
未新增项目 unsafe impl。仍需当前完整 head 上独立逐对象 Safety 证据；常规测试不是
安全证明，Miri 不能证明真实 C++/PCRE2/libinjection 路径。
