# T-1403 原版参与测量

这是作者侧配对测量，不是独立审查，也不包含 Rust 验证。所有程序和配置仅用于临时研究；没有生产 libmodsecurity、产品修改、命令钩子、外部目标、真实语料或敏感头数据。

## 复现与环境

在参考镜像中运行 `./run.sh`。脚本依次执行 C++17 编译、原版运行、Python 断言，均单独成功，完整脚本也重跑成功。具体命令在脚本及英文说明中。使用 pkg-config 发现的 3.0.17 和未经修改的已安装 `/usr/local/lib/libmodsecurity.so.3`，无插桩。`environment.txt` 保存编译器、平台、动态依赖、相关环境设置、哈希；源码归档哈希符合任务要求。检查了公开头文件中的 processResponseHeaders、processLogging、m_rulesMessages 和 rule_message.h，没有使用不存在的 getLog。未声称 Rust 构建、测试、Clippy 或格式检查通过。

## 配置与输入

两端应读取同一物理 `shared.conf`，SHA256 为 `4d3c67a9065deed92ac7820847c9dfce8f153c773ed77b132f9671d297513b1c`。共有 102 条规则、4 条指令，生成过程在 generate.py。在阶段 1、3、5，分别对两个头名称集合的 X-Fruit、x-fruit、X-Color、X-Missing 执行普通 msg/logdata 展开、TX.fruit 赋值和紧随其后的读回；另有 t:none 的直接 @streq 正反断言。

复用规则集，依次创建全新事务 A/B/C，均为 GET /fruit HTTP/1.1、合成本地连接、响应 200 HTTP/1.1。A/C 请求按顺序添加 X-Fruit: apple、x-Color: green，响应按顺序添加 X-color: yellow、X-FRUIT: plum。B 请求和响应均只有 X-Pear: pear。

调用顺序为连接、URI、请求头、请求体、添加响应头、响应头、响应体、日志。请求头处理前绝不添加响应头。未添加任何正文，关闭正文检查及审计文件输出。在阶段 1、3、5 检查保留消息与干预；标准原版日志保留在 native.stderr，自动生成事务 ID 不作对照键。

## 实际结果

成功加载 102 条规则，21 次生命周期处理均返回 1；9 次干预检查均不活跃，状态 200，disruptive=0。

A/C 阶段 1，请求键 X-Fruit 和 x-fruit 均返回名称字节 X-Fruit（十六进制 582d4672756974），X-Color 返回 x-Color（782d436f6c6f72），缺失键为空。此时所有响应展开为空，没有响应直接谓词匹配。

阶段 3 和 5 请求结果不变；响应键 X-Fruit 和 x-fruit 返回 X-FRUIT（582d4652554954），X-Color 返回 X-color（582d636f6c6f72）。键查找忽略 ASCII 大小写，但结果保留输入头名称大小写，不返回 apple/green/yellow/plum 等头值。缺失键始终为空；TX 紧随后续读回和每次赋值一致，包括用空值覆盖先前非空值。B 中所有被测键和读回都为空；B 之后 C 与 A 完全一致，没有跨事务泄漏。

直接谓词仅匹配实际名称的精确拼写：请求为 X-Fruit、x-Color；响应阶段 3 后为 X-FRUIT、X-color。大小写不同的谓词值不匹配，缺失键也不匹配。消息顺序与配置/规则 ID 一致。后续阶段处理后，早期保留消息及 logdata 始终保持逐字节不变的前缀；阶段 1 的空响应消息不会在阶段 3 或日志阶段被补填。

阶段 1/3/5 的保留消息数分别为 A=(18,38,58)、B=(16,32,48)、C=(18,38,58)。包含重复保留前缀的快照消息共 324 行，实际匹配日志 164 条。native.tsv 对 msg/logdata 使用十六进制以保留原始字节；decoded.tsv 是便读视图。check.py 断言值、直接匹配、数量、顺序、保留前缀、返回/干预和全新事务复现。

## 来源、许可证、公告与边界

source-license-advisories.txt 保存原版源码 Apache 2.0 许可证、SECURITY.md 和已发布版本说明中的 v3.0.17 GHSA 修复引用。这是本地公开来源/公告核对，不是在线数据库扫描或安全测试。没有新增升级依赖，没有 Cargo.lock 变更或 crate 发布时间例外，也未涉及 cargo audit/deny。

本测量仅覆盖以上合成 ASCII 名称和值、每键一次出现、一个规则集与三个事务。不涵盖非 ASCII 名称、重复键拼接、选择器/排除、仅值宏、ARGS_NAMES、RESPONSE_BODY、正文处理器、持久化、非法或未知宏，更不证明完整兼容。Rust 必须保留真实未知宏错误；本测量不支持吞错。Rust 作者仍需用精确同配置/输入执行，并保存自己的当前版本、客户端、原始输出、对照及永久回归。

## Rust 配对观测（作者自测）

永久 Rust 客户端为 `crates/modsec/tests/t1403_shared_config.rs`，通过
`include_str!` 使用本目录的同一物理配置，依次构造 A/B/C 事务，并断言阶段可见性、
保留消息数量、消息字节、logdata 字节及新事务隔离。客户端源码可直接复现；未执行归档二进制或脚本。

在仓库根目录以锁定依赖运行：`cargo test -p modsec --test t1403_shared_config --locked`。
在 revision `cdf92586c68de2d78aaee600b088d00cabccd534` 加上本次 Rust 测试改动后，
1 项测试通过。原始摘要：`running 1 test`；
`test paired_shared_native_configuration_a_b_c_order ... ok`；
`test result: ok. 1 passed; 0 failed`。Rust 断言与原生观测的原始字节一致：请求键返回
`X-Fruit`（`58 2d 46 72 75 69 74`），响应键返回 `X-FRUIT`
（`58 2d 46 52 55 49 54`），缺失键为空；阶段 1 保留计数 A/B/C 为 18/16/18，
阶段 3 为 38/32/38。Rust 测试通过公开保留消息及 logdata 接口验证相应 ASCII 字节。
这是作者的定向配对观测，不是独立验证，也不代表完整等价性。
