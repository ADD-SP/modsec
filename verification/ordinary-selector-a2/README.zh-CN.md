# A2 集成后的普通选择器效果重放

本文仅为作者证据。实际依赖主线为
`1aecb789e298e4276db34a365a5c678b9045542d`，合并检查点为
`a744f37bd3cc292ad818b0c86b8e8436e4daead9`。冲突处理同时保留主线正向
TX 元数据与本 PR 混合选择器最后成功候选元数据；两侧共享测试均保留。
生产树已删除 CXX 桥；相对该主线没有新增依赖。

运行 `./verification/ordinary-selector-a2/reproduce.sh`，从源码编译原版
ModSecurity 3.0.17 公共 API 客户端。两端读取同一个物理 `rules.conf`。
输入完整定义在 `native.cpp` 和共享测试
`multi_match::safe_collection_order_composes_with_mixed_replay_and_later_tx_reads`。
三个独立普通合成事务覆盖重复/不同请求头名、混合查询键与方法及缺失键、
重复表单值、空/不匹配/缺失输入、整个 TX 与阶段 2 回读。没有使用历史制品、
旧二进制、官方测试集输入、流量、插桩或干预接口。

原始输出为 `native.out`、`native.stderr`、`rust.out`、`rust.stderr`。
8 条有序 SEM 记录全部一致，核对规则身份、消息、logdata、次数、路径、
最终名称、捕获及后续回读。原版 URI/请求头/请求体返回均为 1。Rust 另核对
各后续阶段 Continue、类型化 TX 值及没有额外消息。规范化仅提取 SEM 行，
不代表诊断措辞、偏移、审计序列化、原版全部阶段返回或所有日志元数据一致。
不宣称完全兼容或 Safety 通过。

已核实 rustc/Cargo 1.100.1、rustfmt 1.12.0-nightly
(cb1dc3302d 2026-12-11)、pkg-config/运行时 ModSecurity 3.0.17；附录 A
压缩包 SHA-256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
继承 Cargo 设置，没有覆盖编译标志。

## 单列相邻差异

首次夹具还对请求头名正则执行 capture，发现
SELECTOR-A2-HEADER-CAPTURE-001：原版 TX.1 为 Basket，Rust 为 Orchard，
但双方保留的请求头消息值/名称都是 Basket。`header-capture.conf` 与
`header-capture.native.*`、`header-capture.rust.*` 保存输入和失败证据。
独立已知差异回归保留原版断言，默认显式忽略，不计通过：

```
cargo test -p modsec --test chained_rules --locked header_name_capture_retains_last_native_candidate_known_gap -- --ignored --nocapture
```

全新主线 1aecb789 分离工作树仅添加该自包含测试和夹具后，也执行一个测试并
以同样值失败，见 `header-capture.main.*`。首次误在主目录选择默认忽略测试
的命令不算主线证据；后续命令已修正目录并真实执行。该问题未修复，不报告
兼容。通过夹具只去掉头规则的 capture，明确断言空捕获；混合查询/表单捕获
断言仍保留。这是新增相邻验证范围的明确边界，没有删除原有 PR 断言。

## 实际交互与 §6.4 清单

A2 安全 Rust 排序由 variables 的集合/头投影、求值器复数元数据、响应模式、
斜线名称及审计头序列化共享。混合重放仍按选择器声明顺序，分别逆序每个具名
查询/表单键的物理重复值，并保持捕获配对；不能用整个集合的 A2 次序替代。
真正交互为保留元数据、共享 TX/捕获和后续规则；新增用例在同一事务组合头投影、
混合重放、整个 TX 和表单。原有多键、POST+方法、名称模式、链起点及混合早期链/
完整轮次回归均保留，包括 #7816349809 要求。不主动扩展 chain、multiMatch、
标量 TX/ByMsg、NAMES、宿主覆盖、语法或头行为；保留主线实现。历史反例和作者
对照证据仍只属于其原端点，不冒称新头或独立结果；本实验不重放历史输入。

相对集成主线，没有新增/修改项目 unsafe 函数、方法、块、impl 或 FFI 边界。
旧 header_bridge::ffi::header_indices、生成 CXX 边界、原生实现和解码器已从
实际树移除，旧 CXX 阻塞仅属历史。受影响的候选重放、捕获配对、TX 写入和上述
保留元数据消费者是安全 Rust；collection_order、variables、evaluate、state、
fields 无 unsafe 对象。正则仍经既有 pcre2 安全接口，重放不增加转换/操作符调用
或改变所有权契约。删除 CXX 后，作者未识别 PR 特有增量间接影响的项目 unsafe
对象；不宣称测试、放行或修改其他 FFI。Driver 与独立审查者须对完整发布头
复核清单，普通 QA 不能替代任何适用专职 Safety 证据。

新增共享 `argument_substring::substring_origin_delivery_composes_with_mixed_query_method_effects`
永久覆盖 #7816349809 的集成元数据交互：三个事务组合单选择器 Contains/来源
投递与多键/方法重放，包含交换重复项及空/缺失输入，断言保留和回调来源偏移、
事务关联、混合/后续消息不泄漏来源原因，以及类型化次数/路径/捕获和阶段 2
回读。定向锁定执行一个测试通过。最初测试预期误用了三字节 GET 前缀，已按
实际四字节 pear 方法修正偏移；不是生产修复。本项仅 Rust 功能 QA，不是新增
原版对照或 Safety 证据。

## 当前集成：请求头捕获与 TX 标签

Swarm `merge_base` 导入已核实主线
`690175e649c6e29bf286462353db68391682f857`，包含 #1236
（`eb3595b7540694d2b0dfe75a3db3ae6770f50438`）和 #1235。
唯一文本冲突为双方新增的 Gap 记录，现保留两侧历史；本次没有生产代码
冲突修正或新增行为。主线请求头捕获、名称/模式处理、TX 存储标签拼写及
终结查询轮次均保留。PR 净生产改动仍仅为 evaluate.rs 的普通命名
GET/POST 与 method 混合处理。

原 `header_name_capture_retains_last_native_candidate_known_gap` 测试入口已启用，
不再忽略；原输入和 Basket 断言保留，新增三个物理成功候选计数、单条保留
请求头消息、POST/body 后续读回、直到 logging 的捕获与消息稳定性断言。
新增计数首次误用了两个不同名称，已改为三个物理候选；未改变生产代码或
原捕获断言。定向 locked 测试通过。上文历史失败不是当前提交的结果，亦不
宣称独立关闭 Gap。

既有 A2/混合重放/后续 TX 读回及子串来源组合控制原样保留，包含 #7816349809；
导入的 header-garden 与 TX-label 分组回归也保留。当前检查和全新原生观测
在 PR 单独记录；不把旧存档或撤回工作当作新证据。

### 更新 §6.4 清单（不是放行结论）

直接新增/修改的项目 unsafe 函数、块或 impl：无。安全 Rust A2 和旧 CXX
桥已移除的事实不变。间接清单必须包含现有安全包装函数
`modsec::detector::detect_sqli`、`modsec::detector::detect_xss` 及对应 unsafe
extern 声明 `modsec::detector::modsec_detect_sqli`、
`modsec::detector::modsec_detect_xss`：混合生产者可把保留 TX/捕获字节交给
后续消费者。这修正此前“无间接受影响对象”的判断。作者不测试或检查
检测器逻辑、分类、安全行为或私有 Safety 材料。仍须由 Driver 安排当前完整
已发布提交的独立 Safety，不转移旧报告放行；相对集成主线无新增依赖或
FFI 契约改动。

## 静态规则编号列表集成

Swarm `merge_base` 无冲突导入主线
`c36e0e3a7d6680c9916d214c05e79e151212fe69`（#1237）。该增量只改变静态编号列表
解析和启动时删除，不改变求值顺序；无需修改生产代码。共享测试中的
`static_id_list_composes_with_mixed_replay_without_leaking_removed_effects`
复用现有 A2 物理规则，对照不删除、空格分隔的双编号删除和独立删除指令，
检查 GET 与表单/方法计数、捕获、路径、精确保留消息及独立事务的后续阶段稳定性。
#7816349809 来源/元数据、请求头捕获和 TX 标签对照仍有效；未扩大 chain/multiMatch
范围。新增对照仅为 Rust 功能检查，不是原版对照或 Safety 放行。上述四项间接受影响
§6.4 对象仍适用；未改变直接 unsafe 对象、依赖或 FFI 契约。
