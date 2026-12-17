# 普通内存动作诊断（T-2482）

本文为作者对照，不是独立复验。基线为实际检出
`6fb0fd28dc78ca1c6f2b098913a84cd269dc5297`。
仅使用合成的被动独立 SecAction/SecRule 声明；不执行请求、不读取规则文件、
不使用 Include、外部流量、插桩或官方测试输入。
两端公开加载接口均直接传入标签 `fruit-label`。

## 结果与方案

- 完整列表中的 `id:pear` 两端均因 ID 拒绝。原版报
  `Expecting an action, got: id:pear,...`，Rust 报 `invalid id`。
  原版扫描器只识别数字 ID（`src/parser/seclang-scanner.ll:110`），
  因此不是语义不一致。两端保留标签及行号；措辞和 token 末尾列号只是附带差异。
- 逗号之前的 `phase:` / `status:` 两端均拒绝。原版指出失败动作后缀，
  Rust 原先丢弃 PEG 原因，只报 `invalid action list`。本次改进诊断信息：
  指出不完整动作并保留负载字节偏移；通过
  `LoadError::action_list_cause()` 及 `Error::source()` 提供
  强类型 `action_list::ParseError`。不承诺列号与原版相等。
- 无效 ID 转换现在通过 `rule_id_cause()` 和 `Error::source()`
  保留 `ParseIntError`，不改变 ID 显示文字。
  外层仍是 `SourceError::RuleAt { path: "fruit-label", source }`，
  内层分类仍为 `LoadErrorKind::Syntax`。
- 合法完整 pass/log 对照继续加载。新增 PEG 规则只在已拒绝后用于诊断，
  不改变合法语法、动作及现有末尾 msg/tag 恢复。

## 明确残留与下一步

`id:pear,phase:,pass,log` 和 `id:pear,phase:1,pass,log,msg:`
均被两端拒绝，但原版首要原因是最前面的非法 ID，Rust 则先在完整列表
解析阶段因后续缺值失败。这不只是措辞差异，本次未修复。
不能用 Rust 后续偏移推断原版首要原因。

缩减后的 `id:71001,phase:1,pass,log,msg:` 原版接受、Rust 拒绝，
属于另一语法接受差距。修改前应经公开元数据接口核对原版保留的消息字节；
本文不推断空消息执行行为。两个客户端和 §5.5 记录永久保留这些用例，
不把它们算作兼容通过。

## 复现、环境与限制

完整命令见同目录英文 README 的 Reproduction，两个版本使用相同命令。
原版 pkg-config 为 3.0.17，前缀 /usr/local，公开运行时为
`ModSecurity v3.0.17 (Linux)`。发布归档 SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。
仅使用未经修改的安装库和发布扫描器源码。
Rust 为 1.100.1 (20ddd0171 2026-11-25)，nightly rustfmt 为
1.12.0-nightly (cb1dc3302d 2026-12-11)。
继承 Linux GNU Cargo 的 `-D warnings`，没有依赖变更。

`native.out` 和 `rust-after.out` 保留全部 14 个对应输入与未经规范化的
强类型及显示原始输出。`rust-before.out` 是修复前最初四个 SecAction 观测；
扩展客户端另含 SecRule、缺少 status、独立缺 msg 和混合 ID/phase，
不声称扩展集已在修复前 Rust 上执行。

测试纳入已有 rule_origin 二进制，实质断言覆盖正常对照、标签、物理第 2 行、
负载偏移、强类型原因向下转换、非法边界和引号中的逗号。
phase1 目标包含 §2.1 GET/POST/GET 隔离回归。

§6.4 清单：没有直接或间接受影响的项目自写 unsafe/FFI 对象。
仅改变安全的 PEG/字符串/错误诊断路径，不改变编译规则、事务、依赖、
trait 安全或 FFI 不变量。不声称完整兼容性、随机覆盖、官方套件、
事务/日志对照或独立确认。
