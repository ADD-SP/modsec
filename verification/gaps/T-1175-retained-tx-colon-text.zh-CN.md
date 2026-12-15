# T-1175 — 保留的普通规则文本中的 TX 冒号引用

状态：已记录实现与本地复现；等待独立审查。范围仅为普通 phase-1 规则的 message/logdata/tag 字段、合成 `fruit` 标签及 `pass,log`。

## 反例与对照

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:117501,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule REQUEST_METHOD "@streq GET" "id:117502,phase:1,pass,log,msg:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',logdata:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',tag:'fruit-%{TX:fruit}'"
```

第一条简单语句先设置 `TX.fruit`，后续匹配规则再求值保留文本。成对的冒号/点表达式测试引用；缺失的 `TX:missing` 测试空结果。POST 是 setter 不匹配对照：保留字段应为 `[cd]|[dd]|[md]` 和 `fruit-`。Rust 集成测试还使用新事务确认隔离及消息保留行为。

## 原版 v3.0.17 观测

未修改的本地安装由 `pkg-config --modversion modsecurity` 报告为 `3.0.17`。探针为 `T-1175-native.cpp`，原始输出为 `T-1175-native.out`，复现命令：

```sh
g++ -std=c++17 verification/gaps/T-1175-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1175
/tmp/t1175
```

两个用例均加载两条规则。GET 得到 `msg=[cpeard]|[dpeard]|[md]`，logdata 相同，tag 为 `fruit-pear`；POST 得到 `msg=[cd]|[dd]|[md]`，logdata 相同，tag 为 `fruit-`。探针仅发起本地合成请求，不涉及策略设置或安全场景。

## Rust 回归与边界

`crates/modsec/tests/retained_tx_colon_text.rs` 断言 phase-1 设置之后冒号与点形式的展开、缺失成员的空替换、新事务隔离及不匹配行为。运行：

```sh
cargo test -p modsec --test retained_tx_colon_text --locked
```

此范围内的实现让保留普通文本的 TX 冒号形式使用现有通用宏求值路径；不更改静态模板、不推迟现有动作时机、不添加未知变量回退，也不更改宿主 API。本记录不声称覆盖其他变量族或安全行为。
