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
cargo test -p modsec --lib empty_literal_message_tests --locked
cargo test -p modsec --test empty_message_behavior --locked
```

最小区分用例是上面的 SecRule 物理配置：唯一关键差异是 `msg:''`。SecAction 另用 `id:993202` 独立验证。PR 父提交 `72832643f533af2ef773c1764be6fc6bbb8dab15` 上，外部公开 API 消费者实际接受此配置（输出 `ACCEPT`，退出 0）。修复树使用相同消费者和输入实际拒绝（输出 `REJECT: line 2: msg requires a non-empty value`，退出 2）。这是实际修复前后结果，并非源码推断。修复提交 `5eba6c651386c4f9a69ee7a6b7500ade7e8039b2` 上永久回归 2 项通过，并要求两种声明都返回 `LoadErrorKind::Syntax`。原版已安装公开规则检查器 `modsec-rules-check` 的版本由 pkg-config 确认为 3.0.17；两个物理配置分别均返回退出码 255、`Loaded -1 rules` 和 EOF 语法错误。以上是加载期结果，不是执行比较。

可执行 Rust 消费者源码：`crates/modsec/src/lib.rs` 的 `empty_literal_message_tests` 通过公开 `Engine::load` 检查 SecRule 与 SecAction 拒绝，并覆盖裸非空、引号非空、完整变量和混合插值形式。`crates/modsec/tests/empty_message_behavior.rs` 使用公开 API 验证运行时展开为空仍可加载且观测为空、`log` 保留消息而 `nolog` 不产生记录、重复 `msg` 更新保留最后值。两个测试目标各为 2 项通过。这里的运行时空值沿用已有缺失变量展开结果；没有改变或主张其语义。

## 边界

该修改利用现有生成式动作解析器去除外层引号后的消息内容进行校验，不识别规则 ID 或夹具文本。非空字面量和插值语法保持可用。SecRule 与 SecAction 分别对照同一原版工具探测。未加引号的空操作数 `msg:` 仍是解析错误。未对照尾随/非最终位置、内存/文件来源或 SecAction 执行，因此不主张这些方面的兼容性。既有更新解析、裸更新操作数和末尾动作标点恢复未改动。

### 额外原版位置探测

使用相同的已安装 v3.0.17 `modsec-rules-check` 公共规则检查器和本地文件配置，尾部空 `msg:''`（`id:993221,phase:1,pass,log,msg:''`）以退出码 255 拒绝，`Loaded -1 rules`，unexpected EOF。非最终空 `msg:''`（`id:993222,phase:1,pass,msg:'',log`）以退出码 255 拒绝，错误为 unexpected comma。非最终普通消息控制项（`msg:'ripe fruit',log`）加载一条规则并退出 0。命令分别为 `modsec-rules-check /tmp/msg-trailing.conf`、`modsec-rules-check /tmp/msg-nonfinal.conf`、`modsec-rules-check /tmp/msg-nonfinal-ordinary.conf`；文件在 `SecRuleEngine On` 下包含上述规则行。该检查器仅支持文件来源；未执行原版内存来源 API 探测或 SecAction 执行探测。该修复针对解析后的空消息元数据，不主张不同动作位置下的解析行为一致。
