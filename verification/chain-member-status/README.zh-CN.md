# 普通规则链状态码的有限修复（T-2970）

首对红/绿测试为 `member_status::{fully_matched_status_only_member_contributes_437,unmatched_status_only_member_has_no_effect}`。
基线前者返回 403 而非 437，后者通过。`red.log`、`green.log` 保存首次结果；
基线为 `dec73c2b93e33a1a92050b6922a83998cacdfb9a`，修复为 `6d63512b0623ac54428054b97357c503185361be`。

## 设计

原版 v3.0.17 在子链完整匹配后，按叶节点到起始节点执行完整匹配动作。
`status` 是设置干预状态码的非阻断动作，不要求续链携带 `deny`。
因此从起始节点向下，第一个显式状态码优先；起始节点上的显式阶段默认
状态码也覆盖后代，但不覆盖起始节点自己的显式值。隐式 403 回退并非实际执行的默认状态动作。

编译器按源规则位置保存显式状态码，不再用续链共享的 ID 表示它。
对完整链，将优先状态码折叠到已有起始节点 Deny 中。不增加阻断动作，
不执行失败链，不修改事务级状态。私有默认元数据区分显式状态与隐式回退。
不修改公开 API、求值器、依赖、FFI 或 unsafe 契约；条件、生命周期及现有
FFI 调用均不变，无直接或间接受影响的项目 unsafe 对象。

## 证据与复现

`original.json` 完整保留上游原文件，SHA-256 为
`941922315483f677c22a9df012b0d2c8fac455a88c5f70fcac2f744549511af7`。
`observations.json` 汇总 #1419 的双方历史观测及修复后观测，完整归档引用和
源码版本见 `../gaps/CHAIN-MEMBER-STATUS-001.json`。
原例 1–3 的 Rust 状态由 403 改为 437，与原版一致。原例 4 仍为 Rust 200、
原版 437，其头部/TX 模式链匹配不在本修复范围。四条原始输入和预期均未修改。

16 个接受的缩减配置覆盖祖先优先级、显式/隐式默认、deny/block/pass、
起始/成员/后缀不匹配、100/599 边界和 200 转 403。四个 Rust 错误输入保护
既有加载报错，不声称与原版非法范围接受行为一致。永久回归还覆盖原例 1–3，
以及失败链后独立 deny 和 GET/POST/GET 事务隔离。

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test chained_rules member_status --locked --offline
python3 verification/chain-member-status/reproduce.py /tmp/status-probe
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/chain-member-status/original_pair.py /tmp/status-originals target/debug/modsec-reference-regression-replay
```

临时探针使用公开 API 和既有隔离运行器，不属于生产依赖或新的通用验证平台。
原例回放仅比较既有部分可观测契约，不代表完整兼容。原例 1–3 非空 Rust
错误日志预期仍待验证。跨规则状态持久化、重定向和其他链/消息语义未覆盖。
不宣称关闭 Gap 或达到 §2.2。各项检查与实测覆盖率另记于 `checks.json`。

探针自检：已知匹配 437 / 不匹配 200 通过；文件不存在或参数缺失返回 2；
畸形 `SecRule` 报加载拒绝且不输出状态记录。进程或编译故障由子进程检查报错。
