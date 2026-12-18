# 显式离线执行后端

这是可工作的双端公开 API 后端，**不是 CRS 套件执行器**。它原样加载
`fixed-startup-profile.conf`：真实 CRS 4.31.0 setup 示例、按顺序的全部
27 个规则文件及其数据引用。两端读取同一配置，不修改官方输入、规则或预期。
没有套接字、上游 HTTP 服务、`/reflect` 实现、参考行为模拟或插桩。它独立于
YAML 导入和合成加载控制；导入调用方提供全部显式宿主输入后，可调用
`explicit_execution.execute`。

## 复现

在授权离线镜像的仓库根目录运行：

```sh
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 -m unittest discover -s verification/crs_offline -p test_explicit_execution.py -v
python3 verification/crs_offline/explicit_execution.py \
  verification/crs_offline/fixtures/explicit-execution/ordinary.json \
  /tmp/explicit-results --rust target/debug/modsec-explicit-execution \
  --native /tmp/explicit-native
cargo test --locked -p modsec-unit-replay
cargo +nightly fmt --all -- --check
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
```

输出目录必须尚不存在。保留继承的 Cargo 设置，不清理共享 target。JSON
报告保存源码 SHA、精确输入和传输字节、公开客户端源码/二进制哈希、命令参数、
允许列出的工具版本、执行前后配置/规则/数据标识、原始 stdout/stderr（另有独立
文件）、错误及退出码。不收集完整环境、凭据、注册表配置或缓存端点。原生运行时
版本在 `VERSION` 原始记录中。验证 Rust 公开加载器的读取收据与文件字节一致；
原生公开加载器没有读取收据，因此该项明确 held。文件快照不冒充读取收据。

## 显式输入及宿主策略

`ordinary.json` 是普通的**合成** GET `/example`，响应由本地明确提供，
不是对上游响应的适配。列表每项含非空 `identity`、`input` 和可选
`expectations`。标识可含来源路径/哈希、测试/阶段序号或调用方标签；始终保留
原始 JSON 字节和源序号。保留预期但不判定。所有输入键均必需：

- 小写十六进制字节字段：`method`、`uri`、`protocol`、`remote_addr`、
  `remote_port`、`server_addr`、`server_port`、`body`、`response_protocol`、
  `response_body`。
- `headers`、`response_headers`：有序 `[name_hex, value_hex]` 列表，保留重名、
  空值、非 UTF-8 和 NUL 字节。
- `response_status`：显式整数 100–599，不是干预的投影。

缺少响应字段、未知字段（包括原始 HTTP/reflect 指令）、非法十六进制、原生
C 字符串参数中的 NUL、非环回连接元数据或无法表达的协议/端口，都将该记录
标为 held 并保留原因。不猜测请求、正文或响应默认值。协议必须显式为
`HTTP/<数字>.<数字>`；仅为原生 `processURI` 去掉请求协议的 `HTTP/` 前缀，
因为该 API 自行添加前缀。两端均不发送网络流量。JSON 语法错误/重复键令整个
文档报错；解析前已写出精确文档。不静默过滤。

合法记录按顺序在每端复用一个规则集、创建独立事务。held 记录不执行，保留源序号
到执行序号的映射；因此跨被省略事务的持久化验证也属于 **held**。显式宿主策略
依次调用连接、请求头、请求体（包括空）、响应头、响应体（包括空）及日志阶段，
各一次。响应仅在真实响应边界提供，不根据干预推导或改写。之前的错误/干预不会
令此宿主跳过后续调用；保留所有拒绝。Rust 正文提交及原生追加结果与阶段结果分开。

## 观测及限制

`TX`/`END` 绑定执行序号和实现的事务标识；`PHASE` 保留实际返回/错误和原生
干预字段（状态、暂停、disruptive、URL、日志）。每阶段调用原生干预 getter，
可能消耗待处理干预；这是明确的连接器策略，不代表某个服务器连接器。Rust
阶段结果保留公开 deny/redirect/error 详情。`MESSAGE` 快照保留有序出现位置、
事务、规则及阶段；Rust context 含来源位置，原生日志也含来源信息。
`MESSAGE_BYTES` 保存 Rust 按索引公开的 message/logdata/tag 字节投影，区分
缺失和存在但为空。`CALLBACK` 是独立通道，不由保留消息重建。Rust 最终
`RETAINED` 视图另列；不在旧 message/context 视图中的项，公开 API 无逐项阶段
关联，该关联保持 held。

不做归一化或相等判断。不把原生格式化日志字节等同于 Rust Debug 投影。审计
输出、完整变量读取、持久化集合等价性、宿主反馈、原始 HTTP 解析及上游行为均为
held。Rust 在构造事务时预先附加 URI 和头，原生在连接后提供；任何由该时序
产生的可观察差异保持 held，不假定等价。

`dispatch: observed` 仅表示两端输出完整、绑定的阶段轨迹，不表示阶段成功、
行为一致或满足预期。错误仍是原始证据。不完整执行、启动失败/超时或来源变化均
为 held。兼容性和预期判定始终 held。本工作不运行官方 CRS 套件，也不满足
§2.2 切换条件。没有完整显式响应的原始请求保持 held，不能代入此合成响应。

## 测试、依赖及 unsafe 清单

九项实质测试覆盖精确二进制/重名头传输、非法及缺失值、不完整/重复/关联错误
观测、GET/POST/GET 已知 403 及事务隔离、阶段 2–5 日志/正文控制、真实完整 CRS
图上的普通请求、显式 held、启动失败、加载错误留存及客户端截断输入。合成规则
配置与完整 CRS 配置分离，绝不替代完整 CRS。

无依赖/锁文件变更，无生产引擎修改，无新增/修改 Rust `unsafe` 或 unsafe impl。
新二进制通过既有安全公开加载、事务、观察器和正文 API，间接触达
`modsec::detector::{detect_sqli,detect_xss}` 的 C 调用及既有 PCRE2 包装；契约
未改变。原生客户端生命周期清单：engine/rules 比每个事务长寿；callback 的
`RuleMessage` 仅同步借用；字符串/头/正文在 API 调用期间有效；每次观测初始化
`ModSecurityIntervention`，之后恰好一次调用官方 helper 释放 API 拥有的 URL/
log 缓冲区。参考库仅用于验证，生产 Rust 不链接它。已请 Driver 在合并前安排
这些间接路径的专职 Safety；常规测试不替代 Safety 结论。

## 可选固定本地普通宿主

`PINNED_HOST.zh-CN.md` 说明显式选择的 ordinary-local-http-host/1 执行器。
它在此后端之前提供确定性的本地请求头分帧和 HEAD 响应处理，保存建模字节与实际输入
回执。它不是上游 go-ftw/服务器适配；原始断言、reflect、完整日志及官方默认值仍 HELD。
既有显式执行不变，不会隐式应用此契约。
