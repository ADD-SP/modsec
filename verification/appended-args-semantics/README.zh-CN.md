# 追加参数选择器语义（T-2794）

基线为 `18c88b7a2ca25d455ef21c3a206d0034df72f23b`（含 #1314）。
直接与作者协调后集成 #1336 的 `b04920f270f3f729ad993e3a9cf5c8c163da42da`，
保留第二阶段请求参数模式修复范围。生产修复为 `5cf826b22107fda98f9e21ec43ff78c44e3c20e3`；
单元夹具修正为 `b2a0e64a4786919720aaf9db1cb5a6d3a2aa2189`，生产代码未再变化。

修复普通正向、非链、非 multiMatch 的 ARGS/ARGS_GET/ARGS_POST 值目标追加：
原始和追加字面目标保留物理字段名，每个目标分别保留遍历和动作次数。
字面查找按出现顺序反向处理；裸集合与模式按字典分组。追加目标即使与原目标
重叠也单独执行；非追加显式联合维持原有首选择器归属。ARGS/ARGS_POST 名称
模式默认忽略大小写，PCRE 内联开关仍有效。未识别测试名称、数值或规则 ID。

根因分别为：更新目标被物理名称投影排除、动作没有逐选择器遍历；组合/表单
模式漏掉默认忽略大小写；ByMsg 对裸/字面原目标未建立编译选择结构，回退把
模式当字面名称，且编译结构首目标归属会丢弃重复追加出现。

仅使用镜像原版 v3.0.17 与本地合成事务，无插桩、网络或官方输入/预期修改。
英文同目录文档保存设计、精确命令、版本及完整检查账本；provenance.txt 仅含
允许的工具版本和 Cargo 标志。复现：

```
OUT=/tmp/t2794-after bash verification/appended-args-semantics/reproduce.sh
python3 verification/appended-args-semantics/compare.py /tmp/t2794-after --fixed
cargo test -p modsec --test target_update --locked appended_argument_values
cargo test -p modsec --lib --locked appended_positions
```

before/ 为固定基线独立 worktree 结果，after/ 为生产修复结果。48 个配置输出
各有 13 个输入：三族 × 字面/模式/裸/count × 阶段 1/2 × 查询/表单。
完整对照基线 30 个文件不同，修复后剩余 12 个文件均为探索性 &ARGS* @rx
加载差异，保持未关闭。声明修复范围 **36 文件、468 组成对事务，实测零差异**，
覆盖加载、阶段继续、无干预、回调/保留消息及 logdata 顺序、严重度、标签、
TX count/walk/last/snap 和事务归属。回归测试实际执行同样的 468 组。
含空事务、缺失、大小写、重复等值/异值、交错、解码名、空值及独立事务。
原始 reason/reference 保存但不比较；偏移、审计、持久化与其余宿主接口 HELD。
这是作者确定性夹具，不是正式随机数量。

minimal/ 保存三项单字段最小反例：`/?BaSkEt=one` 下，字面基线名称为
ARGS:basket，原版/修复为 ARGS:BaSkEt；模式基线不匹配，原版/修复匹配；
裸集合基线 TX.count=1，原版/修复为 2。count-admission.conf 移除追加后仍有
加载差异，因此另列未关闭问题。比较器有已知答案及负控，要求完整 48 文件，
--fixed 逐项列出 12 个 HELD，不把它们记作兼容。generate.py 仅保留初始五输入
构造；权威夹具是已提交的 13 输入文件，复现不重新生成。

修复后已有 target_update 131 测试通过；初次两项复数元数据失败已恢复并复测。
新增 468 组回归通过。库测试首次 327 通过、新单元夹具一项失败（原始 Request
未解析 URI）；修正为显式参数源后选定单元通过。未弱化旧断言。
干净容器锁定离线生产构建通过，日志 artifact `634a7c7c-5653-4b2d-ab72-c0b070ce27b6`，
归档哈希与 vendor 配置见英文账本。单元夹具修改不影响此生产构建证据。
最终 nightly fmt、完整库/workspace（含 §2.1）、受影响全 target Clippy
-D warnings、独立复验及 Safety 均待当前版本检查，不预记通过。

没有依赖、锁文件、公开 API、unsafe 块/函数/impl 或 C 代码变化。§6.2 不触发
新版本准入。参考 libmodsecurity 仅由验证程序链接。完整 §6.4 间接受影响清单：
Rust detector::detect_sqli、detect_xss，unsafe extern modsec_detect_sqli、
modsec_detect_xss，以及 detector_abi.c 中对应两个 C 桥。选择更多参数可到达
这些入口，切片同步借用、局部资源和不保留指针的不变量不变。项目没有 unsafe
impl。PCRE2 经原安全包装调用，第三方原生依赖不变。须由 Driver 路由第二
独立 Reviewer 和专职 Safety，在最终完整 head 逐项验证；普通测试不替代 Safety，
#1336 的 Safety 不因集成代码自动通过。

七项隔离差异不可访问，逐项关联、原输入接收和独立复验仍为 HELD。集合 count
正则加载另列；链、multiMatch、否定操作、TX/RESOURCE/头部更新、名称集合和
其他显式联合不扩大兼容声明。独立验证及后续集成随机范围仍开放；不自行批准或合并。

## 已公开 T-2787 新增范围

收到 artifact `adfb0919-4a65-4009-86e8-abdc29576433`（SHA256
`3b2006642db0125384e902fdaa33fcbe97e08dc8f4d7a99cffceb1b1041ef5f1`），
原发现版本为 da3a5173b552570f4a17e6f3c827643c5d0917cb。原独立报告不修改；
这里是实现者另行执行的测量，不代替独立修复验证。
运行 `bash verification/appended-args-semantics/t2787-followup/reproduce.sh`，
使用保留的公开 API 客户端，执行 12 个公开缩减用例及自选的顺序、交错、空值
三个区分用例；保存全部 stdout/stderr、命令及 URI/body。before 是 e6c6132b，
after 是 80c4e043。原版 stderr 含版本与未比较诊断；Rust stderr 的额外宿主读回
不声明与原版对应。两个独立事务均执行阶段 1–5。

e6c6132b 的追加重叠、ById 物理拼写已相同，但 ByMsg 字面量遍历仍不同：旧的
整体 pattern 调度覆盖了选择器局部次序。80c4e043b191833d491b36569ef40bcb5519b34d
修复通用优先级错误，并增加永久分组回归（顺序、拼写、重叠、未命中、空事务）。
修复后八个值/身份缩减用例和三个自选用例 stdout 相同且退出为零；三个名称
multiMatch 正例仍不同，负控相同，另列 T2794-NAME-MULTIMATCH-001 OPEN。
无追加的单字段反例表明其与追加所有权不同；轮次根因及修复仍 HELD。
之前七项隔离用例的关联仍 HELD，不把新公开用例当作那些用例的证明。

80c4e043 的全新容器无预热/sccache 锁定离线构建通过；归档 SHA256
`f965ba8ff61f29734b5c7a3dbd28cd789a14de2435764559b78093c8207a62d3`，
日志 artifact `cb9ca50c-9710-474d-a819-cb34a40aad22`。命令与 vendor 设置见英文。
e6c6132b 的 job4818 库328、target_update132、workspace（含 §2.1）、nightly
fmt、全 target Clippy 均通过；这不代替新调度代码的 job4823，结果在下文补记。
依赖及 §6.4 六项间接对象不变；独立复验、审查、Safety 仍待执行。

### 最终实现者检查（替代上文待执行项）

80c4e043b191833d491b36569ef40bcb5519b34d、锁定依赖、继承 GNU -D warnings：
干净离线构建通过；target_update 133 测试通过；workspace（含库328及
section_2_1_get_post_get_ruleset_is_transaction_local）通过；nightly fmt 通过；
`cargo clippy -p modsec --all-targets --locked -- -D warnings` 通过。
完整逐项命令、配置、日志 artifact 见英文同节；job-0000000000004823 退出为0，
状态 artifact `dfdf36a4-fe6d-4d61-90ee-53a99c552dae`。正常、边界、错误及已有回归
无弱化断言；468组配对回归仍通过。后续仅证据/文档/重放脚本变化，不影响引擎
检查有效性；新增脚本按文档 shell 入口另行实跑。独立复验、Safety、原隔离用例
关联仍 HELD，不声明兼容性证明；依赖与 unsafe 间接范围未扩大。

## 发布后同步主线

主线推进至 `f2487b672b79874205ccfd4354fa2d1fdec50e63`。
唯一文本冲突位于 evaluate.rs 的保留参数元数据逻辑。解决方案同时保留
追加选择器局部顺序与主线独立 ARGS 聚合上下文：存在追加上下文时优先使用，
否则维持 mixed/aggregate/legacy 回退。保留主线 #1336、JSON/form 聚合、
动作执行和 GEO 变更，不修改其断言或官方输入。新版本检查尚待执行，
上文历史结果不代表新 head。

清单修正：旧版“无项目 unsafe impl”仅适用于旧检出。
集成版包含 geo::GeoDatabase 的 Send、Sync impl。保守纳入间接受影响的
GEO 路径：安全方法 GeoDatabase::{open,lookup}、Drop::drop；
unsafe 声明 geo::{modsec_geo_open,modsec_geo_lookup,modsec_geo_close}；
crates/modsec/geo_abi.c 中对应三个 C 桥函数；GeoDatabase 的 Send、Sync
两个 unsafe impl。选择器变更可能改变传给 @geoLookup 的合法字节切片。
本次冲突解决未修改 GEO 契约、桥、布局或依赖。之前 detector 与安全 PCRE2
路径清单仍适用；原生 maxminddb/PCRE2/libinjection 是间接外部依赖，
不是新增项目 unsafe 对象。专职 Safety 须核对新完整 head 与扩展清单；
不沿用旧结论作为本版覆盖。本次同步未引入 Cargo 依赖变更。所有排除、
HELD 及独立验证范围保持开放。

## 当前主线集成（2026-12-18）

实际三方检查命令：`git merge-tree --write-tree 7648b3cd05e83987669bacace7368bce24d8428d 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b`。
退出码 1，临时树为 `390ebf2e7fc4106b56948d27c95619013fc90ad7`，仅 evaluate.rs 冲突。
`git merge --no-commit --no-ff 3fc87795dfa61f4c24bdc4fa395b46a9a764e99b` 确认该冲突。
解决保留两个独立分支：追加参数保留实际集合族与物理键名；GEO 保留主线规范
`GEO:` 前缀及实际键名。条件互斥（updated_argument_values 仅覆盖 ARGS/ARGS_GET/ARGS_POST）。
主线 compile.rs、GEO 测试、base64 转换修复及证据原样保留。没有新增依赖或更改
unsafe 对象/契约；上文扩展的直接/间接清单继续适用。新版本构建、测试、格式及
Clippy 待执行，不沿用历史检查为新版本结论。独立复验、Safety 及已有 HELD 范围仍保留。

集成检查已在源代码检查点 `6b1b622dfb440e8ae05fe84ebbe6e590f4044db8`
完成（随后的记录提交不修改受测源码或配置）。`clean=true` 容器禁用预热及共享
sccache，锁定依赖离线构建通过，证据 `ad607bcc-e92a-4b9a-a8e7-6a1b227357ee`；
初始离线 Cargo 源缺失及本地 vendor 解决方案保留于
`e7562f11-e110-4468-b31b-4b59acafe84f`，无需网络。

作业 `job-0000000000004840` 全部通过：
`cargo test -p modsec --test target_update --locked`（133 项通过）、
`cargo test --workspace --locked`、
`cargo run -p modsec --example three_transactions --locked`、
`cargo +nightly fmt --all -- --check`、
`cargo clippy -p modsec --all-targets --locked -- -D warnings`。
保留继承的 Cargo 设置。逐项原始日志、命令、版本及三方合并冲突证据的不可变
artifact ID 列于英文版本节，适用于相同范围。以上仅为实现者验证，不能替代独立
审查或 Safety 结论。此前隔离用例关联、未关闭 Gap 和排除范围继续为 HELD/OPEN。

## 与实际主线 805fc99e 集成（2026-12-18）

合入 `805fc99e3aa21e535d4261e0041a30a066767040`，源码检查点为
`e445ee80dccb0f8421d764870eae0aae48c25646`。唯一冲突是 evaluate.rs
保留元数据选择；同时保留主线普通 ARGS_POST 字典上下文及追加选择器优先级。
未修改 unsafe/FFI 契约、依赖或锁文件；前述 detector/GEO/Send/Sync 间接清单
仍适用，需独立增量审查，不声称 Safety 完成。

无预热、无共享 sccache 的干净容器执行 `cargo build -p modsec --locked
--offline --config /tmp/vendor-config.toml` 成功。源码 Git 归档解压到空目录，
依赖由锁定的离线 cargo vendor 提供，无网络或版本更新。源码归档 SHA-256：
`68959469480f5c54f4fa5b2fc20732debb97e9833e87d899c66db6c1f81a4ab4`。
构建及版本日志工件 `61816189-d907-464d-a507-e18bf767aed1`。

作业 `job-0000000000004870` 的 target_update 成功；workspace 因两个遗留
message_logging 断言失败：测试仍要求拒绝主线已支持的 ctl:ruleEngine On/Off
及 SecRule 用法。实际主线也包含相同旧断言。日志工件分别为
`5477b4c4-9c00-4d2d-8e50-0019d9fe21d5`、
`8bf863c8-2f75-4f03-9d69-38c035f4e4e6`。仅协调项目自有测试：保留非法值
拒绝断言，验证 SecRule DetectionOnly 不阻断但保留消息；未改官方输入或预期。
修正诊断中 Request 构造器字节串/字符串类型错误后，执行 `cargo test -p modsec
--test message_logging --locked --offline ctl_rule_engine`，四项通过。
workspace 剩余、示例、fmt、Clippy 等待下一作业，不能继承为通过。全部既有
OPEN/HELD 范围（含隔离用例精确关联及新 head 独立审查）保持不变。

### 集成检查完成

在 `6c049c841433be7563d59a0569a579b1c24d7c10`，任务
`job-0000000000004873` 的四项检查均以 0 退出，沿用 Cargo 设置，锁定且离线：

- `cargo test --workspace --locked --offline`：通过；原始日志
  `4dbdb003-0ab5-4c68-a834-fca30875b503`。
- `cargo run -p modsec --example three_transactions --locked --offline`：通过；
  日志 `29420144-2419-4687-b5ae-bd48756984fe`。
- `cargo +nightly fmt --all -- --check`：通过；空日志
  `363cc4ae-8f6e-4e9f-a47b-34bd49aa7783`。
- `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings`：通过；
  日志 `7b96198f-a746-44d0-bcc6-d770eaa06077`。

命令档案 `d1306163-9f37-4fe0-9f8b-4a4b80136bf7`；退出状态档案
`30f7f81e-0200-443e-b5f1-be6f80bad637`。仅替代上文待运行检查。干净构建证据
仍适用（其后代码差异仅为上述两个项目自编能力测试断言）。本次仅更新记录，
不改代码、测试或配置。实际主线刷新仍为
`805fc99e3aa21e535d4261e0041a30a066767040`。当前完整版本的独立审查、
原始反例关联及适用 Safety 放行仍为 HELD，不覆盖先前独立结论。

### 实际主线 078f0ec 合并

合并提交 `8d497f2c15c075825c152561573e1f6cf5785ecb` 纳入实际主线
`078f0ec1494956c34b8e8c3a90bbc59bb585ef80`（#1355 GEO 与 #1350 ctl）。
evaluate.rs 的唯一冲突保留追加参数物理名称、GEO 计数名称及两类重放条件；
compile.rs 自动合并。依赖与 unsafe 契约不变，之前的 GEO 间接原生对象清单仍适用。
受影响 target_update 测试 133 项通过，日志
`dc762195-4968-44f5-921d-0175a942319f`；nightly fmt 检查通过。
新集成版本 workspace、Clippy 与精确 head 原生组合夹具检查尚待执行。

此前原生组合任务 `job-0000000000004886` 因补充测试移动 PathBuf
（E0382）编译失败，未执行原生测试。原始记录
`bba92004-c8e3-48da-9ff1-b5809591a75f`。夹具改为借用路径删除文件，
并在每次加载规则前重新复制快照；不修改引擎或普通测试输入、预期。
独立审查、安全检查与先前隔离用例关联继续 HELD，未关闭差距保持开放。
