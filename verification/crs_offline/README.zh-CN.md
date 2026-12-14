# 离线 CRS 回归测试适配

本目录定义所提供 OWASP CRS 回归测试夹具的离线适配边界，不修改夹具，也不运行上游 FTW 客户端/服务器测试框架。`tests/regression/CRS_Tests.py` 会向服务器发送 HTTP 请求、通过 Docker 查找服务并检查服务器日志；这些机制不符合本项目禁止网络测试的约束。

## 来源与清单

所提供目录为 `/opt/owasp-crs-4.31.0`；任务书指定 CRS 提交 `af4996c059bb1bdfc269f685b5c816d33027f242`。该目录没有 `.git` 元数据，因此无法在本地核实提交身份。在将生成的清单作为固定来源证据之前，须通过获准的离线来源核验流程确认夹具树与该提交一致。运行以下命令生成确定性清单（相对路径、SHA-256、测试 ID 和阶段数）：

```sh
python3 verification/crs_offline/inventory.py /opt/owasp-crs-4.31.0/tests/regression/tests
```

清单工具仅使用 Python 标准库，不执行夹具内容。它会报告所有 YAML 文件，不会按能力支持、测试结果或类别筛选用例。

## 忠实的本地回放约定

每个 YAML `tests[]` 条目是一个用例，按源文件顺序处理。其 `stages[]` 是同一用例中的顺序阶段，必须全部保留，包括响应输入。每个阶段的 `input` 都通过引擎进程内事务 API 输入。不得使用 `dest_addr`、`port`、HTTP 客户端、子进程、Docker、在线服务或夹具指定的外部目标。保留方法、URI、协议版本、请求头、正文/数据及引擎 API 接受的响应字段和值。缺失字段继续保持缺失；除非引擎契约要求，否则不得注入常规框架默认值；若确有需要，须记录差异。

针对对应阶段的进程内可观察记录评估每条 `output` 断言。特别是 `output.log.expect_ids`/`expect_id` 和 `no_expect_ids`/`no_expect_id` 断言该阶段事务日志中规则 ID 的存在或缺失；`output.status` 及其他输出字段仍是独立断言，不能替代日志断言。保留测试/用例/阶段标识；不支持的断言须报告为“不支持”，不得算作通过。即使引擎不能实现某个断言或输入字段，也须运行完整夹具清单。

适配器须捕获 §5.3 要求的完整可观察记录（加载结果/配置/规则；每个阶段的宿主结果、错误/提前终止、匹配/捕获、规则/动作效果、变量/集合、干预和日志）。Rust 引擎与 v3.0.17 参照实现须使用相同本地夹具、配置、初始状态和阶段顺序进行比较。参照调用端必须使用进程内 API 绑定，而非上游网络测试框架。当前初始仓库中没有参照适配器或引擎，因此本文定义的是约定，并不表示兼容回放器已经完成。

## 区分配置与启动默认值

上游回归测试默认值不等同于引擎启动配置。`conftest.py` 默认选择 `modsec2-apache`，`config.ini` 包含测试框架/日志位置，测试则依赖文档所述 DetectionOnly 设置及其他 CRS 参数。适配器必须分别建模 CRS setup、包含顺序、引擎启动配置和每个用例阶段输入。不得从 FTW 夹具推断启动设置或静默继承测试框架默认值。运行报告中须记录准确设置和生效的规则包含情况。

## 检查过的参照来源

- `tests/regression/README.md`：上游 FTW 要求和 DetectionOnly 测试设置。
- `tests/regression/conftest.py`：测试框架默认配置选择。
- `tests/regression/CRS_Tests.py`：一个 FTW 测试会依次执行用例的所有阶段；日志检查器使用服务器标记和 HTTP 请求。
- 示例 `tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`：每个 `test_id` 有顺序阶段及明确的 `expect_ids`/`no_expect_ids` 断言。

以上观察基于所提供的夹具副本；缺少 `.git` 元数据是来源核验限制。
