# 显式启用的并发审计存储

另有显式授权的自动配置路径持久化，见 [configured-audit.zh-CN.md](configured-audit.zh-CN.md)。
下述默认 adapter 合同不变；新集成不会自动启用它。

`modsec::concurrent_audit::ConcurrentAuditStore` 是用于
`Transaction::dispatch_audit_record` 的同步宿主适配器。规则仍不会打开审计路径。
宿主须在**自己拥有的隔离私有临时目录内，使用尚不存在的子目录**显式创建存储，
绑定 Concurrent `AuditDestination`，再为每个事务借用一个 sink。
规则中的目标路径只作为不透明的路由标记。

可运行且自行清理的合成示例：

```sh
cargo run -p modsec --example concurrent_audit_garden --locked
```

正常顺序：加载一次，共享不可变规则集和存储；每个事务执行至日志阶段，序列化符合条件的记录，
调用 `store.sink(id, "20261218-120000")`，然后向该 sink 分发记录。
对于当前支持的普通 Native 分节，即使路由为 Concurrent，也能用 `serialize_audit_serial`
生成记录字节。原有 Serial 投递与自定义 sink 保持不变。
未完成日志阶段、审计关闭或未配置目标时，分发仍返回 `None`，不会写入存储。

## 存储契约

- 宿主保证记录中的身份/时间与 sink 元数据一致。ID 为 1–128 个 ASCII 字母、数字、
  下划线或连字符。时间标签必须具有 `YYYYMMDD-HHMMSS` 的结构；适配器不验证日历日期，
  不读取时钟或时区，也不解析或改写记录字节。
- 布局为 `YYYYMMDD/YYYYMMDD-HHMM/YYYYMMDD-HHMMSS-ID`。文件采用排他创建；
  重复的 ID/时间组合报错，不追加、不覆盖。不同 ID 可以使用相同时间标签。允许空记录。
- `index.tsv` 每次成功写入产生一行：
  `id<TAB>相对路径<TAB>字节长度<TAB>md5:小写十六进制<LF>`。
  MD5 仅作关联元数据，不是完整性或安全保证。索引关联实际字节、长度、路径和 ID。
  **这不是原生含 HTTP 元数据的索引格式。**
- Unix 根目录/子目录请求 0700 权限，文件请求 0600（受 umask 影响）。其他平台由宿主
  控制访问权限。不模拟权限指令。宿主须独占控制父目录及目录树，禁止外部并发修改；
  该适配器不是任意路径存储服务。
- `ConcurrentAuditStore` 为 Send + Sync。每个存储自己的互斥锁协调有限数量同步线程的
  完整记录/索引写入及建目录。不使用进程全局锁或后台运行时。共享存储的磁盘写入串行执行，
  不是并行磁盘 I/O。每个根目录只使用一个存储，不支持跨进程使用。
- 文件及索引 flush 至操作系统，不执行 fsync。成功表示两次写入已完成，不保证崩溃持久性
  或跨文件原子提交。不提供轮转、配额、重开/重启、分布式协调或异步 I/O。
- 根目录已存在则创建失败。文件/目录错误通过 `ConcurrentAuditError` 保留底层 `io::Error`。
  记录写入失败时尝试删除部分文件。索引写入失败时保留完整记录，索引可能含部分行，
  同时禁止该存储的后续写入。释放所有使用者后检查宿主拥有的目录树以恢复，不要盲目重试。
- 释放存储会关闭句柄，但保留文件。宿主在所有事务、sink 和存储使用者结束后，仅删除自己
  拥有的临时目录树。不隐式清理，也不执行外部命令钩子。

## 兼容性边界

原生 v3.0.17 按相同的日期/分钟/秒-ID 层级生成逐事务文件，并索引路径、长度及 MD5。
本部分实现提供这一有意义的存储能力，但采用较小的索引结构、显式宿主时间/ID、
全新根目录所有权和排他创建。不支持原生重复 ID 的追加行为、完整 HTTP 索引字段、
自动配置存储、第二索引或存储权限指令。记录序列化仍受现有分节/格式限制。
不能把类型化路由或本适配器视为完整的原生 Concurrent 兼容支持。

证据及通过公开 API 执行的新鲜普通 apple/pear 对照位于
`verification/concurrent-audit-storage/REPORT.md`；独立确认仍待完成。
回归覆盖宿主显式启用、选择/生命周期、有限八线程使用、精确字节/索引元数据、
ID 边界、重复创建及索引错误。


`SecAuditLogStorageDir` 现在按原生普通路径语法验证并接受，通过
`RuleSet::audit_storage_dir()` 保留（最后值生效；缺省为 None）。
它不会打开或创建路径、改变不透明目标令牌或自动绑定存储。
宿主仍通过 `ConcurrentAuditStore::create` 显式选择私有根目录；
接受配置并不授予文件系统访问权限。
运行时和 HTTP 索引差异由 AUDIT-STORAGE-DIRECTIVE-001 和
AUDIT-HTTP-INDEX-001 跟踪；参见
`verification/audit-storage-residuals/REPORT.md`。

## 可选的原生 HTTP 索引

审计符合条件且日志阶段完成后，`tx.http_audit_index()?` 会保存 HTTP 元数据，
即使只选择 AZ。将快照及 `AuditSerialContext` 交给
`store.http_sink(metadata, context)?`，然后继续使用
`tx.dispatch_audit_record(&bytes, &mut sink)`。宿主须在记录字节中使用相同的
事务标识和本地时间。上下文的 boundary 不使用；时钟来源由宿主提供。
日期和 UTC 偏移会验证，不修改进程全局时区。

可选行遵循 v3.0.17：Host、客户端、Basic 认证用户、本地时间及偏移、带引号的
请求行、状态、追加的响应长度、Referer、带引号的 User-Agent、ID、再次 Referer、
绝对记录路径、零、六位小数记录长度和 MD5。HTTP 字节不经过 UTF-8 转换或额外
转义（与原生一致）；缺失或空的可选字段为短横线。响应长度遵循媒体和长度限制，
不是 Content-Length，也不依赖响应检查开关。文件名仍为 `index.tsv`，原有
`sink` 的 TSV 格式不变。使用固定格式的读取器时，一个 store 只使用一种格式。

范围限于完整宿主附加的普通请求/响应及现有 ASCII ID/存储限制；不增加规则路径
自动持久化、流式响应追加、重启恢复或任意原生文件布局。不宣称已独立验证控制
字节、内嵌 NUL 或特殊认证写法的兼容性。宿主不得修改私有存储树，在创建相对
根目录时不得改变工作目录。创建时根目录转为绝对路径；原 TSV 相对条目不变。
