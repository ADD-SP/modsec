# 禁用调试配置

加载器仅接受级别 0 和 4。`SecDebugLog PATH` 在加载期间打开或创建目标；级别 4 必须显式指定目标。失败以 `LoadErrorKind::Filesystem` 返回。级别 0 保持静默，不影响宿主可见的规则消息。级别 4 提供经原生测量的有限请求头阶段开始和结束记录，并关联进程内事务令牌。不复制 ModSecurity 措辞，也不声称覆盖其他阶段；另外，对求值实际保留的每条消息写入包含阶段、规则 ID 和事务内序号的关联标记；因此可区分匹配的 `log` 规则与未匹配事务，但不会复制规则控制的文本，也不虚构策略或安全结论。不会记录规则消息文本或通用求值结果。目标互斥锁避免记录内容交错；并发事务按获取锁的顺序串行写入，不保证请求开始顺序。写入失败以 `TransactionError::DebugLog` 返回。其他级别仍不支持。


## 配对的良性原生测量

可复现的离线 v3.0.17 原生测量保存在证据包 `0bd799de-ef67-49f7-a3c6-35255ea08539`（SHA-256：`41c42c3692e6850da3e41149b4606bcffeb0d177a8d3532ff9b07ab1f4ee5924`）。其中 `REPORT.zh.md` 记录精确 C++ 公共 API 夹具、全新私有临时目标、环境、原始输出及第二次运行的字节比较。在指定参考镜像中解包到私有临时目录，使用 `c++ -std=c++17 -Wall -Wextra -Werror client.cpp -o client $(pkg-config --cflags --libs modsecurity)` 编译并运行 `./client`；程序自行创建全新私有夹具，不接受路径参数。原生观测使用两条 phase 1 `pass,log` 规则（ID 731101/731102），依次运行匹配 `/apple` 和 `/pear` 的事务，无干预效果，且每个匹配事务保留一条消息。原生调试文件不含 `msg`/`logdata` 文本；这些属于独立的宿主/服务器日志通道。

对应的 Rust 公共 API 回归为 `crates/modsec/tests/debug_log_level.rs` 中的 `level_four_pairs_fruit_message_markers_with_the_matching_transaction`；运行 `cargo test -p modsec --test debug_log_level --locked` 可复现。测试使用全新临时目录和显式调试目标、共享不可变规则集及相互隔离的 GET/POST 事务，规则 ID 和 pass/log 水果标签相同。断言每个事务只保留相应消息，目标文件中每条规则恰有一条关联标记，且不泄露消息文本。此处有意不声称 URI/操作符求值诊断完全相同：该有限 Rust 子集发出请求头阶段边界和保留消息关联，而非所有原生调试事件。范围仅限这些良性同步 phase 1 用例。
