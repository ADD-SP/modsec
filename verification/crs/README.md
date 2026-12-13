# CRS 4.31.0 offline fixture adapter

This adapter reads the official `tests/regression/tests` YAML tree and emits
one JSON object per test. `stages[].input` and `stages[].output` are passed
through without changing the fixture's input or assertions. Unsupported log
assertions and malformed cases are identified in `unsupported`; records are
never silently omitted. Fixture paths and test/rule identifiers remain attached.
Malformed YAML/read errors are emitted as per-fixture unsupported records and
do not stop later files from being processed. Symlinked YAML files and
directories are reported unsupported without being followed; a symlinked suite
root is rejected by the CLI and represented as unsupported by the reader API.
Malformed non-mapping tests retain their raw value.

The tool performs no HTTP requests, starts no server, and makes no compatibility
or differential judgment. It is an input/expectation transport only. Original
fixtures must remain unmodified. Prepare an isolated environment with Python 3
and the pinned, age-checked PyYAML prerequisite (environment setup may access a
package index; adapter execution itself does not install or access the network):

```sh
. .venv-crs/bin/activate
python3 verification/crs/adapter.py /opt/owasp-crs-4.31.0/tests/regression/tests > crs.jsonl
```

Create that environment from the repository root with:

```sh
python3 -m venv .venv-crs
. .venv-crs/bin/activate
python -m pip install -r verification/crs/requirements.txt
```

PyYAML is an environment prerequisite, not a project runtime dependency. Use a
version already released for more than 14 days per the repository dependency
policy. Do not install dependencies or fetch fixtures during adapter execution.

## 中文

此适配器读取官方 `tests/regression/tests` YAML 目录，并为每个测试输出一
条 JSON。`stages[].input` 和 `stages[].output` 原样传递，不修改测试输入或
断言。`unsupported` 字段明确列出不支持的日志断言及格式错误用例；不会静默
丢弃记录。输出保留原始 fixture 路径以及测试/规则标识。

本工具不发送 HTTP 请求、不启动服务，也不作兼容性或差异判断；仅传递输入
和预期。原始 fixture 必须保持不变。在隔离环境中使用 Python 3 和 PyYAML：
YAML/读取错误会作为对应 fixture 的 unsupported 记录输出，不会阻止后续文件
处理。符号链接 YAML 文件和目录会明确标记为不支持且不会跟随；符号链接 suite
根目录会被 CLI 拒绝，并由 reader API 标记为不支持。格式错误的非 mapping 测试会保留原始值。

```sh
. .venv-crs/bin/activate
python3 verification/crs/adapter.py /opt/owasp-crs-4.31.0/tests/regression/tests > crs.jsonl
```

在仓库根目录创建隔离环境并安装固定版本依赖：

```sh
python3 -m venv .venv-crs
. .venv-crs/bin/activate
python -m pip install -r verification/crs/requirements.txt
```

PyYAML 是环境前置条件，不是项目运行时依赖。依赖版本须满足仓库规定的发布
超过 14 天要求。适配器运行时不得安装依赖或联网获取 fixture。
