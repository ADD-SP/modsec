# 响应名称数值计数与物理大小写关联（T-2673）

## 范围与结果

在 #1272 合入后的基线 `dd33f44312c7eb75878142b81898e922a3695c55`，
通过本地公开 API 进行新的作者侧对照，**限定范围内未发现差异**，因此不修改生产代码。
这不是独立确认、不可获取的原始私有输入的精确重放或完整兼容性证明；两个历史 Gap
继续等待独立确认。

两个独立客户端读取相同规则与 TSV，一次加载后复用规则集执行 33 个合成 GET 事务。
响应为 text/plain、200 HTTP/1.1、正文 `garden pear`。十一种有序输入分别在阶段 1 前、
阶段 1/2 之间、阶段 2/3 之间附加响应头；规则观察阶段 1/2/3/4：

- 实际数值 `&RESPONSE_HEADERS_NAMES:/^X-Plant$/ @ge 0`，与名称元数据分开，
  后续规则读取 TX 中的计数。
- `RESPONSE_HEADERS:/^X-Plant$/ @streq pear`，记录名称/值与 TX。
- 字面响应值计数和响应名称总计数作为对照。
- 相同拼写重复头的两种值顺序；`x-plant=pear;X-Plant=plum` 及反序；
  单个、空值、仅小写、无关名称、缺失/新事务，以及缺失后的重复事务。

附加后重复或混合大小写计数均为 2，单个/空值/仅小写为 1，无关/缺失为 0；附加前为 0。
混合大小写两种物理顺序在附加后均能匹配 pear，附加前、空值及缺失不匹配。
因此明确区分相邻阶段及不同物理拼写，并非重复 #1272 的计数元数据命名修复。
`summary.txt` 仅投影原生实际结果；`actual/` 保留完整相同输出（33 事务、132 阶段快照，
每端 1870 行），不是另造预期。

## 复现与来源

```sh
sh verification/response-plant/reproduce.sh /tmp/response-plant
cargo test -p modsec --locked --test request_fields response_plant::numeric_name_counts_and_case_association_match_native_across_attachment_phases -- --exact
```

原生客户端核实运行时 3.0.17，脚本核实 pkg-config 3.0.17 并打印附录 A 归档校验值：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
运行库为 `/usr/local/lib/libmodsecurity.so.3.0.17`，未修改原生源码、未插桩、无外部流量。
原生编译采用 `-std=c++17 -Wall -Wextra -Werror` 及 pkg-config 标志，
Rust 使用锁定依赖和继承设置。rustc 1.100.1 (20ddd0171)、Cargo 1.100.1 (3acc79c0c)、
nightly rustfmt 1.12.0-nightly (cb1dc3302d)。未变更依赖或特性。

D/R 记录逐字对比回调与保留消息的规则 ID、消息、展开 logdata、有序标签及其关联/顺序，
不归一化。两端通过后续读取规则观察 TX；Rust 另核对公开 TX 读取（含未匹配槽缺失）。
原生断言各阶段成功返回，Rust 断言 Continue。没有阻断规则、审计接收器、时间/随机状态、
捕获或持久集合。永久回归位于既有 request_fields 测试程序，没有新增测试链接单元；
example 仅是离线公开 API 复现客户端。

## 边界与清单

先阅读历史 Gap 文本和 #1272 讨论，再选择新普通输入；未使用旧套件归档或事件材料。
未修改生产语义，仅排除实测版本/配置中的剩余差异。不覆盖任意选择器、规则链、multiMatch、
排除/目标更新、其他操作符、日志渲染、请求/查询/正文集合或检测器行为。
原始完整私有输入不可获取，不声称精确重放。

§6.4 差异清单：未修改生产文件、依赖、unsafe 块/函数/impl、FFI 包装/契约、生命周期或所有权。
新增 C++ 客户端仅验证时调用原生公开接口，不链接到 Rust 引擎；Rust 验证/测试仅使用既有安全
公开 API。没有生产行为变化，因此不存在新增输出通往间接 unsafe 消费者；未识别此差异中新增
或间接受影响的项目自写 unsafe 对象。本清单不是 Safety Agent 结论。

各检查分别记录于 CHECKS.md；独立确认待完成，不归因历史根因修复，不关闭 Gap。
