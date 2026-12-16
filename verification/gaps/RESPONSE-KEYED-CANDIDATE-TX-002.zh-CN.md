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

同一组四个物理响应头用于两种选择器顺序；`R` 表示物理输入反转，不是选择器列表反转：

| 选择器 | 物理输入 | `seed/` 后 trace | 最终 TX 标签/值 |
|---|---|---|---|
| Basket\|Peach | `X-Basket=plum; x-bASKET=plum; X-Peach=pear; x-pEACH=pear` | `x-bASKET/X-Basket/x-pEACH/X-Peach` | `X-Peach/pear` |
| Basket\|Peach | 上述输入反转 | `X-Basket/x-bASKET/X-Peach/x-pEACH` | `x-pEACH/pear` |
| Peach\|Basket | 相同正序物理输入 | `x-pEACH/X-Peach/x-bASKET/X-Basket` | `X-Basket/plum` |
| Peach\|Basket | 上述输入反转 | `X-Peach/x-pEACH/X-Basket/x-bASKET` | `x-bASKET/plum` |

每行均为四次命中，phase-5 读取器观察到相同的最终 TX 标签/值。`t:none` 和 `t:lowercase` 两种转换均实测一致。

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

上述配对复现命令和精确源码版本见 PR #795 评论 7757841308。本项是本地合成一致性检查，不代表广泛排序兼容性。精确端点 `d8d33795eb8e5fdb228d5fcd3d9a5e32c854ee2d` 上，作者侧 Rust 公共 API 客户端显式链接到全新锁定构建，并与未修改的本地 ModSecurity v3.0.17 C++17 客户端配对比较。48 个事务覆盖八种已接受配置（Basket-only、Peach-only、Basket|Peach、Peach|Basket；`t:none`/`t:lowercase`）以及成对、反转物理输入、唯一、未命中、新事务和转换案例；直接规则事件 message/logdata 关联、phase-3 TX 摘要、phase-5 后续 TX 标签/值读取、命中数及计数读取消息均为 48/48 一致，完整消息序列也是 48/48 一致。与可靠的精确 `8ca5d540dd1ebc49a50ff3388eab764801820fed` 对照相比，TX 在全部 48 个案例中保持不变；原先 20 个直接上下文差异全部改变，最终达到 48/48 一致，其余 28 个保持不变。不得使用已撤回的共享目标归因，也不得据此声称广泛兼容。后续 `fb58ad6df93abacb73d2cc2aad9d731594b04caa` 仅修改永久测试 oracle：区分选择器顺序和物理输入顺序，并使断言与已检入原版夹具一致；未改生产代码或依赖。该提交的焦点回归和完整 workspace 检查见 PR #808。当前 Rust 焦点回归覆盖两种选择器顺序和物理顺序，但未断言全部 48 个配对案例。无关交错组及更广泛排序语义不在结论范围。完整配对源码、配置、输入、原始结果、矩阵、命令/环境来源及端点链接证据保存在报告 `5fb4dcc9-78f6-4bd0-86e7-0c5f0b616d03` 和证据包 `590d4a7f-811d-4315-a37a-3e2b540df083`（SHA-256 `fccb60500e69a9b0c2e1f34ba4b9c69d1bb6e330594d21e81faceeca99569cb3`）。客户端使用 `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` 对照本机核验的 v3.0.17，Rust 公共 API 客户端显式链接至固定构建；此为作者侧证据，非独立审查。

## 集成检出精确复跑（2026-12-16）

在集成检出 `6bd596c20f38cf968fd37d814191c10106fb0e36` 上，从 `verification/t1532-keyed-response/rust-matrix-client.rs` 编译配对 Rust 矩阵客户端：复制到 `crates/modsec/examples/t1532_pair_tmp.rs` 后执行 `cargo build --locked -p modsec --example t1532_pair_tmp`。客户端使用完全相同的 `verification/t1532-keyed-response/native/cases.tsv` 和八个未改 `.conf` 文件。使用 `pkg-config --cflags --libs modsecurity` 新构建仓库内 C++17 `native.cpp`，其运行输出逐字节复现所有已检入 native 输出，运行时报告 ModSecurity v3.0.17。Rust 与原版的确定性规则消息序列在八种配置中均一致（每配置 29 条消息，覆盖 48 个事务）：包括保留的直接名称/值、phase 3 与 phase 5 的 TX 轨迹/标签/值、命中数及 phase-5 计数读取器。相同物理输入分别使用 Basket|Peach 和 Peach|Basket 选择器，并分别测试正向与反向物理顺序。该作者自测仅确认此集成端点上的这些夹具，不推及夹具以外的排序语义，不覆盖 Open A，也不属于独立审查。

### 单独记录的直接保留上下文观测

在精确对照端点 `8ca5d540dd1ebc49a50ff3388eab764801820fed`，Designer agent-3716 的配对公共客户端报告 `cf42615a-0732-40f3-a04e-f3a474634c00` 和原始证据包 `e6f2580b-8fbb-442b-af18-e834652456a8` 覆盖相同八种配置的 48 个事务。其中 phase-3/phase-5 TX 摘要、复制标签/值、命中数和后续计数读取器与原版 48/48 一致；直接保留的候选 message/data 仅 28/48 一致（20/48 不同）。例如 Basket|Peach 正向物理输入时，原版直接上下文为 `X-Peach/pear`，Rust 为 `X-Basket/plum`，但 TX 轨迹和最终标签一致；Peach|Basket 时直接关联相反。这是独立的直接保留 MATCHED_VAR 上下文观测，不是 TX 重放差异。上文较晚的精确集成配对复跑在其自身端点报告直接上下文与 TX 均 48/48 一致。不得混淆不同端点，也不得推断超出实测夹具的行为。
