# 配置驱动的并发审计持久化

加载规则仍不会进行审计文件系统 I/O。宿主信任审计配置后，可显式调用
`rules.with_configured_audit(private_parent)?` 授权配置中的存储路径。返回的不可变
规则集持有同步 writer，克隆共享它。随后 `process_logging()` 自动序列化并持久化
每个符合条件的普通事务；不再要求独立选择 store 根目录，或逐事务创建 sink、
调用序列化器及 dispatch。

可运行会自行清理的公开 API 示例：

```sh
cargo run -p modsec --example configured_audit_garden --locked
```

宿主必须独占控制已存在的私有父目录及其子树，直到全部规则集克隆和事务被释放。
绝对配置路径必须位于规范化父目录下；相对路径相对于该父目录，而非工作目录。
拒绝父路径组件和已有符号链接。这不是任意路径服务，也不防御并发文件系统修改。
所有使用者释放后，由宿主负责清理。

## 配置与行为

- `SecAuditLogType Concurrent`、Native 格式及 `SecAuditLogStorageDir` 选择记录位置。
  索引可省略。`SecAuditLog`、`SecAuditLog2` 在授权时以追加方式打开，索引父目录必须
  已存在。两者都配置时均初始化，但仅向第二索引写行，与 native 一致。
- 初始审计引擎为 Off 时不初始化 writer 或路径。RelevantOnly 初始化 writer，但仅
  被选中的事务生成记录。复用现有规则/ctl 选择和审计部分控制。
- 文件布局为 `YYYYMMDD/YYYYMMDD-HHMM/YYYYMMDD-HHMMSS-ID`，时间采用事务创建时刻，
  通过现有本地时区策略投影。省略 ID 时生成引擎持有的进程内关联标识；显式 ID 优先。
  支持含普通标点的可打印 basename ID；不授权路径分隔符或空白 ID。
- 即使仅选择 AZ，HTTP 索引也保留 HTTP 元数据。每行关联实际路径、该记录段的字节数
  及 MD5。相同 ID/时刻追加到同一文件；各行描述对应追加段，native offset 字段仍为零。
- `SecAuditLogFileMode`、`SecAuditLogDirMode` 接受普通八进制权限，默认请求 0640、0750，
  受 umask 限制。仅创建时生效，不对已有条目 chmod。索引独立请求 0666，与 native
  fopen 一致，不受 FileMode 控制。私有父目录始终由宿主控制。
- 释放后重新授权会以追加方式重开记录和索引。一个树只能有一个 writer；克隆可跨同步
  线程共享。writer 私有 Mutex 排序完整记录/索引写入；无全局锁、worker 或异步运行时。
  不承诺跨进程协调或持久性。
- 默认 `process_logging` 生命周期仍幂等：每个选中事务自动尝试一次。记录目录/文件
  创建失败为非致命诊断，保留在 `Transaction::configured_audit_runtime_diagnostics()`，
  并产生 1 级调试事件。重复调用成功，不重试或重复诊断；后续事务仍可使用 writer。
  其它失败具有粘性，不盲目重试；后续调用返回 `PreviousFailure`。
  索引失败保留完整记录并停止 store 后续写入。
  恢复前须释放全部使用者并检查私有树。多路径初始化不是原子的。

## 限制与错误

本集成刻意不让规则加载本身授权文件系统访问。支持现有有限普通 Native 序列化器
（A/B/C/E/F/H/Z），不覆盖任意 native 部分或 JSON/Serial 配置 writer。须提供完整连接
和请求协议信息。未支持的选中部分、不完整信息、时钟投影及记录/索引写入错误返回结构化
`ConfiguredAuditError`，在 logging 中包装为 `TransactionError::ConfiguredAudit`，
而非静默丢弃记录；保留底层原因。记录创建失败改为保留操作名和原始强类型 I/O
原因的事务本地非致命诊断，与原生阶段成功返回一致。调试消息关联到事务，但不保证
逐字匹配原版。部分记录写入和索引失败的仅诊断兼容性仍未实现；初始化诊断见下文。

沿用现有时区查找限制，不声称支持 native 任意 TZ 路径和本地化月份名。已干预/失败
检查、重放导致的重复 logging、非常规 ID、其他权限语法、多独立 writer、轮转、崩溃
恢复、fsync、跨进程锁均为 **held（未执行）**，而非通过。证据与剩余范围见
`verification/configured-audit/REPORT.md` 及
`verification/gaps/AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001.md`。

原 `ConcurrentAuditStore::create` 默认不变：宿主独立选择全新根目录，排他创建文件，
权限 0700/0600，安全 TSV 索引；HTTP 索引 sink 仍须另行 opt-in。参见
[concurrent-audit.zh-CN.md](concurrent-audit.zh-CN.md)。

### 非致命写入器初始化诊断

显式授权后，打开索引和创建存储目录失败属于与原生兼容的非致命初始化失败，
包括索引或存储父目录缺失、索引目标为目录、存储父路径为普通文件。
授权成功；通过 `RuleSet::configured_audit_diagnostics()` 获取路径、操作和原始
`io::Error`。显示诊断区分 `Failed to open file` 和 `Not able to create directory`。
初始化不会递归创建缺失的父目录。

写入器保持禁用：所有阶段仍可执行，但不保存记录，即使后来目标可用也不会自动恢复。
再次显式授权可重试初始化。次索引或存储初始化失败时，已经打开的索引可能作为空文件
保留。仅解析仍不执行 I/O。配置、路径授权和路径检查失败仍为致命错误；授权子路径
被普通文件阻挡属于初始化失败，不属于越界。运行时记录目录/文件创建失败使用
上述事务本地非致命诊断 API。运行时记录/索引写入失败保留现有结构化错误及粘性行为；
部分写入、恢复和重复执行仍为保留范围。

H 节支持与限制见 [audit-section-h.zh-CN.md](audit-section-h.zh-CN.md)。
