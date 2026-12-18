# 惰性 CRS 源文件读取器

本独立验证工具只把原始 YAML 当作数据建立索引。不会导入旧事务适配器、
执行 FTW 钩子、构造请求、打开网络、猜测服务器默认值、求值断言或宣称兼容。
所有事务执行和兼容性结论都保持 **held（待执行）**。

## 复现

使用 Python 3.13+，安装锁定哈希的仅验证用途依赖：

```sh
python3 -m pip install --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock
cd verification/crs-source-reader
python3 -m unittest -v
python3 check.py /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/crs-source-evidence
# 可选的单个 JSON 清单（占用更多内存）：
python3 reader.py /opt/owasp-crs-4.31.0/tests/regression/tests > /tmp/inventory.json
```

离线复现时为 pip 添加 `--no-index --find-links=DIR`，使用下述归档 wheel。
`check.py` 为每个源文件写入压缩 JSONL 记录，并保存汇总、解析器元数据、
命令、环境和完整 Git SHA。连同测试日志保留输出。不下载或执行上游测试框架。

## 表示与范围

`ingest(raw, source)` 返回可序列化记录。解析失败也保留原始字节的 base64 和
SHA-256。节点位置采用 UTF-8 半开字节范围，以及从一开始的行列号；测试覆盖
Unicode 和 CRLF。完整有序节点树保留键、未知元数据、标量 YAML 标签、词法值
和样式。标量 `value` 是 YAML 解码后的 Unicode，不是构造的 Python 值，也不是
生成的 HTTP 线上字节。binary 标签只保留、不构造或解码请求体；源范围保留
精确拼写和编码字节。

测试身份为（相对路径、源 SHA-256、测试序号），阶段身份再加阶段序号。
声明的规则和测试 ID 单独保留为带类型的节点。阶段 input 必须是映射。
output 缺失、显式 null、空和非空分别保留。不补充、规范化、重排或执行
请求和预期字段。预期谓词只是惰性节点；不校验方法、端口或谓词的业务语义。

仅索引单文档 UTF-8 YAML 1.2、字符串映射键及字符串/整数标量 ID。
YAML 1.1 指令、锚点/别名、合并键、重复键/测试 ID、自定义标签、非映射 input、
结构类型错误和缺失身份/结构字段均按文件 fail closed。显式标签只保留，不构造
也不校验标量语义。限制：每文件 4 MiB、100000 个解析事件、深度 80。
失败文件保留字节和原因，不把部分测试清单当作完整结果。枚举保留读取错误，
拒绝符号链接文件。空/仅注释文档标为 held，不计执行或通过。
不把目录名或文件名解释为规则或请求。

## 解析器、依赖与安全清单

本地 Rust 缓存没有 YAML 解析器（yaml-rust2、saphyr、serde_yaml）。
为此工具引入原生解析器 Rust 绑定会增加不必要的 FFI。T-2751 已确认 CPAN YAML
有损，本工具不使用它；不导入、安装或重新评估旧 PyYAML 适配器。

选用成熟替代 **ruamel.yaml 0.18.6** 的纯 Python 事件解析器和 composer，
显式指定 `YAML(typ='safe', pure=True)`，从不使用 constructor。
wheel 元数据记录发布/更新日期 **2024-02-07**，距本次工作（2026-12-18）超过
336 小时。来源为标准 PyPI wheel，MIT 许可证；SHA-256 锁定于
`requirements.lock`，归档保存 wheel 和元数据。Python 3.13+ 没有适用的运行时
依赖；`ruamel.yaml.clib` 仅适用于 CPython <3.13，未启用文档/Jinja 扩展依赖。
读取器拒绝旧 Python。最初尝试安装旧可选原生 wheel 失败，最终纯 Python 安装
成功；`provision.log` 保留两次尝试。

无新增/修改 Rust、unsafe 块、unsafe 函数、unsafe impl 或 FFI。
不影响引擎/FFI 代码或依赖图。干净验证未安装或使用原生 YAML 扩展。
纯 Python 使用镜像现有 CPython，没有新增原生安全验证对象。已核查本地元数据、
许可证和来源/哈希；未联网查询漏洞公告或运行扫描器，不宣称完成全面公告检查。
字节/事件/深度限制和失败关闭不能视为第三方解析器安全证明。

## 证据与限制

实现检查点 `68b2631a18d5c6d851459036a2d8158a932ec5d4` 在未预热的干净容器内
离线安装锁定 wheel，编译 Python，通过七个测试方法，只解析原始 CRS 数据：
**336 个文件、335 个成功索引、5328 个测试、5334 个阶段**。
`REQUEST-920-PROTOCOL-ENFORCEMENT/920539.yaml` 因空/仅注释文档标为 held，哈希为
`8cc0231478fb022b720dfb16ba6dcfde7d9381d86b560c897fa552f877b6a965`。
全部 5334 个阶段执行仍为 held。CRS 版本依据离线镜像声明的
`af4996c059bb1bdfc269f685b5c816d33027f242`；解压目录没有 Git 元数据，因此另行
记录每个实际读取文件的哈希。

归档：

- wheel：`fad29dfe-a5bf-4012-8600-22f89274745e`。
- 原始字节和节点：`23d23181-dfee-4d6a-8cc7-599384d9774a`。
- 干净日志、环境、哈希索引、元数据：`9df9a384-aadc-4701-841f-1582ae0c4717`。

后续测试增加依赖/大小限制及 CLI 归档已知答案检查，最终 PR 记录当前 head 证据。
本次仅改 Python，不适用 workspace Cargo 测试、§2.1 引擎示例、Rust 格式和 Clippy。
既有重放工具未变，事务执行不在本任务范围内。完整官方测试执行、断言结果、
线上编码策略和行为对照均保持 held。
