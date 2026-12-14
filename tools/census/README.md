# ModSecurity census / ModSecurity 清点工具

This Python standard-library tool inventories metadata from an unmodified ModSecurity v3.0.17 source tree. It records every JSON source path, exact-byte SHA-256, array row count and zero-based ordinal, and membership in the default `make check` list. It explicitly classifies `GeoIP2-City-Test-source.json` as auxiliary resource data (not cases). It emits no source payload, executes no test, sends no traffic, and makes no compatibility judgment.

Run its unit tests with `python3 -m unittest discover -s tests -v` from this directory. The `census(root)` function in `census.py` returns deterministic JSON-serializable metadata. CLI export and official-tree reconciliation are not yet implemented.

本 Python 标准库工具从未修改的 ModSecurity v3.0.17 源码树清点元数据，记录每个 JSON 源路径、原始字节 SHA-256、数组行数及从零开始的序号，以及是否列入默认 `make check` 清单。它明确将 `GeoIP2-City-Test-source.json` 分类为辅助资源数据（非用例）。不输出源载荷、不执行测试、不发送流量，也不判断兼容性。

在本目录运行 `python3 -m unittest discover -s tests -v` 执行单元测试。`census.py` 中的 `census(root)` 返回确定性的 JSON 可序列化元数据。命令行导出和官方源码树对账尚未实现。
