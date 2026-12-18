# 离线 CRS 宿主权威来源选择

`host_authority.py` 实现的是**配置证据绑定**，不是 HTTP 宿主。它从已安装的
版本化文件中恢复明确选择的回归目标、YAML 合并后的环境、带摘要的服务端和
后端镜像引用、后端命令、工作流步骤、入口命令、挂载、端口声明和覆盖文件。
回执保留原始文件字节、摘要及实现摘要。命令仅为惰性数据；不使用套接字、
Docker、钩子、环境插值，不修改上游断言或参照引擎。

## 权威范围与非权威范围

镜像声明的 CRS 快照为 `af4996c059bb1bdfc269f685b5c816d33027f242`。
`.github/workflows/test.yml` 的回归任务明确声明 **go-ftw 2.3.0**；独立的
定量工作流声明 **2.5.0**；旧版 `tests/regression/requirements.txt` 声明
Python **ftw==1.3.0**。三者不是可互换的请求默认值来源。本工具只选择回归
任务，不暗中采用旧文件或较新的定量版本。

`tests/docker-compose.yml` 确实声明 DetectionOnly、响应体访问和 MIME 类型、
Native/Serial 审计配置、后端 URL、标记启用、服务及日志路径，并为 nginx
声明单工作进程。它固定 albedo 0.3.0 和服务镜像摘要。这些是**配置声明**，
不是实际生成的 SecLang、生效配置、可用日志或宿主行为的证明。选中的
`nginx-overrides.yaml` 或 `httpd-overrides.yaml` 仅归档，**不应用到原始断言**。
使用已有锁定的纯 Python ruamel.yaml 0.18.6 解析；未知标签、重复键、递归或
超限结构及未固定摘要的镜像均失败关闭。没有新增依赖或锁文件变化。

#1367 仅记录声明来源，不推导默认值；#1372 明确实现本地宿主，其本地
Host/Content-Length 插入、固定响应及 HEAD 策略均不证明上游语义。本工具
不改变二者契约。无害合成配置仅用于工具控制测试，**不是官方用例替代品**。

## 最小缺失输入与允许的替代方案

在 `/opt`、`/usr/local`、`/usr/bin` 的有限文件及包检查中，未找到 go-ftw/ftw、
albedo、nginx 连接器实现或镜像生成配置。未联网、启动服务或导入不可信代码。
这不证明其他任意位置不存在副本，仅说明实际检查范围。

对一个普通原始 GET 阶段，第一个缺失契约是**所选 go-ftw 2.3.0 的
Input/默认值及序列化器**，尤其是请求体缺省、空值、空文本及隐式请求头。
依赖版本和标记请求都不能补足它。要把该原始阶段送入两端，还需要固定后端
路由响应字节及头、服务/连接器解析与阶段及干预反馈策略、连接元数据和
日志/标记关联。HEAD 需要后端及服务实现契约，不能仅凭 HTTP 惯例。摘要只
标识当前缺失的实现，不能代替实现。

允许的后续输入：上述精确引用的可信离线源码或二进制及匹配的生效配置，
或覆盖这些具体观察的可信版本化契约。可先补普通 GET 所需序列化器；不得
下载或执行任意钩子、替换版本。此前仅使用惰性回执定位缺失输入。已有本地
记录只能继续标为独立本地实验，不得当作官方原始执行。本次不重复这些实验。
没有足以支持新增原始配对执行的依据：**新增引擎执行为零，官方断言通过为零**，
不满足 §2.2，所有已有 Gap 保持开放。

## 复现与检查

先按 `verification/crs-source-reader/requirements.lock` 离线安装已有哈希锁定
解析器，再执行：

```sh
/opt/venv/bin/python verification/crs_offline/host_authority.py \
  /opt/owasp-crs-4.31.0 /tmp/nginx-authority.json --target modsec3-nginx
/opt/venv/bin/python verification/crs_offline/host_authority.py \
  /opt/owasp-crs-4.31.0 /tmp/apache-authority.json --target modsec2-apache
/opt/venv/bin/python -m unittest discover -s verification/crs_offline \
  -p test_host_authority.py -v
PYTHONPATH=verification/crs_offline:verification/crs-source-reader \
  /opt/venv/bin/python -m unittest test_reader test_host_provenance \
  test_local_profile test_wire_adapter.MappingTests -v
```

输出路径必须不存在。退出 0 只表示成功解析声明，**不授权官方执行**：
`dispatch`、`official_assertions`、`compatibility`、请求默认值、响应/HEAD、
生命周期均为 `held`。文件、解析器缺失或格式错误会保留已读取字节、生成错误
回执并退出 1；不覆盖已有输出，不调用引擎。

代码版本 `ade48e4f4ae53aaf4003d3e1ca0192c1b71ec09c`，基线
`960803a7f41c46230d80b8ed88a07e58c821bc21`：

- clean=true 基线容器仅覆盖两个精确源码文件，核对摘要；Python 3.13.5、纯
  0.18.6 离线哈希锁定安装、`py_compile`、6 个正常/边界/故障方法及两个实际
  已安装目标均通过。实际输出及源码摘要：`abdc205c-e35d-4ecf-bf46-fbf0a645f6a5`。
- 6 个方法涵盖真实 CLI、合并、断言独立、解析器/文件缺失、重复选择及键、
  标签、递归等。工作区亦通过。
- 前一代码版本 `6d0dfab681e184b64f74c4a3c50e0e63688cfe71` 的 28 个惰性
  来源/绑定回归通过：`fb055f10-803c-43c3-817b-45f011d14a1e`；之后的结构限额
  仅影响新模块。
- 最终 nginx 回执 `8faa8737-d59e-406c-9214-00f2662fe43e`，Apache 回执
  `7ee1eacf-0633-43d1-a4a8-80e4bdeccf1e`；错误为空，执行仍为 held。
- `cargo +nightly fmt --all -- --check` 通过；Rust 构建、Clippy、§2.1、
  native/FFI、Miri 对本次无 Rust/API/引擎/依赖变化且不调用后端的工具不适用。

最初未设置 PYTHONPATH 的来源测试发现命令导入失败，随后上述正确的 28 项
定向命令通过。未删除结果或将其计入官方结果；不声明工作区全测或覆盖率。
没有直接或间接受影响的项目自写 §6.4 对象：新模块仅导入标准库及纯 YAML，
不调用引擎客户端。该范围仍须独立 Safety 确认，工具测试不替代既有引擎安全证据。
