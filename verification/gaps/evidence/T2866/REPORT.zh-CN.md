# T2866：redirect 更新后执行 pass

## 设计与来源

原报告为 PR #1374，在固定主线
`dc536386006fdfc4109e6bc54229b15a894605eb` 上发现；公开存证
`895fd834-93c7-4bcb-8390-2251f12d836b` 的 SHA-256 为
`5a6aa68e40a1f04820c563cf2d9b89152eaa325fa7eac2114e0d1ebd6b860ab2`。
`REG-UPDATE-ACTION-MESSAGE-001` 保留原发现版本和原证据。
原普通规则输入原样永久保存为 `cases.json#9`。
本轮作者对照基线为 `9385a10be2f8fd8e0063cb26f201f387f6025399`，
引擎修复为 `90dafad7b9f95872694046e2ab4035daaaf45bb9`，
仅追加 KAT 的提交为 `fa796e6c6d5bdc02a81d5fca7e639cf470398406`。

官方公开观测确认是引擎差异，不仅是回放不完整：redirect 标记消息具有
破坏性，之后 pass 清除干预但不清除消息标记。保留消息包含声明的 setvar
效果（`fruit-pear`、`value=pear`）；后续规则继续执行并读到 pear。
官方服务器回调仅收到后续普通消息。阅读未修改的
`src/actions/disruptive/{redirect,pass}.cc` 与此相符；没有插桩。

编译保留历史消息标记，与最终干预分离。求值仅在 On 模式应用该标记，
保留最终展开消息并标记审计事实，抑制服务器回调。
旧消息上下文使用无状态码的 `RuleMessageDecision::CanceledRedirect`。
新增公开枚举变体要求下游穷尽匹配相应更新。
新公开索引接口 `Transaction::retained_message_is_disruptive` 返回每次保留事件的
真实标记，包含没有旧消息上下文的仅审计记录。回放直接读该接口，不再通过
消息相等和回调关联猜测分类。生产代码不识别测试 ID、文件名或预期文本。

## 新成对用例

复现命令（离线；目的地只是字符串，不执行跳转）：

```sh
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  verification/gaps/evidence/T2866/inputs \
  --selection verification/gaps/evidence/T2866/selection.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2866-pairs
```

`paired-evidence.tar.gz` 永久保存原始 JSONL、清单、适配器源码快照、检查日志
和环境。修复前包含新用例 1–8，修复后包含全部 12 例。
`pkg-config` 和运行时接口均确认官方 3.0.17；官方源码压缩包 SHA-256 为
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。

| 用例 | 范围 | 修复后结果 |
| --- | --- | --- |
| 1、4、5 | redirect 后 pass，重复 redirect/pass | 干预、保留消息内容/顺序/分类一致 |
| 2 | 仅 pass | 普通标记和内容一致 |
| 6、7 | DetectionOnly、不匹配 | 普通消息或无源规则消息一致 |
| 8 | nolog,auditlog | 无旧消息时仍保留相同破坏性标记 |
| 9 | 原固定主线反例 | 保留消息内容/顺序/分类一致 |
| 10、11 | 声明后更新、同一动作列表 | 保留消息内容/顺序/分类一致 |
| 12 | 空 msg/data 错误路径 | 两端拒绝加载，不要求诊断逐字相同 |
| 3 | 反序 pass 后 redirect | 干预一致，活动 redirect 的保留消息差异仍在 |

旧报告使用 `/first`、`/last`，Rust 回放解析器仅接受 `/fruit/` 目的地，
因此部分记录不完整。这是适配器范围限制，不是引擎拒绝的证据。
新顺序对照使用 `/fruit/pear`，没有变更准入。PR #1378 的准入工作不在本 PR。
活动 redirect 的残余另记为 `REG-UPDATE-ACTIVE-REDIRECT-RETAINED-001`，不声称已修复。

## 作者检查（不代替独立结论）

均保留继承的 Cargo 配置、锁定依赖，无依赖变更。归档含命令及配置。
引擎修复与 KAT 提交之间的生产代码相同。

- 干净构建：`cargo build -p modsec -p modsec-reference-regression-replay --locked`，
  clean=true 容器，无预热和共享 sccache；初始检出加到 `90dafad7` 的精确 Git
  二进制补丁；通过。未例行删除 target。
- 正常、边界、错误及回归：`cargo test -p modsec --test target_update
  --test message_logging --test phase1 --locked`，141 + 295 + 131 通过；包含
  两个新增永久反例、无效更新、回调记录、事务复用及 §2.1 GET/POST/GET。
- `cargo test -p modsec --lib --locked`：336 通过。
- `cargo test -p modsec-reference-regression-replay --locked`：KAT 提交上 9 例通过，
  包含普通/deny/未知标记 KAT 和取消 redirect 的仅审计回放 KAT。
- `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'`：
  57 例适配器 KAT/回归通过。
- `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`：
  引擎修复上通过；KAT 增补后重查回放 crate。
- `cargo +nightly fmt --all -- --check`：通过，KAT 增补后重查。
- `cargo llvm-cov -p modsec --test target_update --test message_logging --test phase1
  --locked --summary-only`：通过；所选测试对应的引擎全源码行覆盖率为 57.33%，
  区域覆盖率 56.40%。这不是全项目或最终验收覆盖率；未选路径包括 XML 和多种无关操作符。

没有增改 unsafe 块、函数、impl、FFI 接口、依赖或资源生命周期。
新增标记、索引访问和控制条件均为安全 Rust；现有操作符/FFI 调用及观察者
panic 边界未变。独立审查仍须评估间接影响，不能视为安全证明。

## 局限

成对对照仅覆盖部分可观察行为，不代表完全兼容：完整审计/错误/调试措辞、
全部元数据、规则链、混合 allow、二进制 redirect 展开、CRS/官方全套测试及
随机集成未在此确立。服务器回调抑制由 Rust 公开 Observer 回归及官方原始回调
记录保护。没有外部流量、钩子、插桩、凭据或外部跳转执行。
Gap 等待独立主线复验，仍保持打开；快速阶段 §2.2 切换条件仍未满足。

## 当前主线集成补充

已将主线 `40020e2d6116b3ef74dfcc33df7f792d57ee235e` 合入本分支，
集成提交为 `659fafcd8d404040d51172e2bea01b2a454a7774`。该提交上的
target_update、message_logging、phase1 及库测试通过。clean=true 容器中
锁定依赖的受影响构建通过；原始日志制品为
`3429c774-9cc9-454f-81b5-a98221c716c3`。保留继承的 Cargo 设置。

集成暴露了过时的 replay KAT 预期：主线新增的 session 支持已接受未绑定
session 的 setvar。提交 `d0cd4a1dfe6ad270103085311b5825dc4a20d608`
仅将夹具改为未绑定 resource 的 expirevar，保留强类型 State 错误及后续阶段
跳过的断言。原失败与此前通过的受影响检查保存在制品
`d71797e9-537b-4ed8-925b-8210a2918385`（job 4977）。
干净构建之后没有生产代码变更。

在 d0cd4a1d，任务 `job-0000000000004981` 的各独立步骤均通过：
- 测试：`cargo test -p modsec-reference-regression-replay --locked`。
- 集成回归（含 §2.1）：`cargo test --workspace --locked`。
- Clippy：`cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`。
- 格式：`cargo +nightly fmt --all -- --check`。

原始日志制品为 `d8385179-b181-4c66-88a8-e1063f1415f0`。
上述作者检查不能替代当前完整提交的独立复审和待执行的主线原版差分复验；
两项已登记 Gap 均保持开放。

## 第二次基线更新

已干净合入指定主线 `4e0e1dbd0e5932818f38956d6496db51ea15131a`，
合并提交为 `1baa89d33d8d1cab8cfdc903c0ef221cf280c42e`；未额外修改生产代码。
该版本保持继承的 Cargo 配置和锁定依赖：

- 干净受影响构建（`cargo build -p modsec -p modsec-reference-regression-replay --locked`）：通过。clean=true 容器，无预热/共享 sccache，应用精确二进制源代码补丁；日志 `7b61c2d8-b09f-44c1-8448-8d43681ebb59`。
- 受影响测试（`cargo test -p modsec --test target_update --test message_logging --test phase1 --test request_body_contracts --locked`）：通过；日志 `fc8af8b3-d4a5-4fb3-8ea1-f60769432fd6`。
- Replay 测试（`cargo test -p modsec-reference-regression-replay --locked`）：通过；日志 `39f13a1c-9aa8-43cf-9162-ef9e75649ff4`。
- 集成回归（`cargo test --workspace --locked`，含 §2.1）：通过；日志 `a4071e71-60e6-4a3a-a1fc-9bbdb7c723bf`。
- Clippy（`cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings`）：通过；日志 `3af60b78-4739-43de-bbc6-f15ffd3a2acc`。
- 格式检查（`cargo +nightly fmt --all -- --check`）：通过；空日志 `671b34ee-8138-4c68-9ca6-e2270b9520e3`。

任务 `job-0000000000004986` 分别记录后四项检查。本次跟进仅记录结果；
此前对照和覆盖率结论仍限于原版本和原范围。两个 Gap 均保持开放，
仍需精确 head 的独立审查和安全影响复核。

## 第三次基线更新

已干净合入指定主线 `6a80447937418b818a616455c7480b0e03f6a6d8`，
合并提交为 `d694c4306a18acdbb74337e8b821fd3adb3c275d`；未额外修改生产代码。
该版本保持继承的 Cargo 配置和锁定依赖：

- 干净受影响构建：`cargo build -p modsec -p modsec-reference-regression-replay --locked` 通过。clean=true 容器，无预热/共享 sccache，应用精确二进制源代码补丁；日志 `1681e7dd-2b3c-435e-9740-5255488c294d`。
- 受影响测试：`cargo test -p modsec --test target_update --test message_logging --test phase1 --test request_fields --test request_count --locked` 通过（依次 141、295、131、171、206 项）；日志 `e0bafbc8-717e-4210-9c1f-bebc89266ae7`。首次调用误将分组模块 `arguments` 作为独立测试二进制名，没有运行测试；失败保存在 `6a624632-444c-406d-8dd8-2b7ae72e7394`。更正为实际二进制 `request_fields` 后重跑通过，未修改代码。
- Replay 测试：`cargo test -p modsec-reference-regression-replay --locked` 通过（10 项）；日志 `e02696ff-9ada-4181-877b-1861a0fc977b`。
- 集成回归：`cargo test --workspace --locked` 通过，含 §2.1；日志 `495c596e-68d5-4aa2-934a-dc1a47199400`。
- Clippy：`cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` 通过；日志 `055fee01-efc2-4b4c-8b7f-c267deffe123`。
- 格式：`cargo +nightly fmt --all -- --check` 通过；空日志 `90907e52-599b-4d5b-a05e-cf023a77e777`。

任务 `job-0000000000004993` 分别记录后四项通过结果，虽然因首次测试目标名称错误，
汇总退出码非零。没有新增原版对照或覆盖率结论；此前结果仍限于原提交和原范围。
两项 Gap 均保持开放。本次仅文档跟进不能替代精确 head 的独立审查和安全评估。
