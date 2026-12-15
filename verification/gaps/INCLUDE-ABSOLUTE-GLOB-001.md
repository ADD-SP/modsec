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
Comparison with the unmodified v3.0.17 public file loader is pending.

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
与未修改 v3.0.17 公开文件加载器的对照仍待完成。

修复按文件系统根目录逐组件展开绝对模式，同时保留排序及既有相对路径行为。
不会执行 shell 或环境变量展开；未匹配模式和不支持的路径组件仍作为错误返回，
并关联到 Include 源码范围。
