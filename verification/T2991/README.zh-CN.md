# 普通 multipart 非文件体限制（T-2991）

基线为 `2dcda92f161b87913d8d2f60527d3860ee4ad0d1`，对应
T-2968/T-2973 的 `config-body_limits.json#15` 残留。历史仓库证据见
`verification/modsecurity-regression/evidence/T2843/cases.jsonl` 第 15 项；
未将 #1419/#1431 历史材料冒充本次实测。

`original.json` 保存完整原始用例和预期，rules/body 文件保持规则和输入内容，
未修改官方文件。两端均成功加载且明确配置 cap=80。原版 native 各调用返回 1，
设置 REQBODY_ERROR=1、INBOUND_DATA_ERROR=1，处理器错误保持空，通过规则返回
400。基线 Rust 返回 Continue，无消息（`baseline.out`）。缩减为一个 pear
文本字段、限制 49、计数字节 50、原始体 69 字节后仍复现；独立 scratch 中核实
基线 SHA 并得到同样 Rust 失败（`baseline-reduced.out`）。

native 矩阵包含原例及 324 个本地小型合成组合：引擎 On/DetectionOnly/Off，
访问 On/Off，限制 0/80/117/118/119/121/122/123/160，LF/CRLF，文件长度
0/4/12。记录真实加载、生效配置、阶段返回、错误状态、规则快照和干预。
LF 阈值 118、CRLF 阈值 122，文件内容大小不影响计数。访问 Off 仍完成错误及
文件元数据处理，但不运行阶段二规则；引擎 Off 禁用求值。所有输入不超过 198
字节，无网络、压力、攻击字符串、oracle 修改或插桩。

原始 stdout artifact 为 `9b8da502-0863-4152-9d11-c313147b0803`，stderr 为
`3e45e483-5124-4cee-9a2c-462c45275912`。`native.txt` 仅删除含不确定事务 ID/
路径的 intervention `log=` 行，保留语义消息和数据；每进程一个事务，不合并 ID。
缩减原始干预见 `reduced-native.out`，环境和归档校验见 `environment.txt`。

修复在借用式解析期间累计所有 part 头和空行，以及文本值；不累计分隔行、
分隔前换行和文件内容。计数受输入长度约束。成功解析之后，以显式 cap（含零）
严格大于比较，保留 ARGS/FILES 和完整体。超限设置 body/inbound 错误及诊断，
不伪造处理器错误、不直接阻断，由规则决定干预。成功完成设置处理器零状态。
访问 Off 使用相同计数，重复调用不清掉已保留状态。普通总大小限制不变。
生产代码不识别测试 ID/路径/预期，无依赖、公开 API、FFI 或 unsafe 契约变更。

复现命令与英文版一致，包含原版 C++ 编译、运行矩阵及去掉 `log=` 后 diff，
缩减 native 重放，锁定离线的 lib、phase1、request_body_contracts、
early_response_headers、default_action_groups、request_fields 测试，
`cargo clippy -p modsec --all-targets --locked --offline -- -D warnings` 和
`cargo +nightly fmt --all -- --check`。完整可复制命令见相邻英文版。
永久矩阵测试每行用不可变规则集创建两个新 Rust 事务，核对可用的阶段二精确
快照、类型化状态、原始体和结果。布尔访问器不能区分引擎 Off 标量的空与零，
未声称其相同。额外头计数、缺失边界和非法配置为 Rust 自测。已有总限制、
提交、借用及 §2.1 GET/POST/GET 回归仍适用。检查结果在 PR 记录，不能代替独立验证。

这是候选修复，不是独立关闭。原例小写 `%{reqbody_error_msg}` 的 Rust logdata
仍为空，native 为限制诊断，单列 `REQBODY-ERROR-LOGDATA-001.json`。类型化诊断
正确，不因此宣称日志完全一致。不覆盖完整审计/错误日志、REG/CRS 全集、随机
集成、畸形 multipart、大体、特殊文件名/头、参数上限或处理器控制优先级。
BodyDecision 保持解析前策略含义，解析后错误通过事务访问器/SecLang 读取。

无新增/修改 unsafe 对象；规则选择变化可能间接影响现有 detector SQLi/XSS 和
Geo 包装，需 Driver 独立核对适用 §6.4 清单及证据，不是 Safety 批准。
独立审查、native 复验、Merger 决定仍必需；两个 gap 均保持 observed/open。
