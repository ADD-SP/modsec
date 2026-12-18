# 参数计数目标更新（T-2853）

## 设计与范围

已修复的集成基线为 `ebf56700fc911c6e59ed9756e267a952526f665f`。
在此版本复现 T2838-COUNT-TARGET-UPDATE-001 登记的全部 12 项计数目标更新加载差异：
48 对原始夹具中 12 对不同，其余 36 对一致。基线原始证据为制品
`54bc03ba-9fa5-4cf9-98ec-01016d8abde3`。

原版将普通变量目标附加在原始计数变量之后，并不把计数替换为成员值。
将支持的正向 ARGS/ARGS_GET/ARGS_POST 计数降为现有的有序候选求值：
先提供一个拥有字节存储的十进制计数候选，再处理保留位置的普通参数附加目标。
计数身份与物理参数身份保持分离。ById、ByMsg 和带引号的 ByTag 共用此处理；
ByMsg 保留原有选择器规范化方式。选择与动作遍历保留目标来源、重复成员和忽略大小写的字典分组。
捕获范围始终与其拥有存储的已转换输入配对，在每个候选的普通 TX 动作之前重放，
最终捕获来自相同遍历次序的最后一个成功候选。生产代码不识别规则编号或夹具名称。
未修改公共 API、依赖、锁文件或官方实现。

新路径明确拒绝未支持的计数族、否定、multiMatch、规则链、自定义赋值/动作提供者、
非 TX setvar 效果，以及非参数或排除型附加目标。保留原有普通目标和独立计数行为。
本次有限测试测量普通正则/数值/字符串操作符、捕获、转换及稳定运行时宏参数；
不据此宣称任意自定义操作符、地理查询、干预动作、审计/持久化存储或动作自行修改的
运行时操作符参数完全兼容。未重复实现独立的 TX 计数捕获修复（#1379）和目标排除工作（#1364）。

## 成对证据与永久回归

未经修改的 `/usr/local` ModSecurity v3.0.17 是唯一基准，通过 pkg-config 和运行时身份核实；
所提供的源码归档 SHA-256 与附录 A 一致。仅使用普通本地合成事务，无插桩、外部流量、
凭据使用、官方输入修改或全量环境日志。`provenance.txt` 记录版本、库哈希、
允许记录的 Cargo 设置和源码等价性。

- 原始 48 对 / 624 个事务：**零差异**，包括此前拒绝的全部 12 对计数更新 / 156 个事务。
- 变体 252 对 / 4536 个事务：**零差异**。覆盖三个更新指令、六种计数选择器形态、
  七类操作符/捕获/转换变体，以及 18 个按相同规则集复用、彼此独立的 query/form 事务。
  包括缺失/空值、混合大小写和重复名称、零/非零计数、字面/模式成员，以及原目标和附加目标分别成功或失败。
- 完整源码、输入和原版/Rust 原始观测：制品 `9c74ae8f-11fe-48f6-b8e6-00513b24c27e`。
  实测生产源码为 `ec74c6bf176423cc7eee027b3adfad8cd050644d`，
  与 `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8` 的生产源码一致（仅测试/夹具变化）。
- 三个归入共享 `request_count::target_updates` 的永久测试，按保留的原版观测重放 1092 个事务，
  并测试非法及未支持的加载路径。原输入未修改。在
  `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8` 定向测试通过；制品
  `73a119e1-3092-411d-bb01-de5ba2eb730b`。
- 首轮附加探索发现新接纳的计数更新存在捕获重放缺陷，失败源码和观测保存在制品
  `44064b63-d90e-40cc-ae71-e4d52ef5f00c`。其中也保留 84 项无引号 ByTag 语法探测失败，
  不计为引擎结论；改用带引号操作数恢复解析器原本支持的语法。捕获修复位于 `ec74c6bf1`。

```
OUT=/tmp/t2853-paired bash verification/count-target-updates/reproduce.sh
cargo test -p modsec --test request_count --locked count_target_updates
```

比较器核对加载成功、阶段继续结果、无干预、有序回调/保留消息与 logdata、
规则/阶段/严重性/标签关联、TX count/last/walk/snap 回读及事务身份检查。
保留原版原因字符串，但不要求措辞或源码位置逐字一致。
负向控制能拒绝变化的 logdata、阶段结果及事务关联。
这些只是作者观测，不是独立批准、正式随机验证、完整 HTTP/审计验证或一般兼容性证明。

## 分项检查

源码/测试版本 `4812a5a4ca2304b7b752a192ff3fbc3c9d499ad8`：

| 检查 | 命令/配置 | 结果 |
| --- | --- | --- |
| 干净锁定受影响构建 | `cargo build -p modsec --locked --offline --config /tmp/t2853-vendor-config.toml`，`create_container(clean=true)`，将精确 Git 归档解至空 `/tmp/t2853-clean`，无预热/共享 sccache | 通过；制品 `1ece15d1-19a1-4f32-a791-166ee76b4da0` |
| 定向正常/边界/错误测试 | `cargo test -p modsec --test request_count --locked count_target_updates` | 通过：3 个测试，189 个被过滤 |
| 格式 | `cargo +nightly fmt --all -- --check` | 通过；制品 `ab8bd99a-0ad2-4545-9eb3-00c82f92aa2c` |
| 既有受影响回归 / §2.1 | request_count、库与 modsec 测试、最小示例 | 单独安排，尚不声明通过 |
| Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` | 单独安排，尚不声明通过 |
| 覆盖率 | `cargo llvm-cov test -p modsec --test request_count --locked --summary-only` | 单独安排，不声明满足最终验收覆盖率 |

干净构建首次因基础镜像离线索引缺失 json-event-parser 而停止，制品
`d1375b82-879d-493a-ab4b-caa13774e6c5`。复跑使用本地
`cargo vendor --locked --offline` 提供的相同锁定源码。
源码归档 SHA-256 为
`d11f6f2597bad2a97647d292d10ee4fed83e1e70e5cd18f003490f126a32bf73`；
vendor 归档 SHA-256 为
`b83253ec597d9c9846cb95cd45a5c23b834cd04146acd18c34f9681478b53e91`。
从不替换继承的 Cargo 编译标志。不涉及新增依赖版本准入。
全部 Gap 在修复合入并独立复验前保持 OPEN。

## GEO 回归修复后的作者最终检查

源码/测试版本 `48e50efdd9d9e24c2d950cca364a56b183ed486d` 取代上文待定结果。
`775d361fde1625c249ed3a40e49aab5fc979d920` 的广泛测试发现两个既有 GEO
计数身份回归；将新身份投影限制到更新后的参数计数后修复，未改变既有断言。
全部 17 个既有 GEO 测试及三个目标更新测试通过。

| 检查 | 命令/配置 | 结果 / 制品 |
| --- | --- | --- |
| 干净锁定受影响构建 | `cargo build -p modsec --locked --offline --config /tmp/t2853-vendor-config.toml`，新建 `clean=true` 检出、原锁定本地 vendor、继承编译标志 | 通过；`f9c0a6fd-16e6-483c-a235-5453603cecab` |
| 既有受影响回归 | `cargo test -p modsec --locked --offline` | 2490 通过、15 个既有忽略；`94c8750c-9b70-4d56-be55-acdf25c59dc8` |
| §2.1 示例 | `cargo run -p modsec --example three_transactions --locked --offline` | GET 继续、POST 拒绝 403/1001、GET 继续；`1faea917-3f47-47cf-9032-2d3dd3e25a24` |
| Clippy | `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings` | 通过；`330c22a4-62ba-4a74-8e7b-03652ae537ed` |
| 格式 | `cargo +nightly fmt --all -- --check` | 通过；`d0f8262b-4da2-4380-84ad-af41117117c5` |
| 双端观测 | `bash verification/count-target-updates/reproduce.sh` | 300 对 / 5160 个事务零差异；`e359b3b7-13bb-4cc7-9c0a-f1533267cdd3` |

测试、Clippy、格式及双端命令分别由成功作业 `job-0000000000004956` 归档，
汇总 `03f01588-cb41-4c02-a6a6-3742146c9194`。刷新干净构建使用的 vendor 归档
SHA-256 为 `096253d355b4c4ed5a579882622498740f2c70cc225c4d40c01a31f5b46ec807`。
此前 `775d361` 的 request_count 单套件覆盖率检查通过，所有插桩代码合计行覆盖率
45.41%（不是全套件覆盖率）；制品 `40989999-ac5d-4a70-a114-163044092df3`。
其后唯一生产变更限制 GEO 身份分支；保留这份限定范围的历史测量，
不声明为当前 head 或最终验收覆盖率。忽略测试不计作已执行。
仍需独立审查及适用 Safety 证据，两个 Gap 保持 OPEN。

## 间接 FFI / Safety 清单

未新增或修改项目自写 unsafe 块、函数或 impl。明确标出间接 FFI，
须追加独立审查与 Safety，而不是豁免：

- `modsec::regex::Regex::{new,with_pattern,is_match,captures}` 及目标列表 NameMatch 的编译/匹配
  调用未修改的安全 PCRE2 封装。新计数字节和拥有存储的捕获输入改变可达的生命周期/选择组合；
  作者夹具覆盖空值、重复值、转换、动态展开及非法输入。
- 先前计数操作符中接纳的 `@geoLookup` 现在可经相同求值器接收附加参数值。
  保守计入受影响的项目对象：`modsec::geo::GeoDatabase::{open,lookup}`、其 `Drop::drop`、
  `unsafe impl Send`、`unsafe impl Sync`，以及未修改私有 C 封装的 open/lookup/close 资源生命周期。
  未改变 unsafe 契约、约束或依赖。作者成对夹具未覆盖此可选路径；
  独立 Safety 必须在公开 head 判定并报告适用的逐对象覆盖。
- 原计数编译器不接纳 detector FFI 操作符；本补丁不改变其接纳范围或封装。

Miri 不能执行真实 PCRE2/地理查询 FFI。适用路径仍需原生执行与独立 Safety 证据。
作者不声称安全证明或合并批准。
