# 有界固定本地主机

`pinned_host.py` 实现版本化的 `ordinary-local-http-host/1` **本地**契约，
不是恢复出的 go-ftw、服务器或上游后端契约。不同于 #1367/T-2828 的来源元数据，
它实际生成有序请求头、正文长度、响应表示与 HEAD 空正文，保存建模的 HTTP 字节，
将相应公开 API 输入交给两端。未修改来源读取器或来源元数据适配器。

## 契约与边界

输入是 `EXPLICIT_EXECUTION.md` 中的完整显式记录；本边界不补缺失字段。
如需选择已有的声明式本地默认值，先运行 `local_profile.py`。
仅接受 HTTP/1.0 或 HTTP/1.1、GET/HEAD/POST/OPTIONS、`/`、`/get`、`/post`、`/index.html`
和固定普通正文词表。连接元数据固定为 `127.0.0.1:12345 -> 127.0.0.1:80`，
不打开套接字。源中已有请求头按序逐字节保留，包括非分帧头的普通重复项。
缺少 Host 和 Content-Length 时依次追加 localhost 和实际字节长度；已有值必须一致，
不覆盖。歧义分帧、控制字段、非 ASCII 或非法字段使整批保持 HELD。
不对正文进行 URL/表单编码，也不补换行。

响应必须显式声明为 200、text/plain、`local ordinary response\n`，表示长度 24；
HEAD 去掉正文但保留表示长度。`/reflect` 明确不支持，不能用模拟冒充。
保存的 HTTP 字节只是模型，**没有**经服务器或 HTTP 解析器；两端 API 接收对应头和正文。

后端生命周期不变：每端复用一个规则集，事务按序且各自独立，即使出现干预也调用全部
六阶段，每阶段读取原版干预。这不是 nginx/Apache 的终止或反馈策略。
不虚构测试标记；用来源身份、执行序号关联实际事务标识、阶段结果和原始通道。
错误/审计日志落地、测试标记、持久存储、被省略原始事务、reflect 和上游默认值仍 HELD。
stdout/stderr、回调和保留消息不能冒充这些完整日志通道。

## 离线复现

英文对应文档 `PINNED_HOST.md` 的命令可直接执行：锁定依赖构建 Rust 客户端，
以 C++17 严格警告构建原版客户端，运行十项测试；使用既有哈希锁定的纯 ruamel.yaml
运行 local_profile.py，再以产生的 records.json 运行 pinned_host.py。所有输出路径须全新。
同时保存 ordinary-declarations 目录，其包含完整原始清单、原断言和全部 HELD 阶段。

整批原子执行：任一不支持记录阻止全部派发，不静默删例。非法或重复键 JSON 先保存
再拒绝。declared-records.json 保留原字节；effective-records.json 和 host-report.json
保存契约、声明/实际输入、追加头、建模字节及其 base64/哈希/长度、实现哈希和有序关联。
嵌套执行报告保留固定源码 SHA、客户端二进制与源码、实际配置/包含顺序/快照、
Rust 加载回执、MEX1 输入、版本和原始进程通道。原版读取回执仍 HELD。
不修改或推断任何官方输入/断言。observed 仅表示完整且关联的阶段记录，
**不**代表行为成功、官方断言通过、服务器状态一致或引擎兼容。

## 检查与安全

十项测试覆盖 GET 精确字节、POST 正文及有序重复头、HEAD、预期独立性、边界与错误
拒绝、整批原子性及重复身份、非法输入存档、真实完整 CRS 下 GET/HEAD/POST 事务关联
及客户端启动失败。既有后端和来源读取器回归仍适用。仅使用 Python 标准库，
无新增依赖/锁文件/生产 Rust/unsafe/FFI 契约。间接 detector、regex/PCRE2、Geo
（本配置未启用）及原版生命周期清单沿用 CRS-HOST-MATERIALIZATION-001.md；
功能测试不能替代独立 Safety 结论。

本地仍无权威上游宿主实现。CRS 旧 requirements 的 ftw==1.3.0 与 docker-compose
镜像摘要不能提供序列化、响应生成、服务器日志或匹配实现。未获取外部依赖/服务，
无外部流量或插桩。此交付使明确本地的普通实验可复现，不关闭宿主或原始断言缺口，
不满足 §2.2。
