# CRS 原始阶段成对执行：911100 有界方法用例

**状态：held；已记录实际执行和来源断言，不作兼容性声明。**

## 来源与固定版本

- 引擎源码 SHA：`419e8228bd43821c6ea980a1f99113eec7f5e09b`。
- CRS 夹具：`/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-911-METHOD-ENFORCEMENT/911100.yaml`。
- 原始夹具 SHA-256：`b12c087709d7d64b6dbab1ababf71db1ad9693f9b099fdc9f2ec60d3fd0e89cf`（精确源字节保存在本目录）。
- 已解析清单工件 `89b04272-d1e1-4cf5-8110-c27626cff70a`，SHA-256 `ae9579df1f8dcca89f00e22bdc229be0c166b83bb51d396c896d7dbbd2ca8391`。
- CRS 启动配置：未修改的 `verification/crs_offline/fixed-startup-profile.conf`，SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`；两端都选择完整规则图，执行前后快照未变。
- 声明的 CRS 来源：`af4996c059bb1bdfc269f685b5c816d33027f242`。`/opt/crs-reference/verify.py` 按 `/opt/crs-reference/SHA256SUMS` 验证了本地 1426 个文件；`profile.json` 声明了来源/归档固定值。安装树没有 `.git`，指定 CRS 归档也缺失。因此该证据可佐证来源，但不能将当前树以密码学方式绑定至指定提交；来源仍为 held。

## 实际成对观测

从清单解析原始用例后，执行前验证了原始源字节及 `(路径、哈希、测试序号、阶段序号)`。原文件测试 1–5（序号 0–4）每项各含一个阶段：`GET /get`、`OPTIONS /options`、`HEAD /head`、带原始 `test=value` 数据的 `POST /post`，以及 `TEST /test`。原始预期要求序号 0–3 不出现 911100，序号 4 出现 911100。没有修改任何夹具。

每项用例均由两个实际本地客户端加载固定的完整 CRS 配置，并执行全部六个声明的宿主策略阶段。每阶段结束后分别快照 Rust 事务持有的消息视图和参照库存储的有序 `m_rulesMessages`。谓词观测不使用 callback 记录。每项的两端最终有序规则 ID 完全相同：序号 0–3 为空，序号 4 为 `[911100, 949110]`。五项原始预期均使用非空复数 `*_ids` 谓词。由于 go-ftw 组合语义未解决，逐 ID 观测仅保留为诊断信息，原始断言结果均为 **held**。官方 go-ftw/服务器测试结果也为 held。

五份完整逐例报告、生产者原始 transcript、原始输入、阶段观测和谓词结果均在 `report.json`。显式 Rust/native 客户端和独立的 Rust `engine_stage --file-profile --ftw-host` 路径均报告执行完整；每项在三端的最终有序存储 ID 相同。原始复数谓词均保持 held；逐 ID 结果仅为诊断。Rust 显式客户端来源读取回执与配置规则图匹配；未修改的 native 公共加载器不提供来源读取回执。FTW 宿主模式按固定 `ngx_http_modsecurity_pre_access.c` 在空请求体时仍调用请求体处理。尽管实际执行了五个阶段，完整性门槛下 **完全可靠的原始配对阶段为零**。累计计入覆盖率为 `0/5334`，不是五项。

## 明确保留的阻塞项

- `processConnection` 需要本地元数据；桥接使用 `127.0.0.1:12345` 作为适配值，并非实测 go-ftw 对端地址。每份执行记录均保留此情况。
- native 完整规则图来源读取回执不可用。
- 未物化 Albedo 实际 `net/http` 生成的响应头及外部 connector 的精确响应/反馈生命周期。空默认 200 有源码依据，但不能证明所有宿主可见响应头或回调。
- CRS 树与指定提交的绑定仍不确定，如上所述。
- §5.3 比较范围限于完整阶段返回顺序和有序存储规则消息 ID；其他适用观测、宿主状态、审计 sink 或官方套件行为均未通过兼容性验证。

## 复现与检查

```sh
python3 /opt/crs-reference/verify.py
cargo build --locked -p modsec-unit-replay --bin modsec-explicit-execution
c++ -std=c++17 -Wall -Wextra -Werror verification/crs_offline/explicit_native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/explicit-native
python3 verification/crs_offline/original_stage_pair.py <inventory.json> \
  /opt/owasp-crs-4.31.0/tests/regression/tests \
  REQUEST-911-METHOD-ENFORCEMENT/911100.yaml <序号> <新的输出目录> \
  --rust target/debug/modsec-explicit-execution --native /tmp/explicit-native
```

清单 SHA 必须与上文一致；序号 0–4 每次使用新的输出目录。该源码版本上的 `cargo test -p modsec-unit-replay --locked`、`cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`，以及聚焦的 `test_original_stage_pair.py`、`test_stored_observations.py`、`test_host_response.py` Python 测试套件均通过。未修改生产引擎、依赖或 `unsafe` Rust 代码。未使用外部网络或服务器。
