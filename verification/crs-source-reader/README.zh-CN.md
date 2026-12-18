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

## 显式本地主机字节绑定（不是官方测试框架执行）

`wire_adapter.py` 将保留来源的记录接到已集成的 #1329
`explicit_execution` 后端，不重建 go-ftw 的请求序列化。本地仅有 CRS README、
Python 入口、config.ini 和 Docker 服务元数据，没有固定版本的 go-ftw 实现、
模式实现或后端响应生成器。现有文件无法确定自动请求头、缺省请求体、源连接
信息和 `/reflect` 响应。因此**没有原始用例获得完整忠实的官方执行结论**。
原始预期、日志谓词及关联、持久状态和兼容性一律 HELD。`mapping.json` 保留
全部原始字节、测试、阶段和未执行范围。

调用者可提供独立的**本地实验**绑定。JSON 列表每项必须恰含 `identity`、
`input`、`evidence`。identity 必须匹配读取器的路径、SHA-256、测试与阶段序号。
input 为 #1329 完整十六进制字节输入，evidence 描述本地显式主机输入的来源。
这只是调用者声明，**不是官方框架行为来源的验证证明**。不得将合成响应作为
官方上游结果。适配器不补任何字段，只核对显式完整输入与原始普通 ASCII 字段。
请求头顺序必须完全一致，不插入、去重或规范化。data 仅映射显式可打印 ASCII。
二进制、非 ASCII、控制字符、raw/encoded 请求、未知字段、钩子和控制元数据
均保留为 HELD，不解释执行。描述与根元数据保持惰性数据。

同一测试所有阶段必须可用，否则整个有序测试 HELD。就绪测试按原始测试和
阶段顺序执行，不按绑定顺序；每阶段新建事务，使用后端固定生命周期。
省略测试之间的状态及官方主机提前终止仍未验证。这是声明输入在显式本地主机
下可用的条件重放，不计官方套件执行，也未解决缺失框架契约。

#1329 集成后，在仓库根目录执行：

```sh
PYTHONPATH=verification/crs_offline /opt/venv/bin/python -m unittest discover \
  -s verification/crs-source-reader -p 'test*.py' -v
/opt/venv/bin/python verification/crs-source-reader/wire_adapter.py \
  /path/to/immutable/source.yaml /path/to/explicit-bindings.json /tmp/fresh-binding \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

同时省略两个可执行文件参数则只校验。CLI 不自动生成绑定。输出保留 source.yaml、
原始绑定字节与哈希、映射结果及显式记录，重复、过期、格式错误的绑定失败也保留。
后端原始阶段及日志结果位于 execution/；dispatch 不表示断言通过。KAT 覆盖未改动
原始普通 POST `/post`、请求体 `test=value`（911100.yaml 测试序号 3），字段冲突、
缺失响应、过期身份、多阶段原子性及控制元数据拒绝。不执行语料中的攻击载荷或外部服务。

依赖清单未变：Python 3.13+、纯 Python ruamel.yaml 0.18.6 和标准库；无 Cargo.lock
或引擎修改。直接 unsafe/FFI 对象为空。间接执行清单沿用 #1329：现有 Rust PCRE2、
libinjection 封装；官方原生 API 的事务/规则生命周期、借用消息回调和干预缓冲区释放。
需要独立 Safety 及适用后端审查；Python KAT 不是安全专项证据。

### 可复现的普通原始输入配置

`fixtures/local-original-bindings.json` 是显式共享的 `local-original-host-v1`
本地配置，不是修改官方输入或预期。仅绑定未改动 911100.yaml 的测试序号 0
（GET `/get`）和 3（POST `/post`），每个 identity 包含源文件摘要。源未指定的
GET 请求体**由本地配置显式指定为空**，不是推断上游缺省值。两者均使用显式
声明的本地源地址/端口及 HTTP/1.1 200 text/plain 响应字节；全部源指定字段和
有序请求头必须保持一致。不声称存在任何转换、自动请求头或响应反射。
其他测试及依赖框架的断言仍为 HELD。

```sh
/opt/venv/bin/python verification/crs-source-reader/wire_adapter.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  verification/crs-source-reader/fixtures/local-original-bindings.json /tmp/fresh-originals \
  --source-path REQUEST-911-METHOD-ENFORCEMENT/911100.yaml \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

格式错误、重复或过期的绑定文档保留失败证据并以状态 2 退出；普通不可用阶段
报告 HELD，不生成虚构结果。

集成版本 `11fe58f213c6b77ecc163e732f71606a6bc922a0` 的证据：干净环境锁定依赖
的后端构建、19 项读取器/适配器测试、工作区回归、nightly fmt 和受影响包的
all-target Clippy 均通过。两个普通原始请求在显式声明的本地配置下完成双方执行。
原始输入、结果和准确命令归档于 `20356060-3652-41a9-86f0-c9c77ddea881`；检查日志及
未变的直接/间接安全对象清单索引见 `../gaps/CRS-HOST-MATERIALIZATION-001.md`。
这些仅为本地功能结果，不代表官方断言通过，也不是安全证明。上述其余范围仍为 HELD。

主线集成更新：实测版本 `58889c16b08e57c10ababfd1c1c623cc208343fb` 通过干净环境
锁定依赖的后端构建、19 项适配器/读取器测试、9 项后端控制测试、锁定依赖的工作区
测试、nightly fmt 和受影响包的 all-target Clippy。分项日志与基线新增 Geo 间接
安全对象清单索引见 Gap 记录。不据此声明新增官方断言或 Safety 结论；现有合并阻塞
仍未关闭。

## 保守的全语料本地主机配置

`local_profile.py` 是独立、显式启用的**本地实验**，不是上游 FTW 主机的重建。
它索引每个原始文件，在 `mapping.json` 保留失败、原始字节、带类型的声明 ID、
测试/阶段序号和原始预期。只有整个测试的所有阶段元数据受支持、每个已声明请求值
都属于固定的精确普通值词表时才执行。它不是攻击检测器：未知值仅作为数据保留并
标为 HELD，不转换或生成语料载荷。选择过程不读取预期、ID、描述或文件名。
不执行钩子，不创建套接字、HTTP 服务或 Docker，不生成外部响应，不插桩。

归档的 `profile.json` 为**缺失**请求字段定义确定性的本地值：GET `/`、HTTP/1.1、
回环服务地址和端口 80、空的有序头列表和请求体。源中存在的字段逐字节覆盖，保留
头顺序；原始记录仍区分空值、缺失和 null（null 不受支持）。两端使用相同的显式
源地址 127.0.0.1:12345，以及恒定 HTTP/1.1 200、Content-Type text/plain、响应体
`local ordinary response\n`。这些是本地配置，**不是上游默认值**。不替换冲突或
不支持的源字段，不实现 `/reflect`，不依据预期生成响应。精确的小词表见代码和
每次运行的归档；仅为可打印 ASCII 不足以获得执行资格。

```sh
# 仅校验和索引，不启动执行客户端：
/opt/venv/bin/python verification/crs-source-reader/local_profile.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/fresh-local-plan
# 使用现有显式客户端执行相同的进程内输入：
/opt/venv/bin/python verification/crs-source-reader/local_profile.py \
  /opt/owasp-crs-4.31.0/tests/regression/tests /tmp/fresh-local-run \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
PYTHONPATH=verification/crs_offline /opt/venv/bin/python -m unittest discover \
  -s verification/crs-source-reader -p 'test*.py' -v
```

现有后端在两端加载完整、未修改、有序的启动规则图。`execution/records.json`、
`input.mex1`、原始 stdout/stderr 和 `report.json` 保留输入、各阶段返回值/错误/
干预和日志通道、源文件哈希、Rust 读取回执、原版加载结果及环境。
`mapping.json.files[]` 仍是现有逐源绑定报告，阶段的 `execution` 和 `clients`
把不可变身份关联到执行序号和实际事务 ID。日志保留在原始通道，不由预期合成。
缺失或失败的客户端结果保持 HELD。六个阶段仅代表结构完整观测，**不是行为成功**。
原版读取回执、完整错误/审计日志、全部日志关联、官方提前终止、遗漏测试间状态及
上游预期仍未解决。本地物化和派发均不计官方套件、预期或兼容性通过；§2.2 和宿主
Gap 仍未关闭。

生产者/判定器边界仍为 `explicit-execution-v1`，本工具不改传输或观测格式。
独立预期判定工作可使用逐源报告及同一执行报告，不得把本地状态码或无回调视为完整
上游 HTTP/错误日志结果。依赖及直接/间接安全清单与现有显式后端相同；扩大普通
执行仍需独立 Safety 审查。不改生产 API、Cargo 依赖、锁文件或 Rust 代码。
