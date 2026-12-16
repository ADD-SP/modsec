# RESPONSE-HEADERS-COUNT-UPDATE-BYID-001：原生配对证据

## 来源与命令

该差异发现于 Rust 基线 `0a4edc479a111fee9bc0b127197811b139048082`（公开 #886 / #7767060142）。参与设计的原生实现成员 agent-4191 使用未修改的本地 ModSecurity v3.0.17 和公开 C++ API 客户端完成测量。这是实现侧设计证据，不是独立复验或 Safety 报告。原生夹具与结果 artifact：`651b8365-3cf8-47ea-89c6-d1fd1b15ed4d`（SHA-256 `82e7972b02ac32dfd6581b133de90c58498e9d3d75925a7460898fcfcb92751c`）；顺序补充测试 `27b0c56b-d58e-434b-8962-6870f70941fb`（SHA-256 `22aff0439d20df3bde40b2fc675892cb179fa1d438d830cec71bbc51bac5220c`）；配对源码和原始结果 `372cfbf9-6576-4469-9171-83adf8dee9e2`（SHA-256 `0454a87647bae66663d6d82d164465b6e7fbaff06bc7965540d21dd9ae6d0dda`）。所有值均为合成水果标签；未使用流量、策略、干预、安全测试、插桩或网络。

参考环境为 Linux x86_64、g++ 14.2.0、`/usr/local` 的 pkg-config/runtime `ModSecurity v3.0.17`；官方源码归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。允许披露的环境信息及源码/版本核验保存在上述 artifact。Rust 对照使用同一物理规则文件，分别使用 `/tmp/count-pair/target-before` 和 `/tmp/count-pair/target-after`，执行 `cargo build -p modsec --lib --locked --offline`，并以 `rustc --edition=2024` 编译公开 API 客户端。该行为测量与 PR 中的验收检查分开。

原生复现命令：解包原生 artifact 后运行 `bash /tmp/native-count/reproduce.sh`；主要用例为 `./client /tmp/native-count/added_total.conf`。Rust 配对命令：`bash reproduce-rust.sh /workspace [scratch-directory]`；生成的公开客户端命令为 `/tmp/count-pair/client-{before,after} /tmp/native-count/added_total.conf`。原生可执行文件和完整实现侧源码保存在引用的 artifact 中，未提交到仓库。实际共享规则输入为 `added_total.conf`；完整原生与 Rust-after 观察分别保存在 `native-added-total.raw` 与 `rust-after-added-total.raw`。

规则 996001 使用 `RESPONSE_HEADERS:X-Apple @streq 3`、phase 3、pass/log、合成 TX 计数和匹配变量元数据；通过 `SecRuleUpdateTargetById` 添加 `&RESPONSE_HEADERS`；后续 996002 读取 TX 计数，996003 读取总数/协议/状态。原生公开宿主调用依次为 connection、URI `/fruit` GET HTTP/1.1、request headers/body、附加响应头、response headers `(200, HTTP/1.1)`、response body、logging。规则集每次加载一次并复用到八个独立事务，响应头数量为 0/1/3/4，原始 Apple 值为 plum/3。合成头按 X-Apple、X-Pear、X-Plum、X-Peach 顺序添加；响应头在请求处理之后附加。未构造实际协议流量。

## 观察结果（原生与 Rust-after 的有序读回一致）

| 附加头数 | 原始 Apple | 原命名目标 | 新总数目标 | 996001 动作次数 | 保留的匹配名称 |
|---:|---|---|---|---:|---|
| 0 | 不存在 | 未匹配 | 匹配 `0` | 0 | — |
| 1 | plum | 未匹配 | 不匹配 `1` | 0 | — |
| 1 | `3` | 匹配 | 不匹配 `1` | 1 | `RESPONSE_HEADERS:X-Apple` |
| 3 | plum | 未匹配 | 匹配 `3` | 1 | `RESPONSE_HEADERS` |
| 3 | `3` | 匹配 | 匹配 | 2 | `RESPONSE_HEADERS` |
| 4 | plum | 未匹配 | 不匹配 `4` | 0 | — |
| 4 | `3` | 匹配 | 不匹配 `4` | 1 | `RESPONSE_HEADERS:X-Apple` |

这表明候选按 OR 求值而非 AND：原目标和新增目标分别匹配时都会执行计数动作，但最终只保留一条规则消息/回调，其元数据来自最后一个匹配候选。新增值是附加条目的总数，而非 `X-Apple` 的数量。下游 `pear` 规则读取最终 TX 副作用，`apple` 规则读取总数、响应协议和状态；例如三个响应头会得到总数 `3`、协议 `HTTP/1.1`、状态 `200`。这些下游规则在附加响应头后的 phase 3 执行。原生阶段记录显示规则只在 response-header 处理时出现；本报告不声称支持提前预加载。事务彼此独立。

artifact 中其他配对用例区分顺序和重复：重复 count additions 均匹配并执行动作；原始命名目标加两个相同 count additions 在三者都匹配时产生三次副作用。不同新增目标的顺序可观察：`&RESPONSE_HEADERS|RESPONSE_HEADERS:X-Pear` 最后保留 Pear 元数据，反向顺序则保留 count 元数据。新增目标按声明顺序执行，原目标先于 additions。相邻 setvar 轨迹验证逐候选动作；原生公开回调和有序规则读回验证只保留最后匹配上下文的一条消息。Rust-after 与这些原生轨迹一致。结论仅适用于实测规则、操作符和输入。

## 错误及不支持范围

原生与 Rust 均以类型化加载错误拒绝添加 `RESPONSE_HEADERS_COUNT` 和 `&RESPONSE_HEADERS_COUNT`（Rust `LoadErrorKind::Syntax`）；拒绝的规则不运行事务。两者均接受直接使用 `&RESPONSE_HEADERS`。原生接受但本 PR 范围之外的组合包括新增 keyed response-header 目标、原目标为 count/keyed-count、原目标中的重复 count、整集合 union 以及部分混合顺序；Rust 仍不支持这些形式，不将其算作兼容成功。未要求原生错误文本逐字相同。本报告不覆盖 ByMsg、链、预加载时序、重复 phase 调用、审计 sink、扩展、任意操作符/映射或宿主 singular getter 等价性。其余差距仍保持开放。

独立原生确认及逐对象 §6.4 证据仍为必要条件；本报告记录测量结果，不证明完全兼容或内存安全。
