# UPDATE-LOGDATA-001: SecRuleUpdateActionById logdata overlays omitted metadata

## English

**Corrected finding (v3.0.17 baseline):** A `logdata` action update supplies retained event `m_data` when the rule omitted a declaration; repeated updates resolve to the last value. Explicitly declared `logdata` remains authoritative. These are distinct declaration metadata and runtime event overlay semantics.

The shared `rules.conf` is the minimal discriminating example. It has a pre-declaration update, a rule with declaration-time `logdata`, a TX assignment reading `RULE:logdata`, a downstream reader, and a post-declaration update. Distinct values prove both updates leave the declaration intact. C++ public API probe and Rust integration test consume the same file. Native uses the local unmodified ModSecurity 3.0.17 (`/opt/modsecurity-3.0.17`; `pkg-config --modversion modsecurity` reports 3.0.17), with no instrumentation and only a synthetic localhost fruit request.

Reproduce from repository root:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/gaps/UPDATE-LOGDATA-001/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-logdata-native
/tmp/update-logdata-native "$PWD/verification/gaps/UPDATE-LOGDATA-001/rules.conf"
cargo test -p modsec --locked --test action_update shared_native_fixture
```

Native observation for this explicit-declaration control: `load=2 error=`; public `m_data` is `declared=GET`, and downstream public log is `read=declared=GET`; updates do not replace an explicit declaration. **Omitted-declaration counterexample:** the same C++ public probe with rule actions lacking `logdata`, an update before declaration (`first=%{REQUEST_METHOD}`), and a later update (`second=%{REQUEST_METHOD}`) reports `load=2 error=` and `message=fruit data=second=GET`. The event macro is evaluated at runtime (GET/POST input varies), and later update wins. Rust permanent tests assert this behavior and the explicit control; fresh POST transaction has no messages. Native source is unmodified local v3.0.17 (`pkg-config --modversion` 3.0.17); same probe source, no instrumentation, local synthetic fruit request. Reproduce omitted case by replacing rules.conf with the described omitted rule or use the captured source in `omitted.conf`; command remains the C++ command above. Current task head build/test scope is recorded in PR.

## 中文

**更正后的发现（v3.0.17 基准）：** 若规则未声明 `logdata`，`SecRuleUpdateActionById <id> "logdata:..."` 会为保留事件的 `m_data` 提供值；重复更新时最后一个值生效。显式声明的 `logdata` 仍优先。声明元数据与运行时事件覆盖层语义不同。

共享文件 `rules.conf` 是最小区分用例：更新先于规则声明；规则包含声明期 `logdata`；TX 赋值读取 `RULE:logdata`；后续规则读取 TX；另有声明后的更新。不同取值证明两次更新均不改变声明值。C++ 公共 API 探针与 Rust 集成测试使用同一文件。原生实现为本地未修改的 ModSecurity 3.0.17（源码 `/opt/modsecurity-3.0.17`；`pkg-config --modversion modsecurity` 为 3.0.17），无插桩，仅使用 localhost 合成 fruit 请求。

从仓库根目录执行上方命令。显式声明控制的原生结果：`load=2 error=`；公开 `m_data` 为 `declared=GET`，后续公开日志为 `read=declared=GET`；更新不会覆盖显式声明。**省略声明的反例：** 同一 C++ 公共探针使用规则未声明 `logdata`、声明前更新 `first=%{REQUEST_METHOD}`、声明后更新 `second=%{REQUEST_METHOD}`，输出 `load=2 error=` 和 `message=fruit data=second=GET`。事件宏运行时展开（GET/POST 输入可变），后更新优先。Rust 永久测试断言该行为及显式声明控制；新 POST 事务无消息。原生源码未修改，为本地 v3.0.17（`pkg-config --modversion` 为 3.0.17），同一探针、无插桩，仅本地合成 fruit 请求。省略规则源见 `omitted.conf`；使用上方相同 C++ 命令复现。当前 head 构建/测试范围另记于 PR。
