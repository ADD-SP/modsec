# 普通规则处理调试证据

作者侧离线良性 QA，基准为未经修改的 ModSecurity 3.0.17。不新增生产原生依赖，
不修改原生源码，不使用官方输入/驱动、插桩、外部输入、敏感数据或流量。双方规则
均为内存中的合成园艺标签；原生固定文件名 `garden.debug` 仅在 `mktemp -d`
私有临时目录内创建，退出时删除。

在仓库根目录运行：

```sh
bash verification/ordinary-rule-processing/run.sh
python3 verification/ordinary-rule-processing/normalize.py
cargo test -p modsec --test message_logging --locked host_debug
```

脚本只记录白名单版本/发布包哈希、原生公开返回值/日志/保留消息、原生原始诊断，
以及 Rust 公开 `Observer::on_debug` 输出。调试与 `on_log_delivery`、保留消息独立。
规范化移除原生时间戳，将三个新事务映射为 1/2/3，按原调试顺序比较
`(事务, 阶段, 规则, 结果或原因)`。不从日志或保留消息推断调试。六条配置排除
原因和三个相邻规则结果相等；实际日志/保留通道各有两条 fern，分别断言。
原生阶段返回值 1 与 Rust Continue 都映射为成功。

`rust-before.raw` 来自独立临时检出的指定基线
`38e263ebe1d25c0c4ece2cc1f01225ca5fb36467`，使用相同夹具和示例，
仅将 `RuleProcessing` 替换为当时最高宿主阈值 `Audit`。复现时将夹具、示例复制到
该基线，替换该枚举值后运行 `cargo run -p modsec --locked --example ordinary_rule_processing`。
基线不存在级别 9；这是缺失能力对照，不是同级别比较。基线无排除原因，
日志/保留结果一致。

配对范围为三个新 GET/POST/GET 阶段一事务、配置标签排除及活动相邻规则。
测试另含 ID/消息排除与阶段 2/3/5，但不声称这些也完成了原生运行时配对。
完整原生调试措辞/值/数量、控制/链、原生重复求值及跨通道时间顺序不在范围内。
父调试 Gap 不关闭。结构化条目见
`verification/gaps/ORDINARY-RULE-INAPPLICABILITY-DEBUG-001.md`。

原生构建命令：
`g++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-rule-processing/native.cpp $(pkg-config --cflags --libs modsecurity) -o <private scratch>/native`。
运行只设置 `LD_LIBRARY_PATH=/usr/local/lib`。稳定 Rust 沿用 Cargo 设置，锁定依赖，
不覆盖编译标志。记录的发布包哈希符合附录 A。无依赖变更。
