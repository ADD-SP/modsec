# RESPONSE-KEYED-CANDIDATE-TX-002 — keyed response assignment order

## 状态与范围

已确认第一阶段响应值语义差异；T-1532 添加了定向修正和永久 Rust 回归测试。本记录仅涉及重复匹配字段上的 `RESPONSE_HEADERS:<key>` 普通 TX 效果。不包括公开 PR #795 评论 7757841308 中另行记录的交错分组顺序观察（Open A），该项仍未关闭。

## 实际反例与对照

原始公开配对复现位于 PR #795 评论 7757841308。Rust 与 C++ 客户端从相同物理路径读取 `keyed-response.conf` 和 `cases.tsv`，输入相同的合成响应头；没有网络流量。客户端分别通过 Rust 公共 `Engine`/事务 API，以及未修改的本机 ModSecurity v3.0.17 公共 API（C++17）执行。环境核验、源码和夹具哈希、构建命令、阶段调用、完整输出、基线提交及版本均记录在该评论中。原始观察如下：

| 输入 | 修复前 Rust | 原版 v3.0.17 | 说明 |
|---|---|---|---|
| `X-Basket=plum;x-bASKET=plum`，键控选择器 `RESPONSE_HEADERS:X-Basket` | hits 2；trace `seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET`；最终 label `RESPONSE_HEADERS:x-bASKET` | hits 2；trace `seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket`；最终 label `RESPONSE_HEADERS:X-Basket` | 候选数量一致，但连续 `setvar` 宏效果顺序不同，后续 TX 读取可见。 |
| 反转响应头顺序 | 最终 label `RESPONSE_HEADERS:X-Basket` | 最终 label `RESPONSE_HEADERS:x-bASKET` | 两端各自的最终标签均随输入反转，但彼此仍不一致。 |

集成 #795 后，同一复现的 Rust 计数已为 2，但 TX trace/最终标签仍与原版相反。此前基线计数为 1，因此本修正必须在保留 #795 多重匹配计数的同时调整赋值效果顺序。逐字节输入、完整客户端源码、双方完整结果及精确命令/环境信息保留在上述公开评论中。本摘要不外推未测行为。

## 修正与回归

对独立键控响应头选择器，按候选顺序的反向应用普通 TX 赋值效果，以匹配实测原版顺序。此修改不反转操作符遍历、匹配真值或保留的单一匹配上下文。现有非键控响应头正序赋值及两/三候选测试仍保留在同一测试目标中。新增永久测试断言重复计数、完整 trace、最终标签，以及 phase 5 对标签的读取。

运行引擎回归：

```sh
cargo test --locked -p modsec --test keyed_response_replay
```

原版配对复现的命令及精确源码版本见 PR #795 评论 7757841308。本对照是合成输入上的本地兼容性检查，不代表广泛顺序兼容性。唯一项、未命中、转换、新事务、规则链及键控请求控制尚未纳入新增 Rust 回归断言；其范围仅限公开复现报告所述控制。

## 保留的配对复现

C++17 公共 API 客户端及物理夹具为 `RESPONSE-KEYED-CANDIDATE-TX-002-native.cpp`、`RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf` 和 `RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv`。小写转换版本为 `RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf`。在仓库根目录执行：

```sh
g++ -std=c++17 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-native.cpp -o /tmp/native795 $(pkg-config --cflags --libs modsecurity)
/tmp/native795 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
cargo run --locked -p modsec --example probe795 -- verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
/tmp/native795 verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
cargo run --locked -p modsec --example probe795 -- verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-keyed-lower.conf verification/gaps/RESPONSE-KEYED-CANDIDATE-TX-002-cases.tsv
```

两端均接受两份配置，且在共同输入案例上一致。pair 输入下，`t:none` 和 `t:lowercase` 均得到 `seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket`，最终标签为 `RESPONSE_HEADERS:X-Basket`；反转输入会反转保留的标签。原夹具还包含三项、全新事务、未命中、唯一项和混合值案例。这是修复后的实测；修复前 Rust 与原版观测保存在 PR #795 评论 7757841308。作者侧在精确端点 `8ca5d540dd1ebc49a50ff3388eab764801820fed` 对原版 v3.0.17 公共 API 客户端进行了 48 个事务的配对比较，覆盖八种配置（Basket、Peach、两种选择器顺序；`t:none`/`t:lowercase`）以及成对、反转物理输入、唯一、未命中、新事务和转换案例。在本次直接上下文修复之前，phase-3/phase-5 TX 摘要、命中数和后续计数读取均为 48/48 一致；完整保留的 `msg`/`logdata` 候选序列为 28/48 一致，直接候选关联为 28/48 一致。该证据将剩余的直接上下文差异与已正确的 TX 回放区分开。当前永久 Rust 回归覆盖两种选择器顺序和两种物理顺序，不声称断言全部 48 个配对案例。无关交错组及更广泛排序语义不在此结论内。完整作者侧客户端源码、配置、修复前后及原版原始输出、48 行矩阵和命令/环境来源保存在 Swarm 证据包 `9140c1fc-b3a4-4a7e-9d64-cd78cc7bc938`（SHA-256 `c6f48b9c677c824fdfd949e0fb274428a58e8f7d7757fd3502436d112f24d263`）及报告 `cf42615a-0732-40f3-a04e-f3a474634c00`；这是参与实现者的测量，不是独立审查。证据包中的原版客户端使用 `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`，对照本机核验的未修改 v3.0.17；Rust 公共 API 客户端位于 `evidence/t1532_pair.rs`。
