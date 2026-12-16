# Native literal GLOBAL count measurements / 原生 GLOBAL 字面量计数实测

Native-only collaborative design evidence for T-1601 / #825 comment 7759852444.
No Rust verification or independent-review claim. Unmodified public v3.0.17 API,
synthetic fruit labels, offline single-threaded process, pass/log only. No network
transaction, instrumentation, persistent-store configuration, or intervention API.

本材料为协作设计阶段的原生实测，不是 Rust 独立验证。使用未修改的公开
v3.0.17 API、合成果实标签、离线单线程进程，仅 pass/log。不发送网络事务，
不插桩、不配置持久化存储、不调用干预接口。

## Reproduce / 复现
Use the appendix A image with /usr/local modsecurity 3.0.17 and g++.
Run `./reproduce.sh`. `client.cpp` consumes argv[1] configuration and argv[2]
newline-delimited URI file; each line is a fresh transaction sharing the loaded
ruleset/engine, method GET, version 1.1. processURI argument order is URI, method,
version. processRequestHeaders is called once; retained m_rulesMessages are read
through public modsecurity/rule_message.h. No other lifecycle stage is called.

使用附录 A 环境，执行 `./reproduce.sh`。客户端两个参数分别为配置路径和
逐行 URI 输入；每行创建新事务，复用规则集/引擎。方法 GET、版本 1.1，
调用 URI 后调用请求头阶段，并读取公开保留消息。未执行其他阶段。

Original author literal: original.conf + original-inputs.txt. Reduced
counterexample with decimal/copy and numeric control: minimal.conf +
minimal-inputs.txt. Supplemental boundaries: absent/populated/empty/rebind.conf
with minimal-inputs.txt, separate client invocation for each configuration.
原始用例、缩减反例及各边界配置与输入均保留。各配置分别运行客户端。

## Observed / 观测
- Original accepts 2 rules, both markers fire on absent apple/pear.
- Minimal absent label marker fires; decimal MATCHED_VAR and TX copy are 0;
  MATCHED_VAR_NAME is GLOBAL:label; @eq 0 control fires.
- Absent apple/pear markers fire with decimal/copy 0 and empty scalar readback.
- Populated plum/grape markers fire with decimal/copy 1 and correct scalar values.
- Explicit apple empty, created using existing `%{TX.missing}` expansion, counts
  1 while scalar is empty; pear remains 1/grape.
- Rebind from fruitA to fresh fruitB changes both counts 1 -> 0; scalar values
  become empty. Retained copied decimal effects and message labels agree.
- Numeric @eq 0/1 controls agree. @eq 2 never fires in these fixtures.
- All measured URI and request-header API returns are 1. Raw outputs preserve
  message order, rule IDs, text, and data. No normalization was applied.

原始两规则均加载且缺失时均匹配。缺失计数/复制值为 0，已填充为 1，显式
空值也为 1。重绑定至新果篮后两计数归零。标量、复制值、消息标签及数字
控制结果见完整原始输出；@eq 2 始终不匹配。阶段返回值均为 1，未规范化。

## Setup boundary / 设置边界
setup-order-control/ preserves an initial unsuccessful setup form: initcol and
setvar on the same SecAction do not populate these GLOBAL labels. Correct
boundary fixtures split initcol and setvar into consecutive SecActions. This is
not evidence that populated counts are zero. No engine changes were made.
同一动作内 initcol/setvar 的初始设置失败记录单独保留；正式边界配置将它们
分开执行。不能将该初始设置误读为已填充计数为零；未修改原生引擎。

## Provenance and limits / 来源与局限
See environment.txt, source-check.txt, optional-components.txt, upstream-LICENSE.txt.
Archive SHA256 matches required f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50;
all archive src/ and headers/ files compared equal. Installed public runtime
reports v3.0.17. Source is OWASP ModSecurity release; license Apache-2.0.
Public advisory metadata was checked using the URL in published-advisories.json
(first API page only, not exhaustive). No advisory was reproduced or investigated;
this is an offline compatibility reference, not a production dependency.
No Rust dependencies changed; audit/deny not required or run. Production native
libmodsecurity usage is expressly outside scope. Not complete semantic coverage:
no other collections, storage backends, phases, unmeasured operators, or setvar grammar.
The native-only source artifact did not itself perform Rust verification; the paired Rust consumer and permanent regressions are recorded below.

## Rust paired consumer / Rust 配对消费者

On the author checkout, `cargo test -p modsec --test global_unconditional_count --locked` runs permanent positive, boundary, negative-family, fresh-rebind and retained-message assertions. The test `executes_the_same_minimal_native_config_and_uri_fixture` uses `include_str!` on exactly `minimal.conf` and `minimal-inputs.txt`; captured output is `rust.raw`. Recorded tool versions are in `rust-environment.txt`. The raw Rust observation for `/apple` is outcome `Continue`, marker ID 160100 with `count=0;name=GLOBAL:label;copy=0`, and numeric-zero control ID 160101. The other permanent tests assert absent, explicit-empty, populated and rebound counts, message text/logdata, `@eq 2` misses and TX-family rejection.

作者检出中运行 `cargo test -p modsec --test global_unconditional_count --locked`，执行正向、边界、其他集合拒绝、fresh rebind 与保留消息断言。`executes_the_same_minimal_native_config_and_uri_fixture` 通过 `include_str!` 读取与原生消费者相同的 `minimal.conf` 和 `minimal-inputs.txt`；捕获输出见 `rust.raw`，工具版本见 `rust-environment.txt`。`/apple` 的 Rust 原始结果为 `Continue`，标记 ID 160100 的计数为 0、名称为 `GLOBAL:label`、复制值为 0，数字零控制 ID 160101 也触发。其他永久测试断言缺失、显式空值、已填充及重绑定计数、消息与 logdata、`@eq 2` 未命中和 TX 集合拒绝。

源码与环境见所列文件；源码比较无修改。公告只查公开元数据第一页，非穷尽，
未复现或研究公告内容。原生库仅供离线参照，非生产依赖。本次未改 Rust
依赖。其他集合、存储、阶段、操作符及 setvar 语法均不在结论范围。Rust
前后结果与永久回归由实现作者保存。

## Decimal text controls / 十进制文本控制
text-{absent,populated,empty}.conf reuse the corresponding boundary and append
@streq 0, @streq 1 and @streq plum. Absent matches only 0; populated and
explicit-empty match only 1; plum never matches, even when scalar is plum.
All copies retain the decimal count. These are still fixed literal GLOBAL
counts, not a new variable family.
文本控制明确比较计数十进制字符串而不是标量：缺失匹配 0，已填充与显式空值
匹配 1，标量 plum 不作为计数字符串匹配。未扩展变量族。
