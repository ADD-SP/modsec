# 覆盖率报告

此独立工具汇总 `cargo llvm-cov --json` 生成的 JSON 行覆盖率。它不会修改 Cargo 配置、改写导出数据，也不会因覆盖率低而排除任何源文件。

## 用法

```sh
cargo llvm-cov --json --output-path /tmp/coverage.json
python3 tools/coverage/report.py /tmp/coverage.json --source-root .
python3 -m unittest discover -s tools/coverage/tests -v
```

测试包含 cargo-llvm-cov 0.9.2 生成的一份真实 JSON 导出样例，并将行数与 LLVM 自身摘要交叉核对，同时也包含合成夹具。

当前 cargo-llvm-cov 0.9.2 通过 `--json` 选项导出 JSON（也可使用 `cargo llvm-cov report --json`），而不是 `export` 子命令。文件名可用 `-` 替代，以从标准输入读取 JSON。输出为 JSON，包含各范围的已覆盖/可执行行数及百分比。若某范围没有已分类的可执行行，其 `status` 为 `unavailable`，百分比为 null；不会将其报告为 0。`--source-root` 还会列出未出现在导出数据中的 Rust 文件。未匹配已知范围的导出源文件列在 `unclassified_sources` 中，不计入分项百分比；整体百分比包含所有导出源文件，包括未分类文件。只有解决这些列表中的问题后，才应将报告视为完整。

## 范围映射

按路径进行不区分大小写的分类。路径任一部分包含以下词语即可匹配：`core`、`engine`、`transaction` 或 `rule` 对应核心规则引擎；`lexer`、`parser` 或 `syntax` 对应 Lexer/Parser；`operator`、`transformation` 或 `action` 对应操作符/转换/动作；`ffi` 对应 FFI；`tools`、`verification` 或 `coverage` 对应验证工具。一个文件路径可能匹配多个组，因此计入多个分项；整体范围中每个已分类源文件只计一次。未知源文件不会被静默归入任何范围。

此工具不强制覆盖率门槛。尤其是，低覆盖率文件仍保留在所有适用范围的分母中。
