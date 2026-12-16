# T-1468 参与设计者：普通元数据消息实测

这是作者侧初始证据，**不是独立验证或验收**。未修改产品代码。
Rust 实测版本为任务 workspace.base / 实际检出 `31ae3aa5306ce46c75b8a64d642f028ca6510a20`。
来源：ADD-SP/modsec PR #774 公开评论 #7756330756，已保存 JSON。只使用该公开夹具及公开观察；先前归档下载失败，不依赖其私有内容。

## 范围与方法

128 个共享物理合成配置文件：ASCII `kiwi` / UTF-8 `🥝李`、LF / CRLF、原始 `nolog` / 独立 `log` 变体、末尾内部单引号不匹配 / 引号完整 / 尾随逗号 / 缺外部双引号。每个组合有四种后缀：带末尾换行 EOF、无末尾换行 EOF、后跟普通声明且 `msg:'next-pear'`、后跟普通声明且 `msg:next-pear`。无末尾换行的 nolog 内部引号夹具保留公开原文，并分别替换标签和行尾；额外换行变体明确测量该字节的影响。

两客户端接收相同的排序 shell glob，读取**同一物理文件**，不改写规则，每文件新建规则集。每次成功加载后依次创建两个独立 GET `/fruit` 事务；原生 HTTP 1.1，先 processURI(uri, method, version)，再 processRequestHeaders。Rust 使用 Request::with_uri(method,uri)，再 process_request_headers。未调用原生连接、头输入、请求体或日志阶段；仅有这些合成 method/URI 输入。原生公开 RulesSet.m_rulesSetPhases 索引 2 对应请求头阶段，Rust 库存将其标为 phase 1。消息使用已安装 rule_message.h 和 tx.m_rulesMessages、m_rule.m_ruleId、m_message、m_data；Rust 使用 messages()。无插桩，无参考库修改。

首轮有 64 个带换行/后继带单引号的配置；随后增加 32 个无末尾换行 EOF 对照和 32 个后继无单引号对照，客户端不变。最终输出包含全部 128 个；初轮较小输出另存，不累加计数。

## 实际观察

| 组别 | 原生接受 | Rust 接受 | 数量 |
|---|---|---|---:|
| 正常元数据 | 是 | 是 | 32 |
| 缺外部双引号 | 是 | 是 | 32 |
| 尾随逗号 | 否 | 否 | 32 |
| 内部引号不匹配，后继 msg 带单引号 | 否 | 否 | 8 |
| 内部引号不匹配，EOF 或后继 msg 无单引号 | 是 | 否 | 24 |

104/128 个接受类别相同，24 个不同。共同拒绝不等于拒绝原因等价。完整错误、逐例库存和消息均已保存。加载拒绝后不执行部分规则集。

原生在 EOF 接受不匹配 msg，并保留字面上的最后**双引号**。kiwi log 无末尾换行为 `6b69776922`；带 LF 为 `6b697769220a`；带 CRLF 为 `6b697769220d0a`。UTF-8 同样按原字节保留。nolog 注册 98641，但两个新事务均不保留消息；data 为空。成功加载时原生 processURI 和请求头返回值均为 1；双方均接受的配置中 Rust 返回 Ok(Continue)。

后跟普通声明且 msg 值带单引号，原生加载失败（Expecting an action, got next-pear...）。后跟 msg 值不带单引号的声明，则其整行被首条 msg 吞入：原生接受，仅注册 98641，不存在独立 98642 规则或消息。保留的 msg 是首个 `msg:'` 之后直至物理 EOF 的字面后缀，含两条声明的外部双引号和物理行尾。nolog 对应配置仍无消息。这里分别检查公开库存和事务记录，而非仅从加载返回值推测。

正常和缺外部引号对照在有后继时独立注册 98642，并保留其 `next-pear` 消息，不受首条 nolog 影响。64 个双方均接受的配置，在两个事务中具有相同的有序 msg/data 记录；这两个新事务未见状态泄漏。analyze.py 将每个原生成功配置的库存、准确 msg/data 字节与原始夹具比较断言，并检查两个事务；per-case.csv 保留所有逐例结果。

## 建议

不要仅按行容错或把不匹配引号裁成标签：这样会丢掉字面外部引号/换行，并错误注册后继规则。应为此元数据情形保留完整源流的 token 边界，覆盖 EOF 与后继普通声明，并保持正常引号、缺外部引号、尾随逗号的区别。回归需要断言保留字节及后继规则独立注册，而不只是接受结果。本建议仅适用于所测狭窄设计范围，不推断任意动作或全部引号语法。

## 环境、来源、命令与检查

environment.txt、modsecurity.pc.txt、native-ldd.txt 和 native-config.status 记录编译器、运行库、可选链接库及构建配置。已安装运行库报告 ModSecurity v3.0.17 (Linux)，pkg-config 报告 3.0.17；原生源归档 SHA-256 符合要求：`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。Rust 1.100.1、Cargo 1.100.1、g++ 14.2.0；附上未改变的 Cargo.lock。未增改依赖，因此无新版本发布时间准入集合。

检查了原生 Apache-2.0 LICENSE 和 Rust 工作区许可/来源声明。只读检查了本地上游 CHANGES 中的已发布公告标识，保存了原文及匹配列表；未联网更新或复现漏洞，不声明无安全问题。下载公开先前证据返回 artifact unavailable；本次局部检查依赖本地上游来源即可。未运行 cargo audit/deny，两者不是必需条件。

准确命令见 commands.sh；源码为 native.cpp、rust.rs、generate.py、analyze.py；完整规则字节在 fixtures/，含 fixture-hashes.txt。最终原生构建、执行均退出 0；锁定 Cargo 示例构建/执行退出 0；分析退出 0。分别保留 native-build.log 和 rust-build.log。没有测试过滤器，也没有运行或宣称测试套件、整个工作区构建、Clippy、格式检查或覆盖率；这是 scratch 配对探针，不是产品验收。没有提交、checkpoint 或 GitHub 写入。原生 stderr 原样保留，包含默认宿主告警与非确定性事务 ID；字节对照直接使用公开保留消息，不规范化 msg/data。

## 局限

仅测量普通末尾 msg 元数据及指定相邻声明对照。没有广泛畸形输入探索、语料测试、流量、网络、安全工作、插桩、生产 FFI 或产品修改。保存了原生 stdout/stderr、Rust stdout/构建 stderr、规则字节、散列、命令、客户端及环境，不含可执行文件。没有建立这些公开阶段返回值之外的 HTTP 结果、审计输出、其他阶段/变量/动作、规则删除或完全兼容性。本参与者证据不能代替后续修复所需的独立审查/验证。
