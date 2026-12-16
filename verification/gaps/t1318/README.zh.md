# T-1318 原版普通 JSON 测量 — 2026-12-15

## 有界配对缩减夹具（作者自测）

上文完整 `common.conf` 在 Rust 加载时仍因 `INBOUND_DATA_ERROR` 失败；原始原版证据与 Rust 加载失败均原样保留。为避免把解析缺口与请求体策略混淆，另有 `minimal-rust.conf`，双方客户端逐字节使用同一物理文件（SHA-256：`369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`）。它保留显式总上限1024、非文件上限16、阶段1 JSON 选择、阶段2快照/计数探针及原有六个普通请求。仅移除两个 Rust 不支持的快照插值：`INBOUND_DATA_ERROR` 与 `ARGS_NAMES`；没有删除请求或预期结果。此文件是额外缩减夹具，不替代完整原始夹具。

从仓库根目录运行：

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/rust.out 2>/tmp/rust.err
sha256sum verification/gaps/t1318/minimal-rust.conf
# 将随附原版证据包恢复至 /tmp/t1318-native/t1318 后：
/tmp/t1318-native/t1318/native "$PWD/verification/gaps/t1318/minimal-rust.conf" "$PWD/verification/gaps/t1318" > /tmp/native.out 2>/tmp/native.err
```

作者捕获输出为 `minimal-rust-rust.{stdout,stderr}` 和 `minimal-rust-native.{stdout,stderr}`。两端读取同一仓库物理文件；原版使用证据包中的公开 C++ 客户端，构建与库来源见原版包。Rust 对六例阶段1至5均报告 Continue，宿主结果 `rejected=false`。其后阶段字段在 below/equal/fresh 中分别为 fig/pear/pear/fig，over 与 plain 中缺失；over 设置 `inbound_error=true`、`inspected=0)、body_args=None；plain-over 为 `inbound_error=false`、`inspected=17`。原版阶段2日志显示相同字段可见性，保留 query plum；组合大小18/19/19/5/18；below/equal/fresh 错误为0，over 为1且 processor-error 存在但为空，plain-over 无请求体错误。原版所有宿主调用返回1、无干预、状态200。Rust 客户端显示继续且不拒绝，但不提供原版式逐次宿主调用返回/干预信息。

因此，在此有界矩阵内，普通 JSON 字段抑制及不拒绝行为一致。此结果不关闭完整共享夹具加载缺口：原始配置中的 `INBOUND_DATA_ERROR` 尚不支持，配对运行也未测上述两项被删快照插值。不得据此外推默认值、其他处理器、总上限触发或参数准入。

## 范围与来源
参与设计者 agent-3190；仅测原版，不是独立复验，也不是 Rust 对照。没有修改仓库、引擎或原版库，没有插桩、网络流量或安全测试。所有输入都是有效的离线合成果实 JSON，使用公开 C++ API，不建议生产链接原版库。

任务上下文检出为 0de2b4d3d8b0eecb1184a6a0af50513725fe5749，仅记录上下文，未测此版本 Rust。作者 agent-3185 应将本材料、自己的 Rust 客户端与原始结果、实际测试 SHA 一起保存到 verification/gaps，之后才能宣称成对证据。

使用 /usr/local 的公开 ModSecurity v3.0.17。压缩包 SHA256 为 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50；whoAmI 与 pkg-config 都报告 3.0.17。安装库与源码构建库的 SHA256 均为 e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0。压缩包中的 1453 个 C/C++ 源码及头文件与本地源码全部相同，无缺失，见 source-identity.txt。没有修改原版源码或库。environment.txt 保存 Debian13、编译器、动态库、启用组件及相关环境变量。链接包括 YAJL 与 libxml2，但没有测 XML。

## 共同物理规则与输入
双方必须读取 common.conf 原文件，不要重新拼装规则。其 SHA256：
a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7

文件显式启用请求体访问，设置总上限1024、非文件上限16、Reject；仅在 Content-Type 为 application/json 时于阶段1选择 JSON。响应体访问和审计显式关闭。阶段1至5配置值与计数观察规则，但响应体访问关闭时，阶段4观察规则并不执行，不能算覆盖。

所有事务调用 processURI("/fruit?q=plum", "POST", "1.1")，参数依次为 URI、方法、版本。Content-Length 是准确字节数，正文无换行：
1. below.json：{"fruit":"fig"}，15字节，application/json。
2. equal.json：{"fruit":"pear"}，16字节，application/json。
3. over.json：{"fruit":"peach"}，17字节，application/json。
4. fresh_equal：新事务重用规则，再用 equal.json。
5. plain_over：新事务用 over.json，text/plain，不选择 JSON。
6. fresh_below：新事务再用 below.json。

保留 native.cpp 与编译好的 native。客户端调用连接、URI、添加请求头、请求头处理、追加正文、正文处理、响应头（状态200）、响应体及日志；每次之后调用 intervention 并释放返回字符串。通过 modsecurity/rule_message.h 读取公开 tx.m_rulesMessages 中的 m_rule.m_ruleId、阶段、m_message、m_data，无私有访问或插桩。

## 实际观测
共同规则加载36条，解析错误为空。每例10个公开调用均返回1；所有 intervention 查询为 false、status200、disruptive0、pause0、URL和log为空。即使显式 Reject，本例超过非文件上限也没有自动拒绝宿主。

阶段2、3、5：

| 输入 | ARGS:json.fruit | &ARGS | &ARGS_POST | REQBODY_ERROR | REQBODY_PROCESSOR_ERROR | INBOUND_DATA_ERROR | ARGS_COMBINED_SIZE |
|---|---|---:|---:|---|---|---|---:|
| below/fresh_below | fig | 2 | 0 | 0 | 0 | 0 | 18 |
| equal/fresh_equal | pear | 2 | 0 | 0 | 0 | 0 | 19 |
| over | 不存在 | 1 | 0 | 1 | 存在但为空 | 1 | 5 |
| plain_over | 不存在 | 1 | 0 | 0 | 0 | 0 | 5 |

&REQBODY_ERROR 与 &REQBODY_PROCESSOR_ERROR 均为1，包括 over 的存在空值。&ARGS:json.fruit 区分不存在0与已解析1。选择 JSON 时 REQBODY_PROCESSOR=JSON；plain 时存在但为空，所有例中 &REQBODY_PROCESSOR=1。查询 ARGS:q=plum 保留。原版 JSON 字段带 json. 前缀，放在 ARGS，不在 ARGS_POST。本例 ARGS_NAMES 宏仅给出首项q，不是完整名称枚举。

over 的 REQBODY_ERROR_MSG 原文：
Request body excluding files is bigger than the maximum expected.
REQBODY_PROCESSOR_ERROR_MSG 为空；其他例的两种错误消息均为空。

阶段1尚未处理正文：适用例已经选 JSON，但没有正文果实字段；查询计数1、combined5；error、processor_error、inbound_error 宏为空，原始计数保留是否存在的区别。阶段3、5确认后续可见性；没有观察到阶段4规则。新事务以及新进程重复均恢复正确状态。共同规则两次 stdout 字节一致；stderr 原文保留，没有规范化事务 ID 等信息。

## 区分非文件与总上限、缩减材料
nofiles32-control.conf 只将非文件上限16改为32，总上限仍为1024。同样17字节 peach 即可解析，&ARGS2、combined20、error0、processor_error0、inbound_error0。因此此范围内可归因于显式非文件设置，不是未触及的总上限；没有测总上限实际触发时的行为。

minimal.conf 保留设置、阶段1选择器和阶段2观察，复现相同阶段2结果。它是缩减见证，不宣称全局最小。完整 common.conf、原始输入和输出均保存。

exploratory/ 保留初次误用 ARGS:fruit（无 json. 前缀）的规则与结果，正式 common.conf 已改为 ARGS:json.fruit。还保留初次缩减遗漏阶段1选择器的材料（不能作为已选择 JSON 的证据），及检查脚本误认为阶段4执行导致的失败。这些是测量与检查开发记录，不是引擎失败。environment.txt 也明确纠正了初次压缩包根目录拼写错误产生的空流摘要。

## 在干净隔离环境复现
在参照镜像将材料恢复到 /tmp/t1318，不修改仓库或原版库：
    cd /tmp/t1318
    sha256sum -c SHA256SUMS
    ./reproduce.sh
    cat reproduced/assertions.stdout

脚本用下列参数编译公开客户端：
    g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
分别调用：
    ./native /tmp/t1318/common.conf /tmp/t1318
    ./native /tmp/t1318/nofiles32-control.conf /tmp/t1318
    ./native /tmp/t1318/minimal.conf /tmp/t1318
脚本解析绝对规则及输入路径，将新输出放到 reproduced/，不覆盖存档原文。build.stdout/build.stderr、native.*、repeat.*、nofiles32.*、minimal.*、assertions.* 都是实际捕获输出。

检查分别记录：C++ 编译通过（-Wall -Wextra -Werror）；共同规则运行通过；重复运行通过且 stdout 相同；nofiles32 控制通过；缩减规则通过；check.py 对6例、每例10次公开调用及语义断言通过。本人未执行 Rust 构建、测试、Clippy、格式化，作者须另附实际版本结果。后续失败不推翻先前有效步骤，仅重跑受影响或未确认步骤。

## 来源、许可、公告检查与限制
使用本地发布压缩包及安装库，原版 LICENSE 为 Apache-2.0。已阅读本地 CHANGES、SECURITY.md，作为有界的已发布版本/公告来源检查，environment.txt 有历史 CVE 修复条目摘录。未使用或测试任何公告中的触发输入，未新增依赖。没有在线刷新公告数据库，不宣称当前不存在已知漏洞。cargo audit/deny 是可选工具，本原版测量没有适用的 Rust 依赖变更。

范围仅为上述6个有效微小普通事务、非文件上限32的控制、缩减阶段2见证和新进程重复。不推论省略默认值、XML、multipart、表单解析、无效正文、触及总上限、参数个数上限、DetectOnly、ProcessPartial、其他长度或独立兼容性验收。联合参数计数只是观测，不能替代 #678 的参数准入测试。本材料只有原版一半，不能据此断言 Rust 有或无差异。

## Rust 配对客户端尝试及局限

Rust 客户端位于 `../../../../crates/modsec/examples/t1318_json_cap.rs`，通过参数读取规则文件。仓库内 common 夹具与原生 artifact 的字节完全一致（上文 common.conf SHA-256）。从仓库根目录运行：

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/common.conf
```

在作者检出 `0de2b4d3d8b0eecb1184a6a0af50513725fe5749`，首次加载在第 12 行因 `unsupported count target` 停止。Rust 侧随后扩展了 `&REQBODY_ERROR`、`&REQBODY_PROCESSOR` 和 `&REQBODY_PROCESSOR_ERROR` 计数目标识别，并添加定向回归；再次加载后继续到共享阶段快照宏，但以 `invalid macro INBOUND_DATA_ERROR` 失败，未运行 Rust 事务用例。最新尝试的原始记录为 `rust-attempt.stdout` 和 `rust-attempt.stderr`。因此这里仅有原生结果，不构成配对兼容性结论。尤其不能声称该夹具下 Rust phase-2/后续字段、Rust 宿主决策或 Rust 错误行为已经观察。应保留此解析器/宏局限，不得修改共享文件或声称两端使用了相同规则。

Rust 客户端本身可以编译，但尚未对该夹具执行六个事务。保留的已有 Rust 事务回归为 `request_fields::explicit_json_processor_obeys_no_files_limit_and_is_transaction_local`。原生比较仅限 v3.0.17、上述显式设置及普通合成 JSON；不覆盖省略/默认设置、XML、多部分/文件、表单或其他媒体类型。

## 有界缩减夹具配对（作者侧）

完整 `common.conf` 仍因 Rust 不支持 `INBOUND_DATA_ERROR` 而无法加载；原始原版证据与失败记录仍保留。另有缩减 `minimal-rust.conf`，双方都直接读取同一物理文件，SHA-256 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`。保留显式 total1024/no-files16、阶段1 JSON 选择器、阶段2快照/计数探针及全部六个普通请求。仅从快照删除三个不支持插值：`INBOUND_DATA_ERROR`、`ARGS_NAMES`、`REQBODY_PROCESSOR_ERROR_MSG`，未删请求或预期结果。最后一项因原版仅有限范围观察到空值，而 Rust 尚不支持该宏，故不作无条件空值投影。

从仓库根目录运行 `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf`，原版用随附 v3.0.17 公共 C++ 客户端运行同一文件。双方均观察到低于/等于上限的 JSON 字段可见、超一字节字段不可见、查询标签保留及新事务状态重置；Rust 超限继续且不拒绝。原版公开宿主调用返回1且无干预/status200。实际原始输出为 `minimal-rust-rust.{stdout,stderr}` 与 `minimal-rust-native.{stdout,stderr}`。具体错误变量及字段值仅限报告表述的范围。不能据此关闭完整夹具缺口，也不推论默认值、其他处理器、总上限触发或参数准入。

## 作者侧 Rust 检查

在 Rust 检查点 `cbdef071`（完整 SHA `cbdef071920e29a0b1bca1a826140b9d9d954bcc`）分别执行：`cargo test --workspace --locked` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过；全新目标目录下 `CARGO_TARGET_DIR=/tmp/t1318-clean-final RUSTFLAGS='-D warnings' cargo build --workspace --locked` 通过。定向测试 `request_fields::explicit_json_processor_obeys_no_files_limit_and_is_transaction_local` 与新增的 `request_body_marker_collection_counts_compile_and_match` 在此版本通过（后一项在 workspace 测试前单独运行）。上述客户端调用是独立的兼容性观察失败：Engine.load 返回记录的 unsupported macro；这不是测试套件失败。未新增依赖、FFI 或 unsafe 变更。

在上述记录提交之后，Rust 检查点 `90c86897771bb398662a2ab5d8f9ea9793c88620` 新增定向宿主决策回归：total=100、no-files=13、选定 JSON 正文 14 字节时，phase 2 继续；超限决策 `inbound_data_error=true` 且 `rejected=false`；JSON 字段不可见，JSON 标签规则不匹配。该检查点执行的 `cargo test --workspace --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings` 和 `cargo +nightly fmt --all -- --check` 均通过。此前的 clean warnings build 仍适用，因为本增量只改集成测试。

## 对审查意见 #6361876147 的增量处理

已删除 `%{REQBODY_PROCESSOR_ERROR_MSG}` 的推测性无条件空值投影：Rust 宏展开器并未支持此宏，不能依据一次有限原版观测而静默返回空字符串。因此，配对缩减夹具省略此快照插值但保留全部请求；双方客户端已使用完全相同的物理 `minimal-rust.conf` 重新运行。新捕获输出替代先前的缩减配对输出，上方夹具 SHA 为准。六个案例中 Rust 阶段1至5均返回 `Continue`；原版输出保留宿主返回值和干预记录。完整原始夹具仍保留，Rust 加载仍因 `INBOUND_DATA_ERROR` 失败；这不构成完整文件配对。不对 Rust 的处理器错误消息行为作出结论。

增量源代码版本的 Rust 配对客户端命令为 `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf`；从缩减证据规则中移除此不支持宏后，命令成功。提交前的针对性测试 `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` 通过。上文记录的前一版本干净锁定构建、工作区测试、Clippy 和 nightly 格式结果不能证明增量版本通过；须在新检查点重跑适用检查。

在源代码检查点 `3791c6108cb8735ab3c1bc8d1a2a28570f6e430f`（下列测试使用相同源代码树，文档更新除外）分别验证：定向 JSON 回归 `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` 通过；`cargo test --workspace --locked` 通过（250项单元测试及工作区集成测试、文档测试）；干净目标目录 `CARGO_TARGET_DIR=/tmp/t1318-clean-followup RUSTFLAGS='-D warnings' cargo build --workspace --locked` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过；`git diff --check` 通过。简化 Rust 客户端和原版客户端对该确切夹具的运行均退出0，原始 stdout/stderr 已入库。完整夹具 Rust 加载局限如前所述。未修改依赖、FFI 或 `unsafe`。

## Processor 消息回读补充（T-1367）

在指定主工作区中，单独命名的增强夹具 `processor-readback.conf` 含 phase 1（1318101）和 phase 5（1318105）观测；原始 `minimal-rust.conf` 保持不变。Rust 夹具客户端现在分别输出每条 `RuleMessage.message` 与 `.logdata`。未修改的 C++17 公共 API 客户端与 Rust 客户端均对 `processor-readback.conf` 运行六笔事务，SHA-256：`869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`。原始配对结果为 `processor-readback-{native,rust}.{stdout,stderr}`。C++ 源码未修改；原生库为未修改的 ModSecurity 3.0.17，`/usr/local/lib/libmodsecurity.so` SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`，pkg-config 版本为 3.0.17。

从仓库根目录执行：`cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/processor-readback.conf > /tmp/t1367-rust.stdout 2>/tmp/t1367-rust.stderr`；`g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native`；`/tmp/t1367-native verification/gaps/t1318/processor-readback.conf verification/gaps/t1318 > /tmp/t1367-native.stdout 2>/tmp/t1367-native.stderr`。三条命令成功。输入为原六个有效控制（15/16/17 字节 fig/pear/peach JSON、fresh equal/below、text/plain），POST `/fruit?q=plum`，先 Content-Type 后精确 Content-Length；每笔事务独立。Native 原始宿主调用/干预及保留的 message data 均已记录，Rust 分别记录 phase 结果、message 和 logdata。

处理器错误变量的关键差异现已一致：JSON below/equal/fresh 输出字面量 `0`，超限输出空值（unset），纯文本输出 `0`；phase 1（body 处理前）为空，phase 5 显示后续结果（超限仍为空）。Native `data` 中亦观察到同样区别。Rust 原先将超限后的零字节 inspected 前缀当 JSON 解析，错误地输出 `1`；现在 body-limit 错误跳过 JSON 解析，不再伪造处理器错误。修复后 `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local --locked -- --exact` 通过。仅针对处理器变量；REQBODY_ERROR 等其他 snapshot 字段有独立行为，本报告不声称它们一致。结果仅限这六个本地合成案例，不代表全面兼容；未覆盖 XML、multipart、其他限制/默认值或 corpus。完整原始 fixture 仍因不支持 `INBOUND_DATA_ERROR` 宏而无法配对；本小型配对 fixture 不代表完整原始配置。无依赖、FFI 或 unsafe 变更。


## 原始夹具来源更正与控制重跑

规范文件 `minimal-rust.conf` 已从公开提交 `7888255c353b237a6532f15b1fd715ad35e069ce` 按字节恢复，SHA-256 为 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`。其中有 phase-2 snapshot 1318102 和原始控制，但没有 phase-1/phase-5 规则。增强夹具另命名为 `processor-readback.conf`（SHA-256 `869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`），只有它能作为专门 1318101/1318105 观测的依据。此前关于这两个阶段专门观测的文字均指增强夹具，而非规范原始文件。

从仓库根目录用恢复后的规范夹具重跑两客户端：`cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/t1367-original-rust.stdout 2>/tmp/t1367-original-rust.stderr`；`g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-original-native`；`/tmp/t1367-original-native verification/gaps/t1318/minimal-rust.conf verification/gaps/t1318 > /tmp/t1367-original-native.stdout 2>/tmp/t1367-original-native.stderr`。各命令均退出 0。原始输出保留为 `original-{rust,native}.{stdout,stderr}`。它们确认原有六笔事务/控制仍可执行并包含 phase-2 snapshot 1318102，后续阶段亦执行（Rust phase5 为 Continue）；但原始夹具没有 1318105 logdata 探针，不能声称其验证了 phase-5 展开。输入仍为有效合成 15/16/17 字节 JSON、fresh equal/below 和 text/plain；POST `/fruit?q=plum`，先 Content-Type 再精确 Content-Length。增强夹具的 phase-1 空值及 phase-5 显示/未设置观测仍独立留存。无外部副作用、corpus 或二进制保留。

规范原始夹具重跑输出 SHA-256：original-rust.stdout `b876fbbd832668fb62d15bfe811f4bfbcb5068585abe59807c0ac9294c3e5929`；original-rust.stderr `944f58000836e6c48493376303f1768a7a82e768330ae592d2e5fc679d2892f8`；original-native.stdout `693b876a773b88aa638046b4e602adf8be9be0b3f74b41bd7e0162453ccb1279`；original-native.stderr `334657498c312bdf8d52862170bcd769659952c71a082f72d982423a6fd11161`。

## T-1347 `INBOUND_DATA_ERROR` 定向后续

原始夹具仍以原字节保存在 `common.conf`（SHA-256 `a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7`）。另建独立四规则物理文件 `inbound-error-common.conf`（SHA-256 `20c6345f861b8559e6da24e8d21e8403233ca9b479e9eed62e8505756e13df4b`），声明 no-files 上限16、总上限1024、`Reject`、阶段1 JSON 选择、查询 `q=plum`，并在阶段1/2/5使用带分隔符的 `msg`/`logdata`。确切输入为低于上限的 `fig`（15字节，SHA-256 `afb9eb78780e64cbd4ea2e749f19c9d2214ac801ced77d3adbb4bd8a514c843f`）、等于上限的 `pear`（16字节，`0ba9588f485425dfc68c5c789e123859eb03da842ffd199e3e9d3c5c07fe614b`）和超限的 `apricot`（19字节，`d54088d0e4b7960e2f3e223cda327f51388300e7dc48148d60c3e21fb9069139`）。另有未选中的 `text/plain` 对照及新事务复用。

agent-3257 对未经修改的 v3.0.17 公共实现所测结果保存在 `inbound-error-native.cpp` 和 `inbound-error-native.stdout`（SHA-256 分别为 `51d174cc0b10bc2f97238d0a55d055ca94958df7ee6eb2b66eb1aa8ed90477a8` 和 `f3d0a6aac618ecd991e6186f858e3124d8cf052e597c120999b21a89e5cdd28d`）。原版阶段1为 `I<>`；阶段2/5中低于或等于上限、以及未选中文本为 `I<0>`，超限选中 JSON 为 `I<1>`。仅超限并不触发宿主干预（状态200、无干预）。独立的显式 deny 规则回归单独验证宿主干预。

Rust 命令：`cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/inbound-error-common.conf`；原始输出为 `inbound-error-rust.stdout`、`.stderr`。现在宏在请求体检查前扩展为空，检查后扩展为字面 `0` 或 `1`，并保留到阶段5；新事务状态重置。永久回归命令 `cargo test -p modsec --test inbound_data_error_macro --locked` 检查精确分隔文本、数值标记、正常/超限/控制组、新事务和独立显式宿主拒绝。此结果不代表所有相邻字段均一致：Rust 阶段5的 query/fruit logdata 与原版不同，另列为后续差异。重跑保留的原始夹具时，Rust 已越过 `INBOUND_DATA_ERROR`，但在下一个不支持的插值 `REQBODY_PROCESSOR_ERROR_MSG` 处加载失败；准确 stderr 为 `original-recheck-rust.stderr`。原始文件未缩减或替换。未使用 FFI、unsafe、hooks 或外部流量。

此外，Rust 阶段2/5 logdata 中 fruit 值与原版不同，且 Rust 阶段5消息的 query 扩展也不同；这些相邻差异独立登记，不混入本宏修复。

原版复现环境及命令：`/usr/local` 公共 ModSecurity v3.0.17；环境变量 `PKG_CONFIG_PATH=/usr/local/lib/pkgconfig LD_LIBRARY_PATH=/usr/local/lib`；编译 `g++ -std=c++17 -Wall -Wextra verification/gaps/t1318/inbound-error-native.cpp $(pkg-config --cflags --libs modsecurity) -o native`；运行 `./native verification/gaps/t1318/inbound-error-common.conf verification/gaps/t1318/inbound-error-inputs`。入库 stdout 的 SHA-256 为 `f3d0a6aac618ecd991e6186f858e3124d8cf052e597c120999b21a89e5cdd28d`；使用相同文件在本地独立执行后逐字节复现。Rust stdout SHA-256 为 `462138f7ad45dcdc38844c8900045c5f80f201d46c94ab0ae038bd0171614348`，Rust stderr 为空。原版 stderr 单独保存在 `inbound-error-native.stderr`，其中包含未设置 server-log callback 的库日志消息。

作者在源代码 SHA `b930ae6c139da25c3223e07523ddc74bbc4968b3` 的验证结果：`cargo test -p modsec --test inbound_data_error_macro --locked` 通过（2项）；`cargo test -p modsec --test request_fields --locked explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` 通过（1项；曾有一次把 `--locked` 放在 `--` 后，测试 harness 拒绝参数，调整后重跑通过）；`cargo test --workspace --locked` 通过（250项单元测试、所有集成目标及42项 doctest，含 compile-fail）；干净目标 `CARGO_TARGET_DIR=/tmp/t1347-clean-target RUSTFLAGS='-D warnings' cargo build --workspace --locked` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo +nightly fmt --all -- --check` 通过；`git diff --check` 通过。原始夹具用同一示例命令、输入 `verification/gaps/t1318/common.conf` 重查，在前述后续宏处退出1。原版重新编译运行与存档 stdout SHA 一致。未修改依赖。

## 独立处理器诊断后续实测（T-1369）

后续有界原版观察已澄清 JSON 错误变量的行为；不推翻此前请求体上限矩阵，也不表示其他共享夹具宏已受支持。完整可复现材料保存在 `native-processor-error/`：C++ 客户端及脚本、两份规则文件、四种合成请求体、selected/unselected JSON 的全部原始 stdout/stderr、环境/源码摘录及中英文报告。请从仓库根目录运行 `sh verification/gaps/t1318/native-processor-error/reproduce.sh`（需安装原版 v3.0.17 开发库及 pkg-config）。仅使用离线 `POST /fruit`，请求头依次为 Content-Type、Content-Length，阶段1、2、5。

原版客户端先完整加载未改动的 5779 字节 `common.conf`（36 条规则），仅加载不执行；SHA-256 为 `a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7`。隔离的普通插值文件也成功加载。显式 JSON 的全新事务证明，普通不完整 JSON 会实际保留 `REQBODY_PROCESSOR_ERROR_MSG`：`JSON parsing error: parse error: premature EOF\n`；该值与 `REQBODY_ERROR_MSG` 均插入保留消息/logdata。有效及空 JSON 的消息标量为空，处理器/请求体错误状态为0。有效 JSON 超过无文件限额时，处理器消息为空，`REQBODY_ERROR_MSG` 为不同的策略诊断，处理器错误为空、请求体错误为1。未选择处理器的对照为空/零。原版源码摘录表明解析错误会设置两条消息；成功 JSON 只设置零状态；无文件限额策略则跳过 JSON 解析。因此空输出不能证明应无条件合成诊断状态。

Rust 保留独立可选的处理器消息，仅在已支持 JSON 解析器错误路径填充；不会别名为策略错误，也未恢复先前无条件空快捷行为。对于已实测的意外 EOF 解析错误类别，Rust 将其解析器通用 EOF 消息转换为实测的原版 `parse error: premature EOF`；永久回归逐字断言两条保留的展开变量，含末尾换行。其他 JSON 解析错误措辞尚未测量。存在但长度为零的请求体现按空 JSON 文档处理（原版状态为0），而不是解析失败。`json_argument_limit::processor_error_message_is_distinct_from_body_policy_diagnostic` 覆盖畸形、有效、空及无文件策略请求体，并分别检查两类插值与处理器/请求体状态。原始 Rust `common.conf` 加载成功（另有仅加载回归）；随后客户端在阶段执行中遇到 `InvalidMacro("ARGS_NAMES")`，这是仍待解决的运行时 Gap。原版文件结果及本次有界变量观察属于参与设计的实测，不是独立验收复验。

## 保留文本中的 `ARGS_NAMES` 后续工作（T-1381）

区分性缩减测试见 `crates/modsec/tests/args_names_text_macro.rs`：新建普通事务，查询串 `?z=last&a=first&z=again`，阶段 1/2/5，检查保留的 `message` 与 `logdata`，并包含无参数控制。在本地未修改 v3.0.17 C++17 上，使用现有公开客户端和同一物理 `common.conf` 得到 `LOAD 36 errors=""`；阶段 1/2/3/5 均保留 `first_name=q`（`q=plum`），所有调用完成且无干预。原 Rust 尝试记录了该完整文件加载时的 `InvalidMacro("ARGS_NAMES")`。本实现仅通过请求变量解析器处理文本中的裸 `%{ARGS_NAMES}`，投影第一个可用名称；无名称时为空。不改变 `&ARGS_NAMES`、选择器行为、JSON/form 解析或其他处理器宏。缩减测试覆盖 Rust 阶段 1/2/5；原始完整物理文件的 Rust 事务对照、form 与 JSON 交叉检查及独立一致性验证尚未完成。原生完整文件运行输出位于 `/tmp/t1318-native.out`（标准输出）；标准错误为缺少日志回调的常规警告。未发送外部流量，也未将原生库链接到生产代码。

## T-1381 保留式 `ARGS_NAMES` 成对探测

原始 `common.conf` 仍是失败复现：Rust 加载记录为 `InvalidMacro("ARGS_NAMES")`。另建普通的三规则物理文件 `args-names-common.conf`，避免无关的不支持宏，并在 phase 1、2、5 的 `msg` 与 `logdata` 中保留裸 `%{ARGS_NAMES}`；不使用 `&ARGS_NAMES`。此缩减探测仅隔离普通查询参数，不表示原始处理器/请求体限制配置已整体加载成功。

两端读取同一物理文件。本机未修改的 `/usr/local` ModSecurity v3.0.17 报告 `VERSION ModSecurity v3.0.17 (Linux)` 及 `LOAD 3 errors=""`；Rust `Engine.load` 成功。原生 C++17 客户端为 `native.cpp`，以 `g++ -std=c++17 -Wall -Wextra` 和 `pkg-config modsecurity` 构建，运行命令为 `native args-names-common.conf verification/gaps/t1318`。Rust 命令为 `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/args-names-common.conf`。两端使用新事务、POST `/fruit?q=plum`，以及相同顺序的 JSON、重复新事务和未选中的文本请求体用例。原生端执行连接、URI、请求头、请求体和响应调用；Rust 执行请求 phase 1/2/5 与响应阶段，配置关闭响应体访问。六个用例中，两端 phase 1/2/5 保留的 `message="names=q"` 和 `data="names=q"` 均一致。原生各阶段无干预，Rust 均继续执行。原始输出保存在 `args-names-native.stdout`、`args-names-native.stderr`、`args-names-rust.stdout` 和 `args-names-rust.stderr`。

专用 Rust 测试 `args_names_text_macro.rs` 另用有序标签 `z=last&a=first&z=again`，核验 phase 1/2/5 的保留消息与日志数据，并检查无参数请求展开为空。它证明选取首个名称而非枚举；不声称覆盖无请求体表单、JSON 字段名、畸形输入、响应变量或其他宏行为。所选含请求体用例是普通 JSON 与未选中文本控制；该无选择器规则配置下它们不增加参数名。原生对完整原配置的旧运行仅证明其加载成功且 `first_name=q`；Rust 加载失败保存在 `original-recheck-rust.stderr`。这是该宏的有限修复，不涉及 #740 处理器变量。
# T-1381：保留 ARGS_NAMES 的分阶段原版对照

原始较大 `common.conf` 仍是 Rust 加载失败复现：`original-recheck-rust.stderr` 记录 `InvalidMacro("ARGS_NAMES")`。较小的普通配置 `args-names-common.conf` 仅在 `msg` 和 `logdata` 中使用裸文本 `%{ARGS_NAMES}`，不使用 `&ARGS_NAMES`。其 SHA-256 为 `55266d9494301f5b18bddf2f3c1651a645375e0cfd03366b75aaabbc995bd8a5`。

未修改的本机 ModSecurity v3.0.17 通过 C++17 客户端 `args-names-matrix-native.cpp` 对同一物理配置执行九个全新普通 POST 事务。复现命令：`g++ -std=c++17 -Wall -Wextra -Werror $(pkg-config --cflags modsecurity) verification/gaps/t1318/args-names-matrix-native.cpp $(pkg-config --libs modsecurity) -o /tmp/t1381-native && /tmp/t1381-native "$PWD/verification/gaps/t1318/args-names-common.conf"`。环境：g++ 14.2.0，ModSecurity pkg-config 版本 3.0.17，flags 为 `-I/usr/local/include -lmodsecurity`。矩阵包括无查询、一个/多个/重排/重复查询标签、有序重复标签、空表单对照、仅表单 `apple=1&melon=2`，以及查询加表单。客户端只运行 URI、请求头及阶段 1/2/5（无 connection 或 response 阶段），并在各阶段读取真实保留的原生 `m_message` 和 `m_data`。全部阶段调用返回 1，均无干预。原始输出为 `args-names-matrix-native.stdout`，SHA-256：`e3e39a21052c3bab0be044c030eb366bbc5187b7188c523f3db5d040490420c1`，本次复现逐字节一致。观测到查询选择第一个查询名称；仅表单在阶段 1 为空、阶段 2/5 为 `apple`；查询加表单各阶段均为 `pear`。

永久 Rust 测试 `crates/modsec/tests/args_names_text_macro.rs` 使用相同配置文件覆盖仅表单、空表单、查询加表单，并核对阶段 1/2/5 保留的 message/logdata；同时覆盖查询顺序及有序重复标签。命令：`cargo test -p modsec --test args_names_text_macro --locked`。该测试不是独立一致性审查。范围仅限上述合成普通请求和裸文本宏，不声称枚举语义、JSON 标签、畸形表单、响应变量、其他内容类型、selector 变更或 #740 processor variable 行为。缩减配置不代表原始 `common.conf` 已可加载，也不解决其他宏。

当前 Rust 修订上再次运行 `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/common.conf`，因另一项不支持的 `REQBODY_PROCESSOR_ERROR_MSG` 宏而以 1 退出。历史原始尝试记录的 `InvalidMacro("ARGS_NAMES")` 仍保存在 `original-recheck-rust.stderr`；当前完整配置运行不能证明该文件已完全成功加载，也不能将当前错误归因于 `ARGS_NAMES`。本项仅修复并验证三规则缩减配置的行为。

## 刷新主线后的组合运行复测（T-1369 后续）

此前 `ARGS_NAMES` 运行时阻塞描述的是较早的 Rust 修订。集成公开主线 `f293e37c41e758f8fb55fd06ff363c6b05bf458a`（其中包含另一项独立的 `ARGS_NAMES` 实现）后，未改动的 5,779 字节 `common.conf` 已分别在 Rust 示例和本机未修改的 v3.0.17 客户端上重放。两端均成功加载（原版输出 `LOAD 36 errors=""`；Rust 命令退出码为 0），并运行六个普通用例的配置阶段。完整输出保存在 `refreshed-main-rust.{stdout,stderr}` 和 `refreshed-main-native.{stdout,stderr}`。此结果更新了“当前分支必然在 `InvalidMacro("ARGS_NAMES")` 停止”的旧描述；不代表该夹具运行时已完全兼容。此前有界处理器诊断证据及准确的原版控制用例仍保存在 `native-processor-error/`。

从仓库根目录复现：

```sh
cargo run -q -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/common.conf > /tmp/rust.out 2>/tmp/rust.err
g++ -std=c++17 -Wall -Wextra -Werror $(pkg-config --cflags modsecurity) verification/gaps/t1318/native.cpp $(pkg-config --libs modsecurity) -o /tmp/t1318-native
/tmp/t1318-native verification/gaps/t1318/common.conf verification/gaps/t1318 > /tmp/native.out 2>/tmp/native.err
```

实测环境：`pkg-config --modversion modsecurity` 为 `3.0.17`；`rustc 1.100.1`；`cargo 1.100.1`。夹具 SHA-256：`a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7`。仅使用离线合成请求。本次复测确认组合加载及阶段可达，不覆盖相邻工作负责的请求体状态或已解析参数语义。

### 明确的空标量状态（设计者证据及 Rust 回归）

保留的原版证据也将状态与渲染输出区分开：八个控制用例中，公开 anchored-variable evaluator 从事务创建/阶段1开始都会返回恰好一个 `REQBODY_PROCESSOR_ERROR_MSG` 值，包括 `""`（数量为1），并非缺少值。有效/空/未选处理器输入在阶段2/5也相同；只有实测的解析器失败才改为非空诊断，无文件策略路径仍为空。`src/anchored_variable.cc`、`src/transaction.cc` 摘录和标量原始数量保存在设计者纯文本证据制品（ID `6cd92b33-decc-4323-a8a6-88780067cabb`，SHA-256 `d28bc3b55f12e20c80b57c9bfbb5aaae08e4256dc4ff3dda7ec054d72d2cb880`）及仓库原版报告/原始文件中。Rust 现在从事务创建时以 `Some("")` 表示该标量，仅在已测解析器诊断时覆盖；解析器状态确实缺失时，resolver 不会替换为空值。测试分别检查阶段1/请求体处理前后以及阶段1插值的区别。
