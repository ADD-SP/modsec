# `t:cmdLine` 转换

## 设计与范围

编译器将 `t:cmdLine` 注册为 `Transformation::CmdLine` 字节转换。它在操作符求值前按通常的转换顺序执行；不会解析或执行命令文本。输入为借用字节，字节未改变时返回原借用，仅在需要改变时分配拥有所有权的结果。它不是 shell、命令行解析器、清理器或安全边界。

实现遵循未经修改的 ModSecurity v3.0.17 `src/actions/transformations/cmd_line.cc` 字节循环：

| 输入字节 | 结果 |
| --- | --- |
| `"`、`'`、`\\`、`^` | 删除 |
| 空格、逗号、分号、制表符、CR、LF | 每段连续序列折叠为一个 ASCII 空格 |
| 紧跟分隔符序列的 `/` 或 `(` | 删除该序列输出的空格，然后复制此字节 |
| 其他字节 | 复制；仅将 ASCII `A`–`Z` 转为小写 |

因此，**并非所有标点都会替换为空格**。例如 `Green-apple!  Red` 转为 `green-apple! red`；`Green,;\t apple /(Red` 转为 `green apple/(red`。末尾不会修剪；转换按声明顺序组合（例如先 URL 解码还是先运行 `cmdLine` 可能产生不同结果）。`t:none` 按编译器通常语义重置当前转换列表，并不调用此转换。

## 验证

单元测试和公开 Engine 阶段测试覆盖普通水果/颜色标签、保留的标点、指定删除字符和分隔符、空值及不变输入、非 UTF-8 字节、转换顺序、`t:none` 和错误拼写。运行：

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

本文记录实现及其与源码的对应关系，不代表完全兼容 ModSecurity。独立审查记录显示：审查者检查了本地 v3.0.17 源码并运行 Rust 锁定工作区测试；作者和审查者均未报告执行 v3.0.17 运行时事务。未运行 CRS 请求。运行时一致性、ASCII 之外的区域设置相关行为及更广泛的转换交互不属于现有证据范围。测试输入未使用 shell/安全载荷。
