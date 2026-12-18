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

## 绑定版本的自测证据

任务 `job-0000000000005019` 在全新独立检出
`737339a78ff6f1f79c981f12aee9cb053a195875`（源码状态为空）中离线运行，
继承 Cargo 设置并保留预热产物。完整检查及双端实际执行归档为
`c27742ab-7965-44b1-bf5e-68de9aed9534`，SHA-256 为
`ee541993b7a44e231b120328a3758479afbd308c660e673e69b765f384e4c1a1`。
单独的命令、版本及退出码表为 `3ae84154-ecc7-48b6-8507-4b59b233835c`。
十项步骤均退出 0：

| 范围 | 结果 |
| --- | --- |
| 锁定依赖的受影响 Rust 二进制构建 | 通过 |
| 锁定依赖的 replay 包测试 | 25 + 3 + 14 通过；explicit 二进制无 Rust 单元测试 |
| 锁定依赖的引擎 phase1 回归（含 §2.1） | 131 通过 |
| explicit execution Python 已知答案及集成测试 | 13 通过 |
| identity manifest Python 测试 | 3 通过 |
| 受影响包全目标 Clippy，`-D warnings` | 通过 |
| nightly 全工作区格式检查 | 通过 |
| replay 包 LLVM 覆盖率命令 | 通过；行覆盖率 **74.80%**，不作最终验收声明 |
| C++17 原版公开客户端，`-Wall -Wextra -Werror` | 通过 |
| 推荐配置实际双端 GET/HEAD/POST/GET | 四个生命周期均观测到；九个设置及八个最终 TX 读数一致 |

覆盖率仅含 Rust 包：外部 Python 集成测试未插桩，因此该命令中 explicit 二进制
为 0%。Python/C++ 覆盖率未测；无排除或达标声明。POST 仅用 `fruit=pear`，
明确给定表单类型及长度，不是官方用例。保留报告仍将官方预期及总体兼容性设为
held；有限读数一致不提升该结论。

归档保留双端原始输出、MEX1、准确输入、配置和报告。在 `/tmp` 解压，按上文 CLI
重放：输入换成 `/tmp/t2898-checks/paired/records.json`，配置换成
`/tmp/t2898-checks/recommended.conf`，重新构建客户端并使用新输出目录。
任务完整 argv 也保留了构造及有限断言。工具链为 rustc/cargo 1.100.1、x86_64 GNU；
pkg-config 及原版运行时均报告 ModSecurity 3.0.17。原版源码压缩包 SHA-256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
本证据不证明上游宿主来源、官方套件通过或剩余有效语义 Gap 已关闭。

## T-2931 回执关联

新增 `startup_receipt.py` 从 `explicit_execution.py` 输出目录构建失败关闭的机器可读回执。
它按配置包含顺序列出未修改的推荐配置、CRS setup 和全部 27 个规则文件，保留源文件
摘要/大小、Rust 有序读取回执、native `LOAD` 返回值/解析诊断及公开配置行，并关联双方
已有的九项配置和八项最终 TX 读取值；不会从清单推导实际值。命令：

```sh
python3 verification/crs_offline/startup_receipt.py \
  /tmp/effective-results/report.json /tmp/effective-results/startup-receipt.json
```

缺失、重复或格式错误的 native `LOAD`/`CONFIG` 行、图不完整、运行前后源文件变化或任一
读取值不完整都会保持 held 并返回非零。记录 CRS 预期提交
`af4996c059bb1bdfc269f685b5c816d33027f242`，同时明确安装导出没有 Git 元数据，因此提交身份
未验证；记录附录 A 的 ModSecurity 源码归档 SHA-256，但须在规定环境独立核验实际归档。

v3.0.17 公共 native loader 不提供逐文件读取遥测，因此 native 源读取证据明确不可用；有序
清单只是运行前后摘要快照，并非 native 实际读取证明。861 是 loader 返回值，不是语义接纳数或
等价规则数。回执仅关联双方有限可观察配置及事务成员，不能证明全部配置效果、规则适用性或
兼容性。`status=observed` 仅代表有限回执字段结构完整，不表示 §2.2 就绪。Gaps 仍开放。

## 附录 A 宿主与源码来源核对（worker profile）

后续离线 worker 镜像新增 `$CRS_REFERENCE_DIR=/opt/crs-reference`。
其 `profile.json` SHA-256 为
`2ce9a35bb6dd7a184010df8d3c8113c324f0239307245b5479b20de28c3c7823`；下列相关文件已按
该目录的 `SHA256SUMS` 核验：`host/oracle-version.txt`（`b3f6b079...`）、
`host/oracle-load.txt`（`f6beee0a...`）、`host/oracle-link.txt`（`12f10aa3...`）、
`host/oracle-nginx.txt`（`7d95beb7...`）、`host/nginx-build.txt`（`83221067...`）、
四个 `host/modsecurity/*.conf` 文件，以及
`src/connector/src/ngx_http_modsecurity_module.c`（`76f5502c...`）。清单将 CRS 4.31.0
固定到 archive SHA-256
`e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0` 和上游提交
`af4996c059bb1bdfc269f685b5c816d33027f242`；解压后的
`/opt/owasp-crs-4.31.0` 不含 `.git`，因此身份依据归档来源，而非本地 Git 元数据。

oracle 文件表明行为参照运行时为 ModSecurity 3.0.17，连接器为 ModSecurity-nginx 1.0.4。
对应宿主加载记录为 inline/local/remote 规则数 `0/872/0`。该宿主加载并非回执中的本地
public-API 运行：后者使用未修改的 recommended 配置、CRS setup、27 个 CRS 规则及显式尾部
设置，返回 861。宿主展开后的 Nginx 配置和 `modsecurity_rules_file` 路径描述另一套集成
配置；两项数量均不代表等价或完整有效配置一致。worker profile 还将另一份
upstream configuration-only 材料标记为 ModSecurity 3.0.16。它仅用于来源追溯，不是行为
oracle。现有回执绑定到本地验证的 `/usr/local` ModSecurity 3.0.17，而非 3.0.16 上游文件。

这些来源补充了来源背景，但未增加已完成的原始测试配对阶段。此固定 T-2931 SHA 上新完成的
原始用例配对阶段为 **0/5334**；启动探测不是官方阶段。由于此处没有可核对的阶段级合并报告，
不声称累计配对数。官方断言结果、宿主与本地配置的一致性、原生逐文件读取证据仍未解决。
