# T-1412 — `noMatch` 证据（第一阶段）

范围仅限无害的 `pear`/`apple` 标签及指定操作符。UNIT 夹具含三个直接操作行（`operators/noMatch.json`），它们不是 API 契约。SecLang 公开加载行为另行实测。

## 原版 v3.0.17 加载

`probe.cpp` 使用已安装的公开 C++17 `ModSecurity` 和 `RulesSet::load(const char*)` API。`pkg-config --modversion modsecurity` 返回 `3.0.17`，头文件位于 `/usr/local/include/modsecurity`。复现命令：

```sh
g++ -std=c++17 -Wall -Wextra -Werror -pedantic probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/noMatch-probe
/tmp/noMatch-probe > native-raw.txt 2>&1
```

`native-raw.txt` 为未修改的原始结果。每份独立小配置（`SecRuleEngine On` 加一条规则）中，规范无参数、混合大小写带参数、取反、普通带参数/无参数以及未知操作符控制的加载结果均为 `1`。此探针只测规则加载，不证明原版事务匹配、保留匹配项或日志标签行为。原版接受未知操作符是实测限制/控制，不证明它表示恒假。

## Rust 配对行为与边界

`crates/modsec/tests/unconditional_match.rs` 覆盖相同拼写/标签形式：支持的 SecLang 形式、一个及多个候选请求头值、非取反恒假、取反阳性控制和普通 pass/log 消息标签。预期只有取反规则 908 记录消息（`positive fruit`）；恒假规则 907 不记录。Rust 对畸形操作符语法及不支持语法沿用现有具类型加载错误。公开自定义 `Operator` 扩展 trait 通过 `Engine::load_with_operators` 按名称注册；它不是 SecLang 内建名称工厂，且没有独立的内建操作符工厂，因此不新增注册 API。

实现仅覆盖受支持目标求值器中的 SecLang `@noMatch` 和 `!@noMatch`；不支持目标及集合语义仍遵循既有求值器限制。本证据不主张完整 v3 兼容、其他 UNIT 操作、任意目标或原版事务一致性。原生探针源代码和原始结果保存在本目录，Rust 回归测试保存在上述集成测试文件。
