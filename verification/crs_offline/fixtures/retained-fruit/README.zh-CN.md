# T-1983 合成 fruit 保留消息观测

## 范围

这是参与设计者用固定、良性合成规则编译并运行的原生 C++ 小客户端记录，直接读取未经修改的 ModSecurity v3.0.17 公共 API `Transaction::m_rulesMessages`。它不是 Rust 独立验证、验收、覆盖率或兼容性证明。规则仅作用于本地合成请求；无网络流量、回调、钩子、插桩、审计文件或干预查询。`SecAuditEngine Off`。

## 输入和运行

`fruit.conf` 为完整 LF 物理配置，SHA-256：`d39bc2389435ee5067e863266cdd395b2662c5cad4759dd27ac7619fa84373c8`。`rust-input.txt` 含相同规则字节的十六进制帧，随同 `--stage --retain-v1` 输给 Rust 生产者。两事务顺序固定为 GET `/fruit`、GET `/vegetable`，HTTP/1.1，无请求头或请求体。完整命令、编译器/运行库许可版本和出处见 `README.md`、`environment.txt`。

## 原始观测

`native.stdout` 和 `rust.stdout` 分别保留原始标准输出；stderr 单独保留且不用于推断日志。原生 v3.0.17 的 LOGGING 快照：第一事务有位置 0/1，规则 73021/73022；第二事务列表为空。规则 73021 的 message 为 UTF-8 `apple-label`、data 为零字节、有序重复 tags `fruit`,`fruit`；规则 73022 的 message/data 是零字节且无 tags。空原生字符串只证明测得的空字节，不证明动作缺失。73022 的规则源文本未声明 `msg` 或 `logdata`。只使用 LOGGING 快照一次；HEADERS 和 LOGGING 是同一列表的两次快照，不重复计数。

Rust KAT 在本地真实运行当前 `modsec-unit-replay --stage --retain-v1`，通过既有 `convert_rust` 转换及 `paired_report`。该报告如实保留数据，但没有伪造 producer load/transaction association 收据，所以 actual 判断及两端比较为 unavailable。负例更改顺序或缺失 native side 时也保持 unavailable。结果不是状态相等、来源真实性或兼容性结论。

转换回归 KAT 会拒绝越界或缺失的 load ordinal、缺少 load-instance 回执、空或重复事务 ID，以及不完整事务记录。生产者本地事务 ID 仅用于关联，不能作为 native/Rust 两端的连接键。此原生生产者实际观测了输入字节与 load 调用关联；本夹具不能证明两端 inventory 声明或 profile 等价、回调注册、动作是否存在，也不能支持一般兼容性结论。只有两端都提供与 inventory 绑定且匹配的显式 load observations，paired-report gate 才可能判定；仅标签一致并不足够。
