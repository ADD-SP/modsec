# 普通目标控制 token 准入（T-2825）

## 设计与范围

快速迭代的部分交付。基线主线为
`805fc99e3aa21e535d4261e0041a30a066767040`，生产代码和测试固定版本为
`702f123602682ac2acfd206c50f8f1c4950405ef`。
仅修改 `ctl:ruleRemoveTargetByTag` 的 token 准入。SecAction 与 SecRule
共用安全辅助函数：先校验整个 scanner 字符集，再消费分号分隔的前两项。
与 v3.0.17 的 getline 分割一致：保留中间空项、不生成末尾空项、忽略后续项。
名称仍不区分 ASCII 大小写。缺第二项仍返回结构化加载错误；中间空的第二项
可加载，在本组普通标量夹具中无效果。空第一项可加载，但不选择字面量
`fruit` 标签；第三项不改变第二项目标。

不修改 selector 过滤、运行时、公开 API、语法生成器或依赖。沿用 logos/peg
及现有普通事务求值。公开 #1350 负责 ID 过滤及集合/selector 语义；已协调
共享辅助函数，其 token 残余范围仍排除。本 PR 独立，不导入其分支。
ID 前缀、空项、多项行为保留为**未解决残余**，不宣称修复。动态标签、链上标签
归属、集合成员、广泛空白/引号写法、正则目标、其他控制、审计及完整日志元数据
不在范围内。已联系 ArgOrder、AuditWrite、CrsHostSemantics 和加载期目标更新
负责人，未发现运行时修改重叠。

## 参与实现者实测（非独立验证）

[`cases/`](cases/) 保留 38 份未改动的本地惰性规则，包括正常、错误对照和原始
反例。[`native.cpp`](native.cpp) 与 [`public.rs`](public.rs) 通过公开 API
加载相同字节，依次处理 `/fruit` 的 GET / POST / GET。规则仅 pass/log
合成水果标记、写 TX、通过后续规则读 TX，并保留无关兄弟规则。
没有外部流量、官方源码/输入/预期修改或插桩。
[`commands.txt`](commands.txt) 给出复现命令；[`evidence.tar.gz`](evidence.tar.gz)
保留修复前后 stdout、原生 stderr、二进制 hash、环境、源码绑定、汇总和检查日志。

附录 A 归档 SHA-256 符合
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；
pkg-config 与运行时均报告原生 3.0.17。环境包含稳定版/nightly/编译器版本、
原生可选组件定义及继承的 Cargo 配置。未修改依赖或官方源码。
最初查询的配置路径不存在，随后从 `/usr/local/cargo/config.toml` 和原生
`src/config.h` 补齐留存环境。

- 24 份 tag 文件：修复后 14 份实际执行及 10 份拒绝在比较范围内一致。
  修复前其中 10 份错误拒绝。多余字段情况下 POST 消息为 `[704]`；空目标/
  空标签对照为 `[702,703,704]`，包括后续 TX 写读效果。每个 GET 无消息。
- 14 份 ID 文件：10 份仍为 Rust 拒绝、原生接受（包括基线主线缺失的普通 ID
  形式）；4 份均拒绝。原生接受十进制数字前缀、前导零、多余项及中间空目标。
  明确不计为修复或通过。
- 正常及混合名称大小写为正对照；缺失字段和被忽略项中的非法字符为错误对照。
  校验整个 payload，而非仅已消费字段。
- 比较加载准入、普通阶段一完成/无干预、保留消息 ID/顺序和后续 TX 效果。
  拒绝按缺字段/scanner 准入类别比较，不要求错误文本/位置相同。原生诊断留存。
  不宣称广泛兼容、随机计数、完整审计/日志/捕获等价或关闭 Gap。

旧测试的两条断言把空第一项及多余项误判为非法；现改为原生确实拒绝的缺字段
形式，原先合法反例永久纳入 `phase1::ctl_token_admission` 的实际效果断言，未静默删除。

## 分项检查

固定版本 `702f123602682ac2acfd206c50f8f1c4950405ef`，后续仅证据/文档修改：

| 检查 | 范围和结果 |
| --- | --- |
| 干净锁定构建 | `cargo build -p modsec --locked` 通过；clean=true 容器 `8e4b1b2d-a883-4cf9-97a6-32261dab806e`，无预热/共享 sccache，基线加精确生产补丁 |
| 定向自测 | `cargo test -p modsec --test phase1 ctl_token_admission --locked`，2 通过 |
| 既有回归 | `cargo test -p modsec --lib --test phase1 --locked`，329 库测试及 125 phase1 测试通过 |
| §2.1 示例 | `cargo run -p modsec --example three_transactions --locked`，GET Continue / POST 403 / GET Continue |
| nightly 格式 | `cargo +nightly fmt --all -- --check` 通过 |
| 受影响全部 target Clippy | `cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过 |
| 局部覆盖率 | `cargo llvm-cov -p modsec --lib --test phase1 --locked --summary-only`，行覆盖率 67.54%，无排除，不是最终验收结论 |

任务 `job-0000000000004872` 分别记录各步退出码为零。未重复 workspace 测试。
初次新测试把预期切片写为 u32，而公开规则 ID 为 u64，导致编译失败；修正后先
重跑定向测试成功，再运行全部上述检查。初始失败和修正后定向日志均留存。
继承构建设置，未覆盖。

## §6.2 直接和间接依赖清单

无新增/升级运行时、传递、构建或开发依赖，Cargo.lock 不变。沿用锁定的解析器、
操作符、转换及 FFI 依赖，无新增依赖年龄/来源/许可证/漏洞准入变动。
原生 ModSecurity 仅供验证，不链接到生产引擎。

## §6.4 直接和间接受影响清单

直接生产对象为私有安全函数 `compile::ctl_remove_target_by_tag`，原有两个安全
编译派发调用点不变。无新增/修改 unsafe 函数/方法、内部含 unsafe 的安全函数、
unsafe impl（含 Send/Sync）、FFI 封装、调用契约、资源生命周期、所有权/生命周期
或并发不变量。
间接路径为既有 RemoveTargetByTag 动作构建、事务局部控制状态、selector 求值
和后续普通动作；新增准入形式使用原有已准入输入同样的目标字符串及状态路径，
不改变任何项目自写 unsafe 对象的前置条件/不变量。既有 PCRE/转换封装可能经
现有路径调用或省略，输入表示、契约、生命周期不变。未识别到受影响的 §6.4
对象，需独立审查核对。无自批或自行合并。

[CTL-TOKEN-ADMISSION-001](../gaps/CTL-TOKEN-ADMISSION-001.md) 保持开放，等待
独立主线复验，并保留上述残余范围。
