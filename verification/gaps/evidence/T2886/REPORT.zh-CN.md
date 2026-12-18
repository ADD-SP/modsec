# T2886：活动重定向的保留消息

## 设计与来源

Gap `REG-UPDATE-ACTIVE-REDIRECT-RETAINED-001` 保持 open，等待独立集成复验。
基线 `960803a7f` 已包含 #1378 的加载支持和 #1388 的取消语义；本次不修改编译器。
引擎修复为 `440e0391f1e41e07851a63679767cc4d0f7407ff`，最后的测试及探针改动为
`ff863872d72d78ef65c499530d7e71a3e42701d4`；后续归档和报告不改变可执行源码。

活动重定向在公共消息保存路径之前返回。本次只延迟返回：完成现有元数据展开，保存
带阻断标记的消息和集合键，然后返回原干预，不执行后续规则。活动及取消重定向均
不向普通服务器日志回调投递消息。DetectionOnly 仍为普通消息。声明式重定向也使用
同一路径，无规则 ID 或消息特判。公开枚举增加 `RuleMessageDecision::Redirect`，
旧式消息上下文附带状态码；下游穷尽匹配需更新。借用和同步契约不变。

## 两端公开接口证据

`paired-evidence.tar.gz` 保留原始结果、输入、清单、适配器源码及日志。
`t2886/before` 在基线上复现原 T2866 用例；`t2886/variants-before` 保留额外缩减变体；
`t2886/checkpoint-pairs` 在 440e0391f 上执行已提交的十一项输入。
`inputs/cases.json#1` 原样复制 T2866 case 3。

官方为未经修改的本地 v3.0.17，链接 `/usr/local/lib/libmodsecurity.so.3`，源码归档
SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
清单保存编译器、锁文件及源码摘要、链接和构建命令。未插桩或修改官方源码。仅执行
本地无害合成输入，未访问或跟随重定向地址。

九项执行在适配器局部观察范围内一致：加载、各阶段干预及状态、保留记录、回调分类
和阶段关联。一项空消息非法规则两端均拒绝。一项既有加载差异仍存在：case 9 的
重定向目的地使用 TX 宏，官方接受、Rust 拒绝，属于既有
`REG-UPDATE-ACTION-REDIRECT-001`，不是本次消息保留修复。该项已保留而非跳过。
case 11 使用已支持的 REQUEST_METHOD 目的地宏及更新后的 setvar，结果一致。
成对运行退出码为 1，原因是观察覆盖不完整且包含该加载差异，不能声称全部通过。
合成输入没有 expected 断言；适配器自动产生的默认断言可能两端都失败，即使实际
观察一致。原始断言结果单独保存，不冒充兼容性通过或失败。

`probes/native_metadata.cpp` 另外用固定输入检查官方公开 RuleMessage 的严重度、
修订号、版本、标签、展开文本及数据、阻断标记、干预状态及地址，并检查非法加载。
实测输出见归档 `t2886/native-metadata.log`。Rust 永久测试检查对应字段、仅审计及
静默控制、重复动作、声明式重定向、DetectionOnly、后续规则中断，以及共享不可变
规则集的 GET/POST/GET 隔离。这些检查补足适配器范围，但不证明完整日志或审计等价。

## 复现与检查

完整复现命令见英文报告的 Reproduction（两种语言使用同一组命令及输入）。所有
Cargo 检查继承镜像设置，使用离线及锁定依赖，不覆盖 RUSTFLAGS。clean=true 容器
禁用预热和共享 sccache。第一次因离线 registry 缺失而失败；复制已有本地缓存和
索引后，同样构建通过，未改变依赖。

| 检查 | 版本 | 命令及范围 | 结果 |
| --- | --- | --- | --- |
| 干净构建 | 440e0391f | `cargo build -p modsec --locked`，离线 clean 容器 | 通过；产物 `d744745e-a2ec-4ceb-8959-795713661e05`；首次缺缓存日志 `c3921642-2976-43c3-9628-e2d8bf4e5ac3` |
| 定向回归 | 440e0391f | `cargo test -p modsec --test target_update --locked` | 143 项通过 |
| 工作区与 §2.1 | ff863872d | `cargo test --workspace --locked` | 通过，含 phase1 和所有工作区现有回归 |
| Clippy | ff863872d | `cargo clippy -p modsec -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | 通过 |
| 格式 | ff863872d | `cargo +nightly fmt --all -- --check` | 通过 |
| 适配器控制 | ff863872d | `python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'` | 63 项通过，含故障控制 |
| 覆盖率 | ff863872d | `cargo llvm-cov -p modsec --test target_update --test message_logging --test phase1 --locked --summary-only` | 通过；此局部范围总行覆盖率 57.36%，非最终验收统计 |

综合检查 job `job-0000000000005003`；日志归档产物
`151677e9-87ff-4df0-9a0b-bc4b35506ab7`，SHA-256
`24f7e32519183402ccca13ce15dec554f15b2a5cf132e23cabd16a0e99e11a2b`。

依赖和 Cargo.lock 均未改变，§6.2 无新增版本准入。未新增或修改 unsafe 函数、块或
impl；改动引擎及元数据代码为安全 Rust。§6.4 间接范围应重新核对重定向后新到达的
公共消息保存及观察者路径；detector、GeoDatabase FFI、unsafe Send/Sync 均未修改。
独立 Safety Agent 必须在发布 head 上确认实际逐对象范围；这里不是独立安全结论。

## 限制

仍处快速迭代，§2.2 未满足。未声称跑完官方/CRS 或随机测试，未关闭 Gap，未声称
独立验收通过。链式重定向、不支持的目的地宏、完整审计序列化及调试/错误日志等价
不在本次有限修复的已证范围。现有回归保留，未来差异需另存实测证据。

## 审查后续：同一规则内的动作顺序（PR #1400）

审查 6408709935 和评论 7837566494 要求遇到第一个重定向就停止动作循环。
但未经修改的 v3.0.17 公开 API 实测不支持此改动。`order-inputs/` 中五个
普通合成控制输入由 `probes/native_order.cpp` 执行；没有插桩或重定向流量。
`order-results/` 保存双方原始输出、版本、输入/探针哈希、链接和命令。
各规则集均按 GET/POST/GET 复用。

| 输入 | Native 与 Rust 的 GET 结果 |
| --- | --- |
| multiple | redirect apple、pass、redirect pear 返回 pear，418；TX fruit 为 seed |
| two-redirects | pass、redirect apple、redirect pear 返回 pear，418 |
| post-setvar | pass、redirect pear、setvar fruit=apple 保留 fruit-apple，TX 为 apple |
| pre-setvar | setvar fruit=apple、pass、redirect pear 保留 fruit-apple，TX 为 apple |
| declared-post-setvar | 声明重定向后 setvar 保留 fruit-apple，TX 为 apple；307 |

所有 GET 均只保留一个 disruptive 消息，不执行后续规则 288632。POST 只保留
后续规则的普通 after- 消息且 TX 为空，下一次 GET 重现原结果。因此提前跳出
动作循环会产生已证实的不兼容。本次不修改生产代码；继续同一规则内动作是
有意设计。“仅推迟返回”指宿主/规则返回，不代表在规则内提前终止。

`order_controls.py` 对五例（15 个事务）逐项断言固定已知输出，并检查缺少参数、
缺少输入文件、空消息加载拒绝三个故障路径。它是固定输入探针，不是通用兼容
判定器。Rust 的 `active_redirect_same_rule_order_matches_native_public_api`
读取相同文件，断言干预/路径、TX、消息、logdata 和 disruptive 标记。
初次编译缺少 Outcome 导入、初次格式检查发现长行，均修复后定向测试通过
（1 通过、143 过滤）。不宣称任意运行时错误动作或完整 observer/审计等价；
保留空消息加载错误控制和既有回归。本后续未改依赖、公开 API 或 unsafe 生产路径。
复现命令见英文版同节。以上仅为限定范围自测，仍请求独立复审，不代表审查人
已解决反馈；Gap 保持打开。

## 主线集成（2026-12-18）

在 `48c182f8c` 合并主线 `6191ef2c4b225b07b6fad5848bac459ec2801c81`；
实际共同祖先为 `960803a7f41c46230d80b8ed88a07e58c821bc21`。
重定向分支冲突保留主线的声明路径宏展开/NUL 截断，以及本 PR 经消息保留后
延迟返回的逻辑；未重复实现编译准入或取消逻辑。新增
`declared_redirect_macro_expansion_preserves_audit_only_retention` 回归检查
二者与仅审计消息、复用规则集 GET/POST/GET 的组合。在
`d5b4b6e8065c46ad5c2a1508b26601d3ead3c80a` 的离线锁定定向运行
通过（1 通过、152 过滤）。

该版本的集成作业 `job-0000000000005025` 执行完整 target_update/request_count、
受影响构建和含 §2.1 的工作区测试。发现其中 Clippy 包选择器拼写错误；修正的
Clippy、nightly fmt 与原版固定探针控制另由 `job-0000000000005027` 执行。
待完成不计通过；命令、配置与版本随作业存档。冲突解决未引入依赖/锁文件或
unsafe 改动。旧版本 `e789d918240dc39180109471e1528a2934fc14e2` 的独立审查
已撤回规则内动作截断异议；当前集成版本仍需增量独立审查。Gap 保持打开。

### 集成检查完成结果

两个作业均已在源码版本
`d5b4b6e8065c46ad5c2a1508b26601d3ead3c80a` 完成；后续仅报告编辑，
不改变已测代码与配置。继承 Cargo 设置，使用 `CARGO_NET_OFFLINE=true`，
适用命令均带 `--locked`。具体命令与英文版本节表格一致：
target_update 153 通过、request_count 210 通过；受影响构建、
含 §2.1 与文档测试的工作区测试均通过。修正包名后的 all-target Clippy
`-D warnings`、nightly fmt 均通过；原版固定探针五个已知答案、
15 个事务与三个故障控制通过。

作业 5025 在工作区测试通过之后，因 Clippy 包选择器误写成不存在的
`modsec-reference-replay` 而以 101 退出；此调用错误不否定之前通过的步骤。
修正为 `modsec-reference-regression-replay` 的作业 5027 以 0 退出，
无需源码修复。两个终态输出流均已读完。含命令、版本、源码 SHA、逐项结果
的原始日志为 artifact `be2b920f-2c8e-4622-acee-04690b24699f`（5025）
与 `501ffb9a-5804-429d-9d72-c3d29c9db855`（5027）。
本次集成构建使用常规作业环境，不是新的无缓存构建；此前干净受影响构建
证据仍按上文单独限定。集成版本的独立审查与 Safety 增量核对仍待完成；
不关闭 Gap，不宣称更大范围兼容性。

## 实际当前历史集成（回应 7838441694）

之前仅集成 `6191ef2…`，未包含 #1403/#1393。本次核实授权 T-2913 检出为
`e004aee19701ef9de863d23c588474fc4e8ffa43`，通过
`f02dde2d8f6b5ee63cf9195cc307eaff906ba710` 无冲突合入。包含 #1403 默认赋值顺序、
#1393 合并参数遍历、#1401 IP 元数据、#1402 审计运行时控制与 #1395 请求体追加。
已验证该 SHA 为 HEAD 祖先，而非仅比较 tip；不继续追赶无关主线变化。

新增 `secaction_default_assignments_compose_with_redirect_retention` 检查 #1403
默认赋值在重定向前覆盖显式值、计数只增加一次、目标和消息展开、日志／仅审计／静默、
中断后续规则和 GET/POST/GET 隔离。固定输入与原版 v3.0.17 公开 API 输出保存在
`refresh-inputs/`、`refresh-results/`；三种配置共九个事务在干预和保留记录上吻合。
不插桩、不访问目标。Rust 定向测试 1 通过、153 过滤；保留实际输出。

初次测试错误地假定 SecAction 的旧 `messages()` 视图会排除 `nolog,auditlog`。
现有编译器把显式 auditlog 标为启用消息，原版保留视图也有该条记录。因此修正旧视图
断言，并独立保留 server-log 禁止投递断言；未改生产逻辑或跳过用例。失败输出保存在
`initial-targeted.log`。不声称完整日志视图等价。

由于 #1393 修改匹配／捕获／动作调度，已安排在组合版本执行 target_update、
request_count、arguments、默认动作、消息／审计及全 workspace 回归，另做 build、
Clippy 与 nightly fmt；结果尚待新 job。无锁文件或依赖版本变化，仅主线新增示例目标。
本次无直接 unsafe 修改；主线请求体和审计等间接影响仍需独立逐项复核，不把旧证据
当作当前 head Safety 放行。Gap 保持 open，§2.2 未满足。
