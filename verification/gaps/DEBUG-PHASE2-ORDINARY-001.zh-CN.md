# DEBUG-PHASE2-ORDINARY-001 — level-4 phase-two ordinary diagnostics（四级日志：第二阶段普通规则诊断）

# DEBUG-PHASE2-ORDINARY-001 — level-4 phase-two ordinary diagnostics

## 范围与夹具

在未经修改的 ModSecurity v3.0.17 (local `/usr/local`, `pkg-config --modversion modsecurity` = `3.0.17`) and Rust `modsec` at `3a3486d00ccde80d42b29e52859b3c29a3849cb1`. 仅合成请求；隔离的 `/tmp/t1636` fixture. 共享规则文件（`rules.conf`）如下：

```apache
SecRuleEngine On
SecDebugLogLevel 4
SecDebugLog /tmp/t1636/debug.log
SecRule ARGS_GET:fruit "@streq apple" "id:731201,phase:2,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:731202,phase:2,pass,nolog"
```

三个事务依次为 `POST /x?fruit=apple`, `GET /x?fruit=pear`, `POST /x?fruit=apple`；每个事务均处理请求头并且只调用一次请求体/第二阶段。两条规则都是普通 `pass,nolog` 规则。第一和第三个事务匹配两条规则，第二个均不匹配。覆盖 fruit 匹配/未匹配、方法匹配/未匹配、规则顺序、重复和新事务。未发送外部请求，也未修改源码。

## 原始普通结果（排除时间戳和无关事务元数据）

未经修改的 C++ 客户端使用已安装的公开头文件/库及 `RulesSet::loadFromUri`, `Transaction::processURI`, `processRequestHeaders`, `processRequestBody`:

```sh
pkg-config --modversion modsecurity
# 3.0.17
g++ -std=c++17 /tmp/t1636/ref.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1636/ref
/tmp/t1636/ref
# tx1 phase2=1
# tx2 phase2=1
# tx3 phase2=1
```

诊断文件共 31 行。第二阶段普通求值顺序如下：

```
tx1: rule 731201 StrEq apple against ARGS_GET:fruit -> 1; rule 731202 StrEq POST against REQUEST_METHOD -> 1
tx2: rule 731201 StrEq apple against ARGS_GET:fruit -> 0; rule 731202 StrEq POST against REQUEST_METHOD -> 0
tx3: rule 731201 StrEq apple against ARGS_GET:fruit -> 1; rule 731202 StrEq POST against REQUEST_METHOD -> 1
```

每条第二阶段记录均关联相应事务 URI，且含 `[4]`；顺序与规则文件一致。观察范围仅限此夹具中的普通求值事件，不对每条规则的通用格式作声明。

Rust 永久回归测试： `cargo test -p modsec --test debug_log_level --locked` at the exact revision above; 9 tests passed. In `level_four_records_phase_two_ordinary_evaluation_only`, phase two records for the same rules and inputs are, in order: `731201:true, 731202:true, 731201:false, 731202:false, 731201:true, 731202:true`. Three distinct transaction IDs are asserted; phase-one calls precede phase two, and diagnostics are emitted only for evaluated rules. 此测试目标保留原有第一阶段覆盖。 Rust's phase-two records also retain the selected label in the transaction, phase, and rule fields without exposing input strings. 现有测试继续覆盖零级静默、允许的级别配置、观察器/消息行为及带类型的文件系统错误。`disabled_debug_level_loads_without_changing_rule_messages_or_host_delivery` 独立核实既有消息可见性（宿主警告投递）；诊断日志不充当宿主投递。

## 复现与边界

C++ 客户端与 Cargo 集成测试使用相同规则文本、规则 ID、合成事务序列及四级设置；每次运行均重新准备私有临时诊断文件。 C++ environment: `pkg-config --modversion modsecurity`, `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`. Rust: `cargo test -p modsec --test debug_log_level --locked`. 文件系统目的地为本地隔离路径。C++ 参照源码是仅调用公开 API 的临时测试程序，不是源码补丁。本次仅针对命中/未命中/重复/新事务进行比较，不构成广泛兼容性证明。未保留无关隐私字段。
