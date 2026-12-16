# EMPTY-LITERAL-MESSAGE-001 — 空字面量 `msg` 声明

类别：兼容性差异。范围：SecRule 与 SecAction 对单引号空字面量 `msg` 参数的加载接受性。状态：本次修改已修复；下文记录本地原版和 Rust 复现。输入为普通的本地合成水果标签规则，未发送任何流量。

## 复现与观测

物理配置（`/tmp/msg-empty.conf`，UTF-8 字节）：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
```

- 未修改的已安装 ModSecurity v3.0.17，通过 `pkg-config --modversion modsecurity` 核实为 `3.0.17`：执行 `/usr/local/bin/modsec-rules-check /tmp/msg-empty.conf` 后拒绝（`Loaded -1 rules`，第 3 行，`syntax error, unexpected end of file`，退出码 255）。这是加载期拒绝，因此不会执行规则，也没有消息或日志效果。
- 发现版本 `0acdfbdfdde1b8d40b93e702baa5019db800317f` 的 Rust 实现接受此输入：SecRule 编译器在去除引号之前将原始参数与空字符串比较，因此字面量 `''` 绕过检查。SecAction 中也存在相同缺陷，可能保留空消息值。当前永久回归测试覆盖两种声明，并验证以类型化 `LoadErrorKind::Syntax` 拒绝。
- 修复后的 Rust 行为是以类型化加载错误拒绝这些声明。诊断文字不要求与原版完全相同。

原版复现命令：

```sh
pkg-config --modversion modsecurity
cat >/tmp/msg-empty.conf <<'CONFIG'
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:993201,phase:1,pass,log,msg:''"
CONFIG
modsec-rules-check /tmp/msg-empty.conf
```

仓库根目录中的 Rust 复现命令：

```sh
cargo test -p modsec --lib empty_literal_message_tests
```

可执行 Rust 消费者/回归源码：`crates/modsec/src/lib.rs` 中的 `empty_literal_message_tests` 模块。该测试通过公开 `Engine::load` API 检查拒绝 SecRule 和 SecAction，并检查普通非空、完整变量插值和混合插值消息仍可加载。当前测试结果：2 项通过，0 项失败。修复前两个规则均接受（由原始代码路径确认；未保留修复前二进制）。

## 边界

该修改利用现有生成式动作解析器去除外层引号后的消息内容进行校验，不识别规则 ID 或夹具文本。非空字面量和插值语法保持可用。SecRule 与 SecAction 分别对照同一原版工具探测，因此空字面量拒绝一致。未加引号的空操作数 `msg:` 仍是解析错误。本次探测未独立对照重复元数据更新、nolog/log 效果、运行时插值为空、目标更新交互或文件来源，本文不对这些行为作兼容性结论。既有更新解析和末尾动作标点恢复未改动。
