# T2812：公开 REG 观测与原始谓词评分

作者证据，不是独立复验或套件完成。实测版本
`ecbd8b44d26566776b55888f0f7502838fcf9522`，基线
`44ccd12406e7d321eedbd58e27714ca4a108b81d`。后续
`549ce19d05e6b8d6446f4a45976e525c8e29ec00` 仅增加永久双端控制测试；生产源码不变。

## 设计与上游契约

阅读未修改的 `test/regression/regression.cc`、`common/custom_debug_log.*`、
`src/rule_message.cc`、`src/transaction.cc` 和公开头文件。上游依次检查原始调试
PCRE、状态、服务日志 PCRE、非空审计 PCRE，解析拒绝走独立分支。逐项保留断言，
不因短路丢弃后续实测。空审计是无操作。

Rust 公开调试流真实但有界。现在对其实际字节执行不变的原始谓词，保存预期、
被测文本与结果，标记 `subject_contract=public_bounded_debug`、
`compatibility_claim=false`。之前执行过但被 HELD 掩盖的结果现在计分。原始诊断
缺失表示该谓词失败，不编造原生日志，不自动认定纯内部缺陷，也不代表全面日志
兼容性结论。不从预期生成生产日志。

原生调试继续使用公开 CustomDebugLog 方法，服务错误流继续来自已有回调与干预
消息，按用例保留原始关联。只有确认实际审计路径为空才记录空审计流，与未修改
上游 `getAuditLogContent("")` 一致。仍不准入审计路径，此观测不读写文件。
Rust 没有对应的完整服务渲染或审计字节流，非空断言仍 HELD，不虚报通过。

新可选 `--regression-observation-contract` 为每个保留消息增加分类。使用完整公开
RuleMessage 加阶段，关联旧消息上下文及实际普通日志投递；上下文对应 messages，
不能直接与 retained_messages 配对。不能按规则语法或仅 ID 推断。一致实际决策
分类普通或阻断，缺失或冲突为 `?`，比较保持 held。分别比较普通子集和全部已分类
记录的顺序、阶段、ID、消息、logdata、标签。严重性、版本、修订及完整渲染未覆盖。
旧 CLI 模式与记录格式不变。

## 原始实测与限制

manifest.json 保存版本、命令、白名单环境、源码与二进制摘要、链接及原版归档摘要
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`，
运行时为 v3.0.17。无插桩、上游修改、预期修改、外部流量、钩子、秘密或文件效果准入。

- **198 文件、780 条记录**与 T2791 的顺序、ID、输入、元数据、预期、数字词法及
  源摘要完全一致，见 preservation.json。
- 同样选择 79 文件，实际双端执行 **243 原始用例**，无工具故障。原生断言
  **243 通过**；Rust **23 通过、179 失败、41 HELD**。退出 1 为评分失败。
- 显式谓词：原生 439 通过、8 未到达；Rust 193 通过、152 失败、44 HELD、58 未到达。
  默认断言单列：Rust 606 通过、27 失败、53 HELD、82 未到达。
- 先前 178 个显式 HELD 中，**141 个调试谓词现在对真实文本判失败**，27 个错误谓词
  仍 HELD，十个状态谓词因宿主执行不完整仍 HELD。178 个并非全是调试谓词。
  当前调试失败共 143 个，case-index.json 逐项索引。
- 194 对完成两端阶段：普通消息 188 相同、六不同；全部分类消息 187 相同、七不同，
  无模糊分类。一对 HTTP/阶段结果不同。
- 八对双方拒绝；27 对原生接受而 Rust 拒绝；14 对 Rust 宿主执行不完整。相较 T2791
  还包含中间引擎合并的效果，不能归因于本工具。
- **537 原始用例未执行且 HELD**：455 未选择、45 multipart/文件效果、24 动作限制、
  十规则限制、三资源条件。

不满足 §2.2，也不代表官方套件完成。完整 Rust 服务/错误渲染、审计字节、原始诊断
覆盖、元数据及未暴露捕获/集合仍缺失。诊断措辞缺失与已观测宿主/消息差异分列，
不豁免断言或认定其纯内部。Gap 保持开放，由独立人员评估；不自行关闭。
原始输入和双端结果永久保存，新增索引 REG-PUBLIC-OBSERVATION-003.json，
原有引擎根因保留在 REG-ORIGINAL-SLICE-002.json。

## 证据与复现

paired-evidence.tar.gz SHA-256：
`80fe6585c2cda54081e1c0d8867a1bba0961e6adaa98b72fb48f61d6963cfd62`。
含全部 780 条双端记录、原始字节/帧、源文件、客户端、谓词文本与结果，不含编译
程序。保留随机事务 ID/时间，不合并事务，不声称完整调试字节相等或完整日志规范化。
每例独立进程/事务。controls.tar.gz 单独保存合成 phase 4 阻断和错误状态已知答案，
不计原始数量。测试另含损坏帧、数量、进程缺失、无效谓词、关联冲突控制。
首次新增 phase 4 夹具没有开启响应体访问，正确地未观察到未执行规则；修正为启用
访问并提供 text/plain。这是夹具错误，不是引擎修复。

完整复现命令见 [英文报告](REPORT.md)：检出实测 SHA，锁定构建 Rust 客户端，
运行 paired.py，使用原版 regression 根、local-functional-files.json、新输出目录。
预期退出 1，检查实际评分。控制复现解包 controls.tar.gz，以 inputs 为根，使用
`--execute-file controls.json`；两端 409 通过、418 失败。重新构建，不复用归档二进制。

## 检查与完整工程清单

作业 job-0000000000004843 固定 ecbd8b44。干净容器
f64a6dbf-8ba1-4e28-b752-f4a5bff6a444 使用 clean=true、preheated_from=null，
确认精确 ecbd8b44，保留继承 Cargo 设置。checks/ 保存独立日志：

- 干净锁定 affected build 通过；Rust affected test 八个通过，干净容器也通过。
- Python REG 44 个通过（549ce19d）；实测作业时 43 个通过。
- 旧 reference test_rust_batch.py 57 个通过，干净容器。
- §2.1 例程干净执行 GET Continue / POST 403 / GET Continue。
- nightly fmt 检查通过；affected all-target locked Clippy -D warnings 通过。
- 实际双端及控制新编译 C++（-Wall -Wextra -Werror）通过。

后续仅增加 Python 控制和证据/文档，Rust/native 实现字节与实测版本一致。
未重复 workspace 全套，不声称随机配额、覆盖率或最终验收。

§6.2 直接/间接依赖：无新增升级的 Rust 直接、传递、构建、开发依赖，Cargo 清单和
锁文件不变。现有原版 libmodsecurity 仅验证使用，无生产依赖准入。

§6.4 直接/间接清单：新增或修改 Rust unsafe 函数/方法无、内部含 unsafe 的安全
函数/方法无、unsafe impl（含 Send/Sync）无。修改的 Rust 验证器仅调用现有安全
Engine/Transaction/Observer/调试/消息接口，不改变生产 FFI 包装、契约、资源生命周期、
线程或依赖不变量。C++ 验证器增加公开审计路径观测，不增加修改 Rust FFI 边界。
现有生产 PCRE2/libinjection/XML FFI 路径被执行，但代码、契约、不变量均未改变。
未识别到受影响项目自写 unsafe 对象，仍需独立审查确认此范围。

## 与 RegExecution 协调的跳转元数据补充

RegExecution 另行扩展的 actions.json#2/#3 含 redirect_url。未修改 v3.0.17 仅解析、
序列化此字段（regression_test.cc:213/437），regression.cc:103 将实际干预 URL
累加到 r.location，但判定分支**没有断言该值**。适配器将此已知元数据记为
`outcome=not_asserted`，保留实际拼接 URL 及单列补充精确比较。错误元数据不会计为
原始断言通过；永久测试补充正/错答案。实际阶段干预比较仍要求 URL 相同，修正为
识别旧解析器实际输出的 `path_utf8_hex`，兼容显式帧的 `path_hex`。

redirect-control.json 保存真实本地 `/fruit/pear` phase 4 跳转的输入、双端命令、帧、
原始结果与补充正/错结果，不计官方原始数量。旧解析器只支持 `/fruit/`，本 PR 不
扩展解析器或准入，不声称任意 URL 支持，相关扩展由 RegExecution 负责。首次控制
因缺少 prepared 默认值和不支持路径出错，修正为既有 prepared-case 和受支持本地
路径，不改生产或上游。不会访问跳转目标。

最终 Python **46 个通过**，含实际 URL 损坏检测，见 checks/redirect-tests.log。
先前 243 对归档保持精确原样，其选中原始用例没有 redirect_url 预期或准入跳转，
因此此次补充不改变其评分或比较。Rust/native 生产、依赖和 unsafe 清单不变。
