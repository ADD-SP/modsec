# TX-ASSIGNMENT-ESCAPED-EQUALS-001 — escaped ordinary RHS admission

- **Category / 类别:** missing capability / 功能缺失.
- **Status / 状态:** open; independently reproduced by author, not repaired or independently reverified / 开放；作者直接复现，尚未修复或独立复验。
- **Found at / 发现版本:** `cf2d72fee038c890248eb7a83ab5e509c3816959` (T-2497).
- **Scope / 范围:** local ordinary TX fruit label assignment in SecAction or standalone SecRule, using public APIs and no rule chains / 本地普通 TX 水果标签赋值，公共接口，无规则链。

## Minimum physical input / 最小物理输入

```apache
SecRuleEngine On
SecAction "id:249701,phase:1,pass,nolog,setvar:'TX.trace=lychee\=rambutan'"
SecRule REQUEST_METHOD "@streq GET" "id:249702,phase:1,pass,log,msg:readback,logdata:'[%{TX.trace}]'"
```

Native 3.0.17 accepts the rule and preserves **both** the backslash and equals in TX.trace and later logdata: `lychee\=rambutan`. Rust returns a typed load error containing `unquoted equals in ordinary TX setvar literal value`; no transaction can be created. The same difference occurs with an ordinary GET SecRule assignment instead of SecAction. / 原生接受并在 TX.trace 及后续 logdata 中保留反斜杠与等号；Rust 返回带类型的加载错误，无法创建事务。以普通 GET SecRule 赋值替换 SecAction 时亦存在同样差异。

The unchanged helper `compile.rs::ordinary_tx_literal_has_extra_equals` rejects every RHS equals, including this native-admitted escaped spelling. Reading released source `src/parser/seclang-scanner.ll` lines 461–462 and 744–759 shows distinct free-text escape alternatives; this does not justify admitting **unescaped** second equals or every escape shape. No production fix is included. / 未修改的辅助函数拒绝所有 RHS 等号，包括此原生接受的转义形式。官方发布词法源码有独立转义分支；这不说明应接受未转义第二等号或所有转义形式。本次不含生产修复。

## Evidence / 证据

Full paired bundle, commands, environment, exact source version and raw results: artifact `8110069a-8b91-47a7-b51b-37e4d256d633`, SHA-256 `942705e450279c4d930d5f5e136af60f65f9c86e6e9742acf229cd0465baa555`. `fixtures/action-escaped-extra.conf` and `fixtures/rule-escaped-extra.conf` are the complete measured fixtures, with the additional seed and phase 3/5 readers retained. Each native fixture reuses a loaded ruleset for GET/POST/GET, with all five phase returns 1, no intervention, host TX readback and ordered later logs; fresh repeats are stable. Rust rejects both. Their six native transaction observations are excluded from the 24 agreeing paired transactions. / 材料含全部配对程序、命令、环境、精确源码版本及原始输出。实测完整夹具另含种子与第三/第五阶段读取规则。每个原生夹具复用规则集运行三个独立事务，五阶段返回 1、无干预，读取与有序日志在重复运行中稳定；Rust 均拒绝。其六个原生事务不计入二十四个一致配对事务。

Reproduce with the bundle README commands: compile native public client with `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native`; build external Rust client with `cargo build --offline --locked --manifest-path client/Cargo.toml`; run `python3 generate.py; python3 run.py; python3 assert_results.py`. The assertion script intentionally retains this known difference, not a conformance pass. Appendix A archive hash and native runtime both match. / 按材料说明复现。断言程序明确保留该已知差异，不将其标为兼容通过。源码包哈希及原生运行时均符合附录 A。

Related: [TX-ASSIGNMENT-EXTRA-EQUALS-001](TX-ASSIGNMENT-EXTRA-EQUALS-001.md). This is **not** asserted to be the exact unavailable initial fixture in #1186 comment 7816780056. No introduction/regression attribution. No official input, chain, general escaping, default/update action, audit serialization, random acceptance or safety claim. / 关联未转义等号记录，但不声称是公开评论中无法取得的精确初始夹具。不归因引入版本或回归，不涵盖官方输入、链、通用转义、默认/更新动作、审计序列化、随机验收或安全结论。
