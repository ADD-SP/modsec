# SEVERITY-UPDATE-EFFECT-001 — cumulative update effect / 累积更新效果

Status: fixed in this PR; paired local observations and permanent regression recorded.
状态：本 PR 修复；已记录本地成对观测及永久回归。

## Reproduction / 复现

Native baseline: installed public ModSecurity 3.0.17, verified source archive
SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Native probe source, exact commands, environment and raw outputs are preserved in
artifact `24a2d1cd-ff11-4f9b-86a2-57503fb29736` (SHA-256
`77ac398562de3844b83e5d96b3b2becceab81b97759ba87664a82761395e54bc`); restore
and run `/tmp/severity-native/run.sh`. The native command compiles its public C++
client with `pkg-config --cflags --libs modsecurity`, then runs all fixture configs
against the physical `input.txt` (`/apple`, `/pear`, `/apple`). No instrumentation,
network traffic, or non-synthetic data. The exact minimized config and shared input
are `SEVERITY-UPDATE-EFFECT-001-minimal.conf` and `...-input.txt`.
are also preserved in the repository as `SEVERITY-UPDATE-EFFECT-001-native.cpp`,
`...-native.environment.txt`, and `...-native.raw.txt` (unnormalized outcomes).
The reproduction compiles with `c++ -std=c++17 $(pkg-config --cflags modsecurity)`
and `$(pkg-config --libs modsecurity)`, then runs `./client input.txt fixtures/*.conf`.

原版：已安装的公开 ModSecurity 3.0.17，源码归档 SHA-256 如上。原版探针、命令、
环境和原始输出保存在上述 artifact；恢复后运行 `/tmp/severity-native/run.sh`。
该命令使用公开 C++ 客户端及 pkg-config 编译，并对同一物理输入依次创建事务。
无插桩、网络流量或真实数据。
仓库同时保留原版 C++ 探针、环境记录和未规范化原始结果（文件名
`SEVERITY-UPDATE-EFFECT-001-native.*`）。使用 `c++ -std=c++17` 和
`pkg-config --cflags --libs modsecurity` 编译，之后运行
`./client input.txt fixtures/*.conf`。

## Observation / 观测

For the minimal fixture, native v3.0.17 accepts the config; phase calls return
`1,1,1`. `/apple` retains rule 7101 severity 7, while later rule 7102's actual
message is `pear-before=2`. Fresh `/pear` reads 255; final `/apple` repeats the
first result. Thus the final update controls retained event severity while the
minimum of all update values affects execution state. The larger original fixture
also measured adjacent untouched rule severity 4 and explicit declared severity
5 remaining retained despite updates 2 then 7; its subsequent reader still saw 2.

最小用例中原版接受配置；阶段调用返回 `1,1,1`。`/apple` 的规则 7101 保留严重度
7，但后续规则 7102 的实际消息为 `pear-before=2`。全新 `/pear` 读取 255，最后
`/apple` 与第一次一致。即最后更新决定事件保留值，而所有更新的最小值影响执行状态。
较大的原始用例还测得相邻未更新规则仍保留 4，显式声明 5 即使更新 2、7 仍保留 5，
后续读取仍为 2。

## Rust regression / Rust 回归

`cargo test -p modsec --test action_update paired_native_minimal_fixture_matches_update_effect_and_fresh_state`
loads these exact physical files through the public Rust API and asserts event severity,
the actual later message, fresh transaction state and transaction isolation. The
related synthetic test checks explicit event severity remains 7 while updates 2/7
make the later read 2. Exact raw test-harness output is preserved in
`SEVERITY-UPDATE-EFFECT-001-rust.raw.txt`.

Rust 测试使用公开 API 加载完全相同的物理文件，并断言事件严重度、后续实际消息、
新事务状态和事务隔离；相关合成用例验证事件严重度仍为 7，而更新 2/7 使后续读取为 2。

Scope: ordinary `SecRuleUpdateActionById severity` metadata only. No claims about
chains, invalid-value behavior, default directives or unrelated actions.
范围仅为普通 severity 元数据更新；不对链、非法值、默认指令或其他动作作结论。
