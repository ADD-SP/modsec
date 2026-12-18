# T2809：顺序宿主附加与 311 个原始 REG 双端执行

这是参与实现者的实测，不是独立审查或验收。实测实现版本为
`0a1c81b1e6cbbc8f566abda5b7425314db16345e`，指派基线为
`44ccd12406e7d321eedbd58e27714ca4a108b81d`。后续证据更新不改变实测 Rust 或适配器代码。发布前边界核对发现显式
`evaluate_logging` 保留未完成标记，使最初的新接口允许过晚附加。已保存永久失败回归，
通过同时检查后续阶段调用计数与完成标记修复（`40fcddf1684ad707acf69047490502cd4be53be0`）；以下最终检查和双端运行
包含此修复，并保留修复前后日志。§2.2 仍未满足；没有自行关闭 Gap。

## 设计与精确范围

新增通用安全接口 `Transaction::attach_request_body`：在请求头之后、任何请求体或
后续阶段之前附加一次完整借用字节切片，区分存在但为空与未提供，支持非 UTF-8。
与 `set_request_body` 不同，它允许请求头已干预或引擎禁用的状态，但不改变模式、
清除干预、解析字节、运行规则或应用限制。执行失败、重复及过晚附加仍报错。
旧设置器和片段辅助接口保留原有约束。仅 REG 宿主路径改用新接口，仍在原阶段边界
附加，不提前暴露输入来掩盖限制。响应附加、状态反馈和四列协议不变。

显式功能清单从 79 个文件扩展到 108 个；有界准入增加普通动作/目标更新、drop、
仅返回宿主数据的跳转、JSON/表单处理器控制、JSON 深度/参数数/非文件体限制、
组件和 webapp 元数据、普通宿主变量、时间变量及字节范围验证。更新仍使用相同动作
和变量白名单；实际传输原始指令，不因 Rust 不支持而改写。这不是通用 SecLang 沙箱。
不准入包括、钩子、文件操作符、持久化、审计路径、远程规则、XML/multipart 处理器、
环境宏、任意资源或网络流量。跳转只返回数据，不访问目标 URL。
未选择和排除记录逐条保留，不静默跳过。

RegObservations/T2812 独立负责断言通道和有效消息分类；其并行改动不在本次实测中。
当前 Rust 有界诊断及缺失的错误/审计呈现仍 held。Modes/T2803 已确认其阶段二策略
变更不与宿主附加冲突。未修改官方源码或插桩。安装的全部 198 个 REG JSON 文件已与
附录 A 固定原始归档逐字节核对。

## 实测结果与保全

- **780 个原始 ID**、输入、元数据、预期、源码摘要、重复头顺序和 HTTP 数字版本词法项
  保持不变。`preservation.py` 可复现核对，并含一个正控制和三个故意损坏控制；选中
  源文件字节也相同。
- **311 个实际双端用例**，保留先前全部 243 个，新增 **68 个原始用例**。精确新增 ID
  及先前十个宿主不完整 ID 在 `preservation.json`；这十个现在均完成五个 Rust 阶段。
  本轮进程、协议、谓词和阶段执行故障均为零。
- 原生原始断言：**309 通过 / 2 held**。后两项是 `actions.json#2/#3` 的 `redirect_url`
  元数据未映射；原生阶段记录仍保存真实跳转字节，已通知 T2812。
- Rust 原始断言：**45 通过 / 51 失败 / 215 held**。
- 显式原始检查：原生 **557 通过 / 9 未到达 / 2 held**；Rust **260 通过 / 11 失败 /
  215 held / 82 未到达**。
- 上游默认检查单列：原生 **962 通过 / 27 未到达**；Rust **833 通过 / 40 失败 /
  116 未到达**。
- **262** 个用例两端均加载并执行完成；干预和最终状态 **260 相同、2 不同**。
  普通消息投影 **213 相同 / 7 不同 / 42 因阻断分类 held**。九个两端拒绝；
  **40** 个原生接受而 Rust 拒绝。相同拒绝不等于拒绝原因已判定等价。
- **469 个原始用例未执行**：388 未选择、45 multipart 限制、23 动作限制、10 规则限制、
  3 资源条件。`residuals.json` 保留每个 ID，并对未选择记录额外分析准入原因：
  169 multipart、81 资源、65 动作、59 规则、37 版本条件、36 操作符、5 变量，以及
  17 个语法可准入但未选择。语法准入不等于独立确认安全性或完成执行。

退出码 **1** 源于真实原始断言失败，不是工具故障。完整原始输出、精确帧、谓词、被测
文本、各端实际结果及未到达分支均在归档中。未改任何原始预期，未豁免内部断言，
不把原生整数返回与 Rust 强类型结果虚构等价。完整日志语义、捕获、集合、缺失消息
元数据以及独立连接/URI 返回仍未比较。时间/ID/调试的不确定值保留原始数据，
不声明整流或时间值相等。这是部分执行，不是兼容性结论。

## 未决根因与永久复现

`verification/gaps/REG-ORIGINAL-SLICE-003.json` 索引每项加载、状态/消息差异及原始
来源。新增独立未决根因包括：ID 更新中的 ARGS 正则排除未作用于 ARGS_NAMES
（原生 200/Rust 403）、更新动作 allow/pass/redirect 未支持、普通绝对跳转、drop、
按消息/标签排除 ARGS。绝对跳转互引 `REDIRECT-HOST-001`，不覆盖原有本地跳转范围。
已有运行时按标签排除目标的 200/403 差异仍未关闭；其他既有根因也保留，不按相似
错误文本合并。

九个安全缩减输入在 `minimized.json`，均另行经两个公开客户端实测；原始帧/输出在
`minimized-evidence.tar.gz`，复现宿主后续附加和新增根因。它们是合成缩减，不计入
原始用例，不是修改官方输入或预期。其通用 HTTP 预期即使与原生结果不同时也真实
计分；复现依据是实际结果，不是合成通过数量。永久回归模块
`request_body_contracts::host_attachment` 覆盖干预后附加、此前保持未提供、精确借用
字节、阶段二使用、存在但为空、重复及过晚错误。旧严格设置器回归仍通过。
`REG-HOST-ATTACHMENT-001` 仅追加作者证据，等待独立复验，不自行关闭。

## 复现与来源

```sh
git checkout 0a1c81b1e6cbbc8f566abda5b7425314db16345e
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --selection verification/modsecurity-regression/local-functional-files.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T2809-rerun
# 预期退出码 1；检查逐端实际结果和断言。
```

缩减复现：把提交的 `minimized.json` 单独放入新临时根目录，以
`--execute-file minimized.json` 替代 `--selection`。保全核对在 PR 证据版本运行
`python3 verification/modsecurity-regression/evidence/T2809/preservation.py`。
需附录 A 离线镜像。清单保留完整 SHA、归档/锁/客户端/源码摘要、原版 `whoAmI`、
动态链接、编译器版本/配置、精确命令和白名单环境变量。原始源码归档摘要：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
证据不含二进制，但含客户端源码和构建命令。归档 SHA-256：

- `paired-evidence.tar.gz`：`ac940713b1166198d296194799d5459c06a7ef1a05bb70419a356d8028928fae`
- `clean-build.tar.gz`：`fd9fc6a2e39e0ec79e8883351ceb75d4d495dc7daa58312ea7d33076ec3f9b35`
- `minimized-evidence.tar.gz`：`e9defd8c771985c4f8090ca0227860d3fea3782728e99c21b2cdbda693699ad6`

## 分别跟踪的检查

`job-0000000000004857` 在实测版本归档检查日志。独立 clean=true 容器
`0ae253ae-74dd-477e-8d16-c16d6d508481` 无预热或共享 sccache，导入精确 Git 版本，
锁定受影响构建通过。首次过大的合并临时检查命令超时，不依赖其不可取得的结果；
归档重跑补齐证据。保留继承 Cargo 设置与工作区缓存。

| 检查 | 命令及结果 |
|---|---|
| 干净锁定构建 | `cargo build -p modsec-reference-regression-replay --locked`：通过 |
| 引擎库 | `cargo test -p modsec --lib --locked`：329 通过 |
| 请求体回归 | `cargo test -p modsec --test request_body_contracts --locked`：58 通过 |
| 宿主客户端 | `cargo test -p modsec-reference-regression-replay --locked`：7 通过 |
| 新 API Rustdoc | `cargo test -p modsec --doc attach_request_body --locked`：目标测试 1 个通过 |
| REG 控制 | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'`：43 通过 |
| 旧适配器 | `python3 -m unittest discover -s verification/reference-regression -p test_rust_batch.py`：57 通过 |
| §2.1 | `cargo run -p modsec --example three_transactions --locked`：GET Continue / POST 403 / GET Continue |
| 格式 | `cargo +nightly fmt --all -- --check`：通过 |
| 全目标 Clippy | `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`：通过 |
| 原生客户端 | 清单中的新 `g++ -std=c++17 -Wall -Wextra -Werror` 构建：通过 |
| 原始执行 | 311 个双端原始用例；真实断言差异导致退出码 1，无工具故障 |

没有重复工作区测试，不声明最终验收或覆盖率百分比。

## §6.2 / §6.4 完整影响清单

没有新增/升级直接、传递、构建或开发依赖，锁文件不变。既有 Rust 及仅验证使用的
原生依赖版本、许可、来源和生命周期契约不变。生产仍不链接 libmodsecurity；仅验证器
使用它。

直接新增生产接口 `modsec::Transaction::attach_request_body` 全为安全 Rust。它调用
既有安全借用/观察操作 `modsec::Request::with_request_body` 和
`modsec::Transaction::observe_host_state`，后者仍捕获观察器展开。没有更改事务字段、
资源布局、所有权表示、析构、并发或 trait 不变量。同样禁用/干预状态中的任意请求体
字节，本已可通过安全的构造时 Request 接口表示；这里只新增附加时机。后续解析器、
操作符、转换 FFI 仍接收相同合法借用切片域及不变资源/契约，不因本接口或准入改变。

新增、修改或间接改变不变量的项目自写 unsafe 函数/方法：无；内部含 unsafe 的安全
入口：无；unsafe impl（含 Send/Sync）：无；受影响 Rust FFI 包装器或安全契约：无。
Rust 客户端调用新安全宿主接口；不变的独立 C++ 客户端调用原版 C++ API，不是 Rust
FFI 包装器。额外执行受有界准入限制，不改变原生源码。未识别需要新增专职 Safety
或第二名 FFI Reviewer 的对象。这是影响范围清单，不是安全证明。
