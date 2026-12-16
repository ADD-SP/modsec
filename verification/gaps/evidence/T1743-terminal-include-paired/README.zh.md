# T-1743 作者团队配对 §5.5 证据

参与设计成员 agent-4153；**不是独立复验**，没有修改产品或主仓库。实际检出并执行的 Rust 版本：修复前 `40053c237bb0751ea4a1d1b4020f764e2fd68432`，指定检查点 `037e4ad3961776b06065cf5853cccf32cf848ebe`。原版 v3.0.17 结果直接复用本人既有源码包 `98d51d25-d5a6-48b2-b88c-5c59ec83fc66`，未重跑原版，也未读取其他研究。

## 实测结论：Gap 仍开放

#878 公开评论 7766516036 的续行末尾 `msg:'bilberry-7!"`：原版有效消息 getter、宿主回调和保留消息都保留双引号，并在其后拼接**子文件结尾与所有祖先 Include 行结尾（由内到外）**。本检查点仅在子文件没有结尾字节时补入直接父层结尾。

| 输入 | 原版末尾字节（基准为 bilberry-7! 后的双引号） | 修复前 | 检查点 |
|---|---|---|---|
| 子 EOF，父 EOF | 无 | 一致 | 一致 |
| 子 EOF，父 LF | LF | 缺失 | 一致 |
| 子 EOF，父 CRLF | CRLF | 缺失 | 一致 |
| 子 LF，父 LF | LF+LF | 只有子 LF | 仍只有子 LF |
| 子 EOF，中间 EOF，根 LF | LF | 缺失 | 仍缺失 |
| 子 LF，中间 CRLF，根 LF | LF+CRLF+LF | 只有子 LF | 仍只有子 LF |

每个 Rust 版本均为 72 个成功组、5 个预期未知水果动作错误组、216 个新事务。修复前消息 getter/宿主/保留消息与原版一致 36 组；检查点一致 42 组，仍有 30 组不同（22 个嵌套、4 个 minimal、4 个 rich）。逐例精确十六进制和事务差异保存在 `*.comparison.tsv` 与 `*.differences.json`。这些不是内部表示差异，也未被计为兼容通过。

完整正确引号、直接文件、无 Include 的内存控制保持一致；此前有效标签、实际有序 logdata/TX 回读、物理声明位置保持。所有成功组阶段完成，第三次 PUT 与首次 PUT 一致。

### 与旧正向断言的真实矛盾

同一“子 EOF、父 LF”输入另由 `--assert-original-no-newline` 加载。`probe.rs` 保留原“不含换行”断言，未弱化：修复前返回 `62696c62657272792d372122`、退出 0；检查点返回 `62696c62657272792d3721220a`、该旧断言退出 101。原版 getter、宿主、保留消息实际也是后者。因此旧正向断言不符合该物理输入的原版结果；此故意失败不代表检查点在这个中心用例错误。独立执行的完整消费者未被该断言中止。

### 实际下游及错误

rich PUT 顺序规则 91401、91402、91403、91405、91404，标签 apricot、fig、grape、末尾 bilberry 标签、pear；数据 apricot、apricot-fig、apricot-fig、apricot-fig-pluot、apricot-fig-pluot。GET 为 91402、91403、91404，数据均 -fig。第三次 PUT 重复第一次。Rust 在请求头/体后直接 `tx_get("fruit")`，原版由后续 phase-2 pear 的真实 logdata 回读；未虚构原版公开 TX getter。

原版元数据来自公开 `RuleWithActions::msg(&tx)`，Rust 为 `RuleSet::rule_label`；两端分别记录宿主回调和保留消息。Rust 文件读取 receipt 字节逐一匹配共享夹具，文件模式消息物理路径/行与原版一致：minimal 行 2、rich included 子文件行 1、rich direct 行 6。内存 API 参考路径不同，内存来源位置未作相等断言，表格对应项为不适用。

5 个 fruitAction 输入均拒绝且不运行事务。Rust 文件模式为 `SourceError::RuleAt`，物理 unknown-fruit-action.conf，`LoadErrorKind::Unsupported`，第 2 行；内存为同类 LoadError。`diagnostic_range=None`，没有声称 Rust 提供列或范围；原版字符串给出物理子文件第 2 行和动作诊断，没有 Rust 强类型分类。

## 复现与分项记录

完整命令见英文 README 和 `run-rust.sh`。将包中 `native-study/` 恢复到 `/tmp/t1743-native-study` 即保留原绝对路径与原始字节；校验 `fixtures/SHA256SUMS`。在 `/tmp/t1743-pair/before` 与 `after` 分别检出上述精确 SHA，只在临时检出里增加 `probe.rs` 示例，运行：

```sh
bash /tmp/t1743-pair/evidence/run-rust.sh /tmp/t1743-pair /tmp/t1743-native-study/fixtures/manifest.tsv
python3 /tmp/t1743-pair/evidence/compare.py /tmp/t1743-native-study/native.stdout
```

两版本均使用独立全新 target、`cargo build --locked --offline -p modsec --example t1743_participating_pair`、`RUSTFLAGS='-D warnings'`，构建退出 0；消费者退出 0；Python 完整性、已知答案和配对检查退出 0，但明确列出兼容差异，不把差异算通过。旧无换行断言分别退出 0/101。Cargo.lock 完全相同且未修改；没有新增升级依赖。版本为 Rust/Cargo 1.100.1，原版 3.0.17。

工作区/单元/集成测试未运行；Clippy 未运行；格式检查未运行，不能从构建推断。首次 Rust 客户端用了默认连接/协议元数据，源码与原始成功结果留在 `initial-default-connection-inputs/`。最终客户端补齐与原版等效的回环字符串/端口和 HTTP/1.1 协议元数据，两边 Rust 重新构建执行，结论未变。Rust 公开调用是构造请求→process_connection→请求头→请求体；原版是事务→processConnection→processURI(uri, method, version)→请求头→请求体；未声称两端 API 形状完全相同。没有真实套接字或网络。

夹具可由 `generate.py` 在另一新建临时树生成，但必须让两端使用同一新 manifest，并重新测原版；不能把旧来源路径与新路径混比。比较脚本特意限制 receipt 路径为原临时根，搬迁需调整这个本地根检查。

## 范围与局限

包仅含源码（包括可编译 C++ 客户端源码）、夹具、命令/版本和原始结果，无可执行二进制、库、缓存或完整环境。英文 README 和原版 README 提供完整方法。仅本地惰性水果标签与 pass/log，无网络、破坏动作或插桩。

该证据需当前作者收入 Git、维护永久回归及双语 §5.5 记录；本成员不修改仓库或关闭 Gap，不代表更新后作者 head、当前主线或独立复验。普通空格、内存 Include、后续声明、响应/审计阶段、持久化及其他错误不在范围内。

本研究无产品/unsafe/FFI 改动。两版本产品差量是 Engine 末尾后缀处理增加的 35 行安全代码，未直接修改项目 unsafe 对象；实际变更字节到达标签及现有 observer 投递，已测得。**这不是独立 §6.4 证据，也不是“间接对象不受影响”的结论**；作者/Driver 仍须根据最终真实差量确定所有受影响对象。本研究未作安全测试。

原版来源/许可证/公告检查沿用原记录：本地发布包、源码、头文件、库身份及 LICENSE/SECURITY.md 已核对；没有完整本地公告库，未联网查询，不声称公告放行。没有新 Rust 依赖准入，未记录敏感配置或完整环境。
