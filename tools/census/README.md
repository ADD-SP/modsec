# ModSecurity test inventory / ModSecurity 测试清点

This standard-library Python tool inventories metadata from an unmodified ModSecurity v3.0.17 source tree. It emits JSON source paths, exact-byte SHA-256 digests, array row counts, zero-based row ordinals, default-runner membership, case files omitted from the runner, stale runner paths, and an explicit classification of the GeoIP2 JSON resource. It never emits JSON payloads, executes tests, sends traffic, or makes compatibility judgments.

本 Python 标准库工具从未经修改的 ModSecurity v3.0.17 源码树清点元数据。它输出 JSON 源文件路径、原始字节 SHA-256、数组行数、从零开始的行序号、默认运行器成员关系、未列入运行器的用例文件、过期的运行器路径，以及 GeoIP2 JSON 资源的明确分类。它不会输出 JSON 载荷、执行测试、发送流量或作出兼容性判断。

## Usage / 用法

From this directory:

```sh
python3 -m unittest discover -s tests -v
python3 census.py /opt/modsecurity-3.0.17 --output inventory.json
```

从本目录执行以上命令。输出采用排序键、固定缩进及 UTF-8，可重复生成。不得将导出的元数据误认为执行结果或兼容性报告。

The CLI reads only `test/test-suite.in` and JSON files below `test/test-cases`; it does not invoke `make`, the test runner, or network services. Every enumerated array element is represented only by its source path, source digest, and zero-based ordinal. The known `test/test-cases/data/GeoIP2-City-Test-source.json` file is classified as an auxiliary resource, not a case; its contents are not interpreted or exported. Paths absent from the default `TESTS+=` set remain visible as unlisted files. Runner entries without a matching JSON source are reported as stale.

命令行仅读取 `test/test-suite.in` 和 `test/test-cases` 下的 JSON 文件；不会调用 `make`、测试运行器或网络服务。每个数组元素仅以源路径、源文件摘要及从零开始的序号表示。已知的 `test/test-cases/data/GeoIP2-City-Test-source.json` 被分类为辅助资源而非用例；不会解析或导出其内容。未出现在默认 `TESTS+=` 集合中的路径会作为未列入文件保留；找不到对应 JSON 源文件的运行器条目会报告为过期条目。

## Reconciliation snapshot / 对账快照

At implementation time, the local `/opt/modsecurity-3.0.17` reference tree produced 266 JSON sources, 5,139 case rows, 2 case source files absent from the default runner, and 0 stale runner paths. The auxiliary resource is the GeoIP2 file above. The two unlisted paths were `test/test-cases/regression/issue-3489-inspectfile-posix.json` and `test/test-cases/secrules-language-tests/transformations/phpArgsNames.json`. This is a metadata census only, not a test execution result.

实现时，本地 `/opt/modsecurity-3.0.17` 参照源码树清点出 266 个 JSON 源文件、5,139 行用例、2 个未列入默认运行器的用例源文件和 0 个过期运行器路径。辅助资源为上述 GeoIP2 文件。两个未列入路径为 `test/test-cases/regression/issue-3489-inspectfile-posix.json` 和 `test/test-cases/secrules-language-tests/transformations/phpArgsNames.json`。这只是元数据清点，不是测试执行结果。
