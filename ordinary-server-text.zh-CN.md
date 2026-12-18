# 普通服务器消息文本

`Transaction::ordinary_server_log_text()` 将实际保留、实际投递的普通服务器消息
渲染为以换行分隔的 v3.0.17 文本回调记录。它不读取预期谓词、不重跑规则，也不从
规则文本推测缺失事实。记录保留源码、行号、规则 ID、元数据、原始字节消息与
logdata/tag、匹配解释和引用、主机名、解码后的无查询 URI 及事务关联。
unique_id 使用真实 Rust observer 事务 ID；对照端随机 ID 只能按事务一一映射，
不能全局合并。应使用带源码标识的加载 API 提供实际声明标签。

有限支持范围为独立 SecAction（匹配解释确实为空）、无转换的正向 method
streq/unconditionalMatch，以及具有 `ArgumentSubstringMatch` 来源信息的 query
contains 形式。其他匹配解释、缺失源码/关联事实以及干预记录，均令**整个流**返回
`ServerLogTextError`，不会给出部分成功。运行时错误、body parser 诊断、任意 regex/
chain 引用和完整 error log 语义不属于此 API 的已实现范围。调用者不得把错误当作
空日志。事务执行不完整时 REG 客户端不发布服务器日志流，并单独保留实际不可用原因。

此公共渲染器与 native audit H 共享保留记录的字段格式化逻辑；审计选择、目标和
配置写入器不变。新增 method unconditional 事实也补充了此前 H 缺失的解释。
没有新增或升级依赖，锁文件不变。新增代码均为安全 Rust，既有 operator FFI
契约及调用条件未改变；仍须独立按 §6.4 核对直接和间接受影响对象。

## 复现已筛选的原始子集

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
 /opt/modsecurity-3.0.17/test/test-cases/regression --ordinary-server-logs \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/reg-server
CARGO_NET_OFFLINE=true cargo test -p modsec --test message_logging server_text --locked
CARGO_NET_OFFLINE=true python3 -m unittest discover \
 -s verification/modsecurity-regression -p test_full_inventory.py -k ordinary_server
```

输出目录必须尚不存在。选择仅包括原始
`misc-escaped-quote-after-macro-expansion.json` 五例和无匹配的
`variable-REQUEST_METHOD.json#1`，已检查它们只涉及本地普通 method/message 行为，
不含上传、凭据、hook、持久化、外部资源或网络事务。原始字节和预期不变。原清单中
其他所有 ID 仍明确标为 held。完整观察模式在独立、禁止 socket 的临时根目录中
调用未经修改的已安装 v3.0.17 公共 API。现有适配器保存原始帧、日志、命令、版本、
哈希及不可变原始输入。Rust 现在把既有 debug prelude 和原始规则作为两个带标签的
源码单元加载，保留原始 file/line 字段。

已知答案控制仅规范化事务 ID，再比较两端完整真实普通流，包括 method
streq/unconditionalMatch、SecAction 和 query contains。不存在的谓词在两端都必须
失败；不支持的 regex 和干预在 Rust 上必须保持 held，不能依据部分流判通过。
原始谓词通过不等于完整日志兼容，也不等于 §2.2 完成。差距
`REG-ORDINARY-SERVER-TEXT-001` 保持开放，等待独立复验及其他 operator/runtime/
intervention 范围的实现。

### 作者实测结果

证据位于 `verification/modsecurity-regression/evidence/T2895/`。五个原始非空
error 谓词在两端通过。第六例的普通服务器日志两端均为空，但其**原始 debug 谓词
在 Rust 端失败**，因此命令如实返回 1。该失败保留且未被屏蔽，对应仍开放的
`REG-DEBUG-OBSERVABLE-COVERAGE-003`，不能把整例计作日志兼容通过。
所有更广范围的对比仍属部分验证。

## 主线 #1418 集成
当前检查及原始结果见[中文报告](verification/modsecurity-regression/evidence/T2895/main1418/README.zh-CN.md)。不关闭Gap，不声明完整等价。

## 当前主线 8dc3adb 集成
保留服务器文本和终止规则版本两组回归；[检查和范围限制](verification/modsecurity-regression/evidence/T2895/main1417/README.md)。未关闭差距。
