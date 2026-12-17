# 混合引号数值元数据投影

T-2531 / T2525-002，基线为主线 #1215：
`901da338e7d8ace8532e1ffa60626dd44b8ca4f6`。

## 设计与结果

两个编译路径用另一个元数据字段是否存在来限制首个裸数值字段的更新。
原版 `src/actions/accuracy.cc`、`maturity.cc` 各自更新自己的字段；扫描器
`FREE_TEXT_QUOTE` 裸数值 token 消耗后续无单引号的源码。因此首个裸字段
应独立更新自身（包括覆盖同名的早先带引号值），不清除另一个字段。
后续裸条目仍作为操作数文本。生成式识别、加载接受/拒绝及物理源码处理均不变，
没有针对 ID、水果标签或测试文件的特殊逻辑。

原始六例 072–074、087–089 在修复前均复现：原版记录 7/3，Rust 为 7/0 或
0/3。修复后六例均一致。`evidence/` 永久保存原输入及双方原始输出；数值对
已经最小化，后续裸标签声明用于验证保留规则及换行变体。
共享的 `message_logging::numeric_following_message` 模块永久覆盖两种顺序、
同名覆盖、带符号/最大值、错误值、被消耗的后缀、保留消息及 logdata/tag/rev/ver/
severity，以及 HEAD/GET/HEAD 事务隔离。旧混合数值断言由 7/0 校正为实测 7/8，
其他断言不删减，既有加载及数值回归入口保持不变。

确定性矩阵共 **334** 例：原有 142 个原样输入及 192 个普通对照（两条编译路径、
16 种数值写法、三种后缀、LF/CRLF）。基线 **226 一致、108 不同**；修复后
**288 一致、46 不同**。原版两次均接受 197 例。所有条件规则一致，包括 #1215
修复的 89 个加载差异。62 个投影差异全部修复。剩余 46 个既有 **SecAction
物理源码分界**差异已登记 **T2531-001**：Rust 仍执行原版消耗掉的 nolog/msg:peach
后缀，或接受原版拒绝的裸 maturity 后接带引号 accuracy。它们不算通过，不宣称
修复，也没有从证据中删除。SecAction 独立终结形式的两种混合字段顺序均一致。

## 复现与证据

```sh
bash verification/mixed-numeric-projection/reproduce.sh /tmp/t2531
python3 verification/mixed-numeric-projection/summarize.py /tmp/t2531
```

真实公开客户端调用原版 RulesSet::load/事务及 Rust Engine::load/事务。
仅离线合成水果标签 pass/log 规则，不用官方/CRS 输入，不做随机测试、外部流量、
插桩或修改原版。每个接受的规则集复用于三个独立事务。原版保留完整日志，Rust
保留完整 RuleMessage 调试输出。规范化比较加载结果/保留规则数、按顺序的事务、
方法、ID、消息、logdata、数值字段；有完整 Rust 记录时再比较 tags/revision/version/
severity。Rust 缺省文本/严重度映射为原版空文本/零，仅用于日志对照。不比较诊断措辞、
时间戳、生成 ID 和原版源码上下文，原始输出不变。永久测试另外断言完整保留元数据。
原版请求头完成结果保存在原始输出中，Rust 断言 Continue；没有配置干预。

原始矩阵及初始检查日志归档：`6ef4e4c2-14c8-4223-8508-8b59f0bd2be8`
（`T2531-baseline-fixed-raw-and-checks.tar.gz`，SHA-256
`e96484a43a65920194c24d2b35ac5c5fdce1cb9a48179598e51eb8d69975254d`）。
包含全部输入、双方原始输出、规范化记录、环境、命令日志和原版链接信息。
修复后观测绑定 `eeba9bf825752a9c20dd5d44ee66cd808d08a670`；之后仅更新文档、
保存证据及补充汇总器元数据比较。

原版运行时/pkg-config 3.0.17，使用未经修改的 /usr/local 库及
/opt/modsecurity-3.0.17 发布源码；压缩包 SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
Rust/cargo 1.100.1，Debian C++ 14.2.0。继承 Cargo 的 -D warnings 配置，
不覆盖 RUSTFLAGS，不改变依赖或锁文件。

## 检查与局限

源码等价版本 `eeba9bf825752a9c20dd5d44ee66cd808d08a670` 初始检查：

- `cargo test -p modsec --locked --lib --test message_logging --test default_action_groups --test rule_origin`：303 + 214 + 56 + 138 通过；两个既有默认动作测试忽略。库子进程检查也通过。
- `cargo test -p modsec --locked --test phase1`：109 通过，含 §2.1。
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`：通过。
- nightly 格式检查及精确最终 head 干净锁依赖构建分别见 PR 凭证。

没有新增 API、依赖、FFI、unsafe 或 unsafe 契约变更。§6.4 直接及间接受影响的
项目自写对象清单为空。数值标量赋值不改变 detector/header bridge 的所有权、长度、
生命周期、索引、线程 trait 或不变量。这只是影响清单，不是对无关对象的 Safety 放行。

证据限于普通兼容性，不代表完整元数据/扫描器一致性、SecAction/default 物理源码分界、
Include/组合来源、转义引号完整性、官方全集完成或引擎完全正确。T2525-002 仍待独立
主线集成复验后关闭。
