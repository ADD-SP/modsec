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

分类使用明确的仓库路径根（不区分大小写），而非关键词启发式。`crates/engine` 对应核心规则引擎；`crates/lexer` 和 `crates/parser` 对应 Lexer/Parser；`crates/operator(s)`、`crates/transformation(s)` 和 `crates/action(s)` 对应操作符/转换/动作；`crates/ffi` 对应 FFI；`tools/verification`、`tools/verify` 和 `tools/coverage` 对应验证工具。路径根按连续且完整的路径部分匹配（因此 `score_engineering` 和 `my_actionable.rs` 不会误匹配）。若同一源文件匹配多个映射根，则作为歧义拒绝。未知源文件不会被静默归类。若仓库 crate 布局变化，请显式更新映射。

格式错误的导出结构和重复的规范化源路径都会导致错误，而不是生成不完整报告。这也包括 `a/../file.rs` 这样的路径别名以及跨数据 bundle 的重复；工具拒绝重复路径，而不会重复计数或覆盖数据。

此工具不强制覆盖率门槛。尤其是，低覆盖率文件仍保留在所有适用范围的分母中。
