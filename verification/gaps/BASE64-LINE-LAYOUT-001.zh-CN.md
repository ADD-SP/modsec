# BASE64-LINE-LAYOUT-001：普通 Base64 行尾空格

- 类别：语义差异。状态：本地修复，待独立审查及主线复验。
- 发现版本：`cf79ced3b9015d8bc4369a1570d68e728172d300`；任务 T-2491（FAST）。
- 范围：仅通过公开转换组件 API 比较已知普通 ASCII 水果名称及行布局，不执行规则或后续应用处理。

原版 3.0.17 允许 LF、CRLF 或缓冲区末尾前的空格；Rust 原先仅允许缓冲区末尾空格，且错误地保留仅含合法空白布局的输入。
最小水果反例为 `Zmln \n`：原版返回 `fig`，修复前 Rust 不变。
空边界 ` ` 在原版得到空输出。修复只调整空格布局及空内容处理，不更改字母表、填充或 `base64DecodeExt`。

永久证据位于 [同名目录](BASE64-LINE-LAYOUT-001/)。`before.jsonl` 保留 75 个合成输入、双方输出和 20 项差异；`after.jsonl` 对相同 75 个输入全部一致。
覆盖 fig、pear、apple、banana、apricot、mulberry（3–8 字节）、完整分组、一/两个填充符、省略填充、LF/CRLF、行尾/行内/开头空格、制表符、单独 CR 及空输入。
保留原有测试入口及用例；根据原版运行与源码证据，将原先错误的 `YXBwbGU= \n` 不变断言更正为 `apple`，没有删减或弱化断言。

复现命令见英文记录的 Source and reproduction 节：编译 `native.cpp`、锁定构建 `modsec-unit-replay`、运行 `compare.py after`、运行 `cargo test -p modsec --lib base64_decode --locked`。
适配器只调用原版转换 API，无事务、规则、修改或插桩；现有 Rust replay 程序仅作为转换传输，不读取官方夹具。
`environment.txt`、`native-version.txt`、`source-check.txt` 分别记录环境和哈希、运行时版本及源码与发布归档一致性。
源码依据为发布版 mbedtls `base64.c` 141–173 行及其 Base64 包装调用链。

既有 `TX-BASE64-UNPADDED-001` 的 apple 对照在本范围一致，但不能代替独立主线复验。
`UNIT-TRANSFORM-001` 的 `base64Decode.json#5` 仍是未确认的历史夹具适配器观察。本任务不读取官方夹具，不能关闭该行，也不将其根因与本项混同。
不宣称完整兼容性、安全、检测器、不透明/二进制输入、随机对照、CRS、事务或后续应用处理覆盖。

未增加或更改依赖、公开 API、FFI、unsafe 或 §6.4 的直接/间接受影响对象及契约；安全 Rust 扫描器仍返回有效借用/拥有的字节切片，原版适配器仅用于验证、不链接生产引擎。
Driver 确认分叉后的主线 `abbd6b7a815a64c21fc8f2d492afd6270aaac71b` 仅加入无关 whole-TX-target PR #1192，因此未无故更新基线。Merger 应在决策时检查后续差量。
