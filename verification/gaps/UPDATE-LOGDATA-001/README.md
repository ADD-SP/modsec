# UPDATE-LOGDATA-001: SecRuleUpdateActionById logdata is a no-op

## English

**Finding (v3.0.17 baseline):** `SecRuleUpdateActionById <id> "logdata:..."` is accepted but does not replace the rule's declared `logdata` used for `m_data` or `RULE:logdata`. If the rule omitted `logdata`, its message has no data. This differs from message/tag/severity update behavior; do not merge declaration metadata with runtime update overlays.

The shared `rules.conf` is the minimal discriminating example. It has a pre-declaration update, a rule with declaration-time `logdata`, a TX assignment reading `RULE:logdata`, a downstream reader, and a post-declaration update. Distinct values prove both updates leave the declaration intact. C++ public API probe and Rust integration test consume the same file. Native uses the local unmodified ModSecurity 3.0.17 (`/opt/modsecurity-3.0.17`; `pkg-config --modversion modsecurity` reports 3.0.17), with no instrumentation and only a synthetic localhost fruit request.

Reproduce from repository root:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/gaps/UPDATE-LOGDATA-001/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-logdata-native
/tmp/update-logdata-native "$PWD/verification/gaps/UPDATE-LOGDATA-001/rules.conf"
cargo test -p modsec --locked --test action_update shared_native_fixture
```

Native observation: `load=2 error=`; public `m_data` is `declared=GET`, and the downstream public log is `read=declared=GET`; both before/after updates are ineffective. Rust asserts the same values and fresh POST transaction has no captured TX value or messages. The no-logdata test covers an omitted declaration; the explicit test covers update after declaration. Current task head build/test scope is separately recorded in PR.

## 中文

**发现（v3.0.17 基准）：** `SecRuleUpdateActionById <id> "logdata:..."` 会被接受，但不会替换规则声明的 `logdata`，因此不会改变 `m_data` 或 `RULE:logdata`。若规则未声明 `logdata`，其消息数据仍为空。这与 message/tag/severity 更新行为不同；不可混淆声明元数据与运行时更新层。

共享文件 `rules.conf` 是最小区分用例：更新先于规则声明；规则包含声明期 `logdata`；TX 赋值读取 `RULE:logdata`；后续规则读取 TX；另有声明后的更新。不同取值证明两次更新均不改变声明值。C++ 公共 API 探针与 Rust 集成测试使用同一文件。原生实现为本地未修改的 ModSecurity 3.0.17（源码 `/opt/modsecurity-3.0.17`；`pkg-config --modversion modsecurity` 为 3.0.17），无插桩，仅使用 localhost 合成 fruit 请求。

从仓库根目录执行上方命令。原生结果：`load=2 error=`；公开 `m_data` 为 `declared=GET`，后续公开日志为 `read=declared=GET`；更新前后均无效。Rust 断言相同结果；新建 POST 事务没有捕获值或日志。省略声明和显式声明后更新分别由永久测试覆盖。当前任务 head 的构建/测试范围另记于 PR。
