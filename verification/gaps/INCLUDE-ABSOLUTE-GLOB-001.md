# INCLUDE-ABSOLUTE-GLOB-001

## Scope and status

This §5.5 record tracks restoration of absolute local `Include` wildcard
expansion. The regression was reported after nested wildcard support: an
absolute configured CRS include such as `/opt/owasp-crs-4.31.0/rules/*.conf`
was rejected with “Include wildcard paths support only relative normal
components.” The full CRS load is not claimed here; the separate detector load
has an existing unsupported-operator limitation.

## Reproduction and evidence

Permanent benign fixtures exercise both an absolute leaf pattern and an
absolute nested-directory-plus-leaf pattern, with deterministic path ordering
and the actual ordered logged rule IDs. They use synthetic labels `apple` and
`banana`, local temporary directories, and public `Engine::load_file` APIs.
The tests are in `crates/modsec/src/sources.rs`:

- `expands_absolute_leaf_wildcard_in_sorted_rule_order_and_logs_ids` loads
  `rule-?.conf` and checks rules/logs `[8823, 8824]` and labels
  `fruit-apple`, `fruit-banana`.
- `expands_absolute_nested_wildcard_in_sorted_rule_order_and_logs_ids` loads
  `apple*/pear/rule-?.conf` and checks rules/logs `[8821, 8822]`.

Both tests load only synthetic benign rules and perform only synthetic local
transactions. The opt-in `crs_startup_syntax` integration probes the supplied
CRS tree for loading only; it is not a complete CRS compatibility test.
The participating designer's independent native-only measurement used the
unmodified installed v3.0.17 `RulesSet::loadFromUri` public API and an isolated
synthetic fixture (report artifact `16675800-7b41-4543-980d-b9adb771aeb5`,
SHA-256 `c0c7fc040ce0d33207deee1b90d8ecded995d0a45172315be06d5405dde95da1`).
Absolute leaf and nested patterns each yielded `LOAD 2` and actual retained
message IDs in apple-then-pear order, consistently across three runs despite
creating pear first; explicit reverse Include controls retained reverse order.
Relative controls agreed. Both unmatched absolute patterns returned `LOAD -1`
with a diagnostic at top-level config line 3. This supports native acceptance
and ordering for the tested synthetic ASCII fixtures, not arbitrary filesystem
ordering. The reproducible client and fixture generator are in that artifact;
native executable artifact: `9dcac910-f8c4-4ac9-baaa-f6b2eaf24ba9`. This is a
designer's native result, not independent Rust verification.

At original affected checkout
`69bafc370cb8c26bbc035803afc4185c97f3cfb8`, the reported configured absolute
CRS wildcard failed with “Include wildcard paths support only relative normal
components”; the earlier setup plus 27 absolute wildcards reached subsequent
parsing. Current Rust behavior has permanent synthetic tests; independent
current-head Rust review remains requested.

## Resolution

The source expansion implementation now matches absolute patterns component
by component from the filesystem root, while retaining sorted directory
entries and the existing relative-path behavior. It performs no shell or
environment expansion; unmatched patterns and unsupported path components
remain errors associated with the Include source span.

## 中文说明

本 §5.5 记录跟踪绝对本地 `Include` 通配符展开的恢复。嵌套通配符功能
之后出现回归：绝对配置路径（例如
`/opt/owasp-crs-4.31.0/rules/*.conf`）被错误拒绝，并报告仅支持相对普通路径
组件。此处不宣称完整 CRS 加载；独立 detector 加载仍有既存的未支持操作符
限制。

永久合成夹具分别覆盖绝对叶子通配符和绝对嵌套目录及叶子通配符，验证确定的
路径顺序及实际日志中的规则 ID 顺序。夹具使用合成标签 `apple` 和 `banana`、
本地临时目录及公开 `Engine::load_file` API，位于
`crates/modsec/src/sources.rs`。仅对合成规则执行本地合成事务。可选
`crs_startup_syntax` 集成测试仅加载随附 CRS 树，不代表完整 CRS 兼容性。
参与设计的成员使用未修改的 v3.0.17 `RulesSet::loadFromUri` 公开 API，独立
测量了隔离合成夹具（报告 artifact：
`16675800-7b41-4543-980d-b9adb771aeb5`，SHA-256
`c0c7fc040ce0d33207deee1b90d8ecded995d0a45172315be06d5405dde95da1`）。绝对叶子
和嵌套模式均观察到 `LOAD 2`，实际保留消息 ID 顺序为 apple 后 pear；尽管先创建
pear，三次运行结果一致。显式反向 Include 对照保留反向顺序，相对路径对照一致。
两个未匹配绝对模式均返回 `LOAD -1`，并指向顶层配置第 3 行。结果仅支持所测
合成 ASCII 夹具的接受行为和顺序，不推广到任意文件系统排序。该 artifact 含可
复现客户端和夹具生成器；原生可执行文件 artifact：
`9dcac910-f8c4-4ac9-baaa-f6b2eaf24ba9`。这是设计成员的原生结果，不是 Rust
实现的独立验证。

原始受影响检出 `69bafc370cb8c26bbc035803afc4185c97f3cfb8` 对配置绝对 CRS
通配符报告“Include wildcard paths support only relative normal components”；此前
setup 加 27 个绝对通配符曾进入后续解析。当前 Rust 行为由永久合成测试覆盖，当前
head 的独立 Rust 复审仍在请求中。

修复按文件系统根目录逐组件展开绝对模式，同时保留排序及既有相对路径行为。
不会执行 shell 或环境变量展开；未匹配模式和不支持的路径组件仍作为错误返回，
并关联到 Include 源码范围。
