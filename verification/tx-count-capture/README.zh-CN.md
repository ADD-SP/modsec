# TX 计数捕获兼容性（T-2851）

## 范围与设计

本次有限修复针对已经接受的命名 `&TX:key` 普通正则捕获路径，不修改计数目标
更新或计数操作符准入。`RuleCondition::TxCount` 过去仅调用 `Regex::is_match`，
丢弃捕获范围且忽略运行时正则操作数展开。现在复用 `match_regex_operand`，保留
拥有所有权的变换后十进制计数作为捕获主体，在取反、元数据和动作之前发布成功
捕获组。原版在正则取反拒绝规则或后续规则链失败时也发布捕获；未匹配的可选组
保留旧值。

原 Gap 仍为 **OPEN / 部分修复，等待独立复验**。现有编译限制仍明确拒绝 TX
计数 `multiMatch`。原版接受且发布各成功轮次的元数据/动作，保存的五个轮次夹具
仍为真实差异，不计通过回归。试验性求值器已撤销，而非在未完整设计调度时静默
接受规则。覆盖规则链单轮计数捕获发布；不认证任意链动作、审计/存储、阻断动作、
时间、并发或其他宿主 API。

## 输入、来源和观测

- 固定基线：`ebf56700fc911c6e59ed9756e267a952526f665f`。
- 捕获实现：`f13165546cef25aa06f75a3b0b19e4fc0db2f35b`。
  后续仅测试/文档修改保留相同引擎源码。
- `inputs/original.conf` 与 PR #1373 的
  `verification/regex-count-admission/exploratory/tx-capture.conf` 字节一致。
  原版输出 `0|0|0`；基线 Rust 输出 `0||`。
- `before/` 保存固定基线的两端结果；`after/` 保存捕获修复后的两端结果。
  未删除原始失败记录。
- `generate.py` 仅重新生成 17 个普通合成变体，不修改原始、链、空范围和错误夹具。
  规则 ID、成员拼写和值均有变化。
- `provenance.txt` 保存白名单环境元数据、编译器版本、pkg-config 和官方归档哈希。
  原版 stderr 保存运行时 `ModSecurity v3.0.17 (Linux)`。使用附录 A 未修改原版
  安装及其公开 API，无源码补丁、插桩、外部流量、凭据或钩子。Rust 仅调用公开 API。
- 作者范围内对照：**19 文件对，51 事务，2 拒绝对；范围内零差异**。覆盖缺失/
  存在空值、大小写/键/值变体、旧捕获/无旧捕获、变换后/空捕获主体、动态操作数、
  正则成功/失败/取反、可选组、链失败时捕获发布、第二阶段读回。
- 完整重放单列 **失败：五个 TX 计数 multiMatch 加载差异**，原版接受而 Rust 拒绝。
  这些差异早于本修复存在。

实际任务客户端输出 `LOAD`、`TX`、`CALL`、阶段返回、`KEEP`、`META`、
`TXREAD`、`IDENTITY`，以及原版独有的 `INTERVENTION` / `REASON`，**没有
`COUNT` 行**。任务本地比较器处理每一行，未知字段（包括未来 `COUNT`）直接失败。
按事务比较各自有序的回调、保留消息、元数据和读回流；两客户端元数据交错位置不同，
规范化为独立有序流。要求阶段成功、原版干预查询为空、本地所有权检查成功。
检查 Rust Continue 结果，但不声称比较所有干预宿主 API。保留而明确排除原版
`REASON` 诊断措辞/引用行，不认证其中语义。Rust 本地检查事务令牌关联，原版检查
记录所有权。

错误输入按具体原因配对：非法正则与不完整 setvar 赋值，均不得执行事务。
Rust 回归另检查 `LoadErrorKind::Syntax`、源码第 1 行和操作数诊断，仅修复错误
操作数后要求加载/执行成功。原版空赋值 EOF 第 2 行与 Rust 第 1 行属于内部位置
差异，不要求一致。不声称随机数量、独立复验、完全兼容或所有宿主行为一致。

比较器回归命令：
`python3 -m unittest discover -s verification/tx-count-capture -p test_compare.py`。
五项测试使用保存的**实际客户端输出**，修改/删除每个共有字段，拒绝阶段/干预/关联
变化和未知行，并检查两种对应错误以及跨类别/无关拒绝失败。此证据取代本任务原先
共享前缀比较器证据。

## 复现

在仓库根目录且已安装附录 A 环境：

```sh
OUT=/tmp/t2851-paired bash verification/tx-count-capture/reproduce.sh
python3 verification/tx-count-capture/compare.py /tmp/t2851-paired
# 五个未解决加载差异仍存在时，以下命令应失败：
python3 verification/tx-count-capture/compare.py /tmp/t2851-paired --include-outstanding
cargo test -p modsec --test request_count --locked --offline tx_capture::
```

`SOURCE_ROOT` 指定固定 Rust 检出，`WORK` 指定私有客户端构建目录。基线证据将固定
基线的未修改 `git archive` 恢复到 `/tmp/t2851-baseline`，然后使用相同脚本和
`SOURCE_ROOT=/tmp/t2851-baseline WORK=/tmp/t2851-baseline-probe`、`OUT=.../before`。
URI 顺序是 `/`、`/garden?petal=Rose`、`/`，同一规则集的独立事务。两端输入一致。
比较器为任务本地失败关闭实现（共享准入比较器不变），明确区分修复范围和未完成范围；这是有限作者检查，
不是已批准的正式随机验证工具。

## 分项检查记录

保留继承的 Cargo 设置及锁定/离线依赖，不覆盖 RUSTFLAGS，不运行 `cargo clean`，
保留原预热 target。测试归入现有 `request_count` 二进制，各测试名称仍可单独选择。

| 检查 | 版本/配置及命令 | 结果 |
|---|---|---|
| 干净受影响构建 | `f13165546cef25aa06f75a3b0b19e4fc0db2f35b`，隔离 `clean=true`、无预热/共享 sccache；`cargo build -p modsec --locked --offline --config /tmp/t2851-vendor-config.toml` | 通过；产物 `75744a8c-7170-4bc7-914b-4010700f5bf2` |
| 正常/边界/错误定向回归 | 同一引擎源码及最终分组测试；`cargo test -p modsec --test request_count --locked --offline tx_capture::` | 4 通过，189 过滤 |
| 作者两端重放 | 同一引擎源码，上述脚本和范围内比较器 | 通过：19 文件对/51 事务/2 拒绝对；完整重放因五个未完成输入而失败 |
| 完整受影响测试/库/workspace/§2.1/fmt/Clippy | 最终检查点作业，分别保存命令和结果 | 待执行 |

干净容器最初缺少离线 registry 条目，首次构建未执行。通过
`cargo vendor --locked --offline` 从开发镜像提供未修改的锁定依赖，成功重试只使用
源替换配置，不修改参数或依赖。这是真实无缓存受影响代码构建，不复用默认预热 target。

## unsafe / FFI 影响清单

生产修改对象：安全函数 `modsec::evaluate::request_headers` 中的 TX 计数正则分派。
新增可达调用复用安全的 `modsec::evaluate::match_regex_operand`、
`modsec::regex::Regex` 捕获方法、`modsec::state::TransactionState::set_bytes`。
捕获和主体拥有所有权，无裸指针、生命周期扩展、析构或 Send/Sync 修改。没有新增或
修改项目 unsafe 块/函数/impl。未修改的第三方 PCRE2 依赖最终调用 FFI，已标明此
间接后端供独立 Safety 影响评估。项目既有 geo/detector FFI 分支和契约未改，未新增
对其调用。本清单不是独立 Safety 结论，也不豁免 §6.4。
