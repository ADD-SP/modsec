# SEVERITY-UPDATE-EFFECT-001 — 累积更新效果

状态：本 PR 修复；已记录本地成对观测及永久回归。

## 复现

原版为已安装的公开 ModSecurity 3.0.17，源码归档 SHA-256：
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。原版探针
源码、准确命令、环境和原始输出保存在 artifact
`24a2d1cd-ff11-4f9b-86a2-57503fb29736`（SHA-256
`77ac398562de3844b83e5d96b3b2becceab81b97759ba87664a82761395e54bc`）；恢复后运行
`/tmp/severity-native/run.sh`。该命令通过 pkg-config 编译公开 C++ 客户端，并对
物理输入 `/apple`、`/pear`、`/apple` 依次创建事务。无插桩、网络流量或真实数据。
精简配置及相同输入分别为 `SEVERITY-UPDATE-EFFECT-001-minimal.conf` 和
`SEVERITY-UPDATE-EFFECT-001-input.txt`。
仓库同时保存 C++ 探针、环境记录及未规范化原始输出，均以
`SEVERITY-UPDATE-EFFECT-001-native.` 为前缀。使用 `c++ -std=c++17`、
`pkg-config --cflags modsecurity` 和 `pkg-config --libs modsecurity` 编译，然后运行
`./client input.txt fixtures/*.conf`。

## 观测

原版接受精简配置；阶段调用返回 `1,1,1`。`/apple` 的规则 7101 保留严重度 7，
后续规则 7102 的实际消息为 `pear-before=2`。全新 `/pear` 读取 255，最后 `/apple`
与第一次一致。因此最后更新决定事件保留严重度，而所有更新值的最小值影响执行状态。
较大原始用例还测得相邻未更新规则仍保留 4；显式声明的 5 即使更新 2、7 仍保留 5，
后续读取仍为 2。

## Rust 回归

运行：
`cargo test -p modsec --test action_update paired_native_minimal_fixture_matches_update_effect_and_fresh_state`
。测试通过公开 Rust API 读取以上相同物理配置和输入，断言保留事件严重度、后续实际
消息、新事务初值和事务隔离。关联合成测试断言事件值保持 7，而更新 2/7 使后续值为 2。
Rust 测试工具的原始输出保存在 `SEVERITY-UPDATE-EFFECT-001-rust.raw.txt`。

范围仅限普通 `SecRuleUpdateActionById severity` 元数据更新；不推断链、非法值、默认指令
或其他动作行为。
