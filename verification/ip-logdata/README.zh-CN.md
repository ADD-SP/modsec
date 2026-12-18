# 集合日志值的字面量保留（T2908）

## 设计与范围

实现前从初始 `72a6711b58d7353cdafdbf7d7ab3dac61b101c69` 快进到
`e004aee19701ef9de863d23c588474fc4e8ffa43`，确认已含合并的 #1402。
引擎修复提交为 `7867ce85ab1d261f9de80eaecf4b34ad1d736b1a`。

保留文本分词器逐个传递原始宏。此前 IP 和 RESOURCE 读取把已存值插入
临时模板，再次解析。现在直接返回读取到的字节；百分号、花括号、未知宏
外观、二进制与空值都是数据，不是新模板。其他宏、原始语法校验、缺失成员、
平坦嵌套选择器及单数/复数匹配上下文保持原路径。不改赋值解析器。
#1406 作者确认普通日志渲染消费已展开值，不会再次展开，无渲染冲突。

回归覆盖点/冒号读取、相邻正常宏、显式存值谓词、嵌套选择器控制、相关
请求头消息、后续事务读取旧 IP 字面量、二进制/NUL、空值/缺失成员及既有
非法成员测试。RESOURCE 同根因一并修复。原始模板的有意展开保持开启，
例如 TX.fruit 仍得到 pear。

限制：不增加消息模板或赋值操作数的通用集合宏支持。尝试组合
`msg:%{IP.copy}` 与 `setvar:TX.readback=%{IP.copy}` 的测试返回
`State(InvalidMacro("IP.copy"))`；这两个独立解析路径不在本补丁内。
这里显式读回采用 IP 谓词，不宣称支持从 IP 赋值到 TX。
不宣称全部日志/调试/审计等价、官方测试跑完、随机验证、§2.2 切换、
覆盖率达标或最终验收。

## 实测证据与复现

制品 `f6eebc45-aa85-4d7f-9ca6-92b1850bd2e7`，SHA-256 为
`c39889b151095d51ec3ca0a52e0b6580cc4696f6b353bc17edc50d56754607e8`，
保存输入、双方原始执行记录、隔离命令与环境文件、摘要、版本及构建/测试日志。
仅用原版 v3.0.17 公开 API；无插桩，版本日志核对附录 A 源码包哈希。
T2896 原例及预期未改。

修复前 14 对中 13 对一致；single-pass 双方均存字面量 `%{TX.fruit}`
（谓词确认），但 Rust 日志得到 pear。修复后 14 对一致，包括原反例。
额外十个固定、无害的 IP/RESOURCE 本地对照在可靠完成、状态和保留消息上
一致；其他原始通道保留但未由此比较器认证。四项工具测试涵盖相等、差异、
状态、进程和缺失观测控制。固定输入不是随机生成器，也不替代官方测试。
命令与英文版一致：

```sh
export CARGO_NET_OFFLINE=true
cargo test -p modsec --test collection_state --locked --offline
cargo test -p modsec --lib --locked --offline
cargo build -p modsec-reference-regression-replay --locked --offline
c++ -std=c++17 verification/modsecurity-regression/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2896-native
python3 -m unittest discover -s verification/ip-logdata -p 'test_*.py'
python3 verification/rule-msg-ip/reproduce.py /tmp/T2908-original-new
python3 verification/ip-logdata/reproduce.py /tmp/T2908-variants-new
```

检查分别记录：受影响集成目标 133 项通过，库测试 343 项通过。增加 RESOURCE
字节断言后，定向库测试 3 项、集成模块 4 项通过。无预热干净容器在继承配置、
锁定离线条件下构建 7867ce85 引擎源码通过；初次因本地缓存缺 json-event-parser
失败，复制已有 Cargo 注册表缓存后通过，无联网或删除 target。
工作区（含 §2.1）、Clippy 与 nightly fmt 单独由任务
`job-0000000000005038` 在 7867ce85 执行，不能从定向测试推断其结果。

## 工程边界

无依赖/锁文件变更，§6.2 无新增直接或传递版本；无公开 API 变更。
无新增/修改 unsafe 函数、块或 impl。作者 §6.4 间接范围评估：既有集合读取、
锁、Vec 所有权、保留分词/宏例程；提前返回避免第二次宏解析，不引入 FFI 调用，
不改 Send/Sync、请求借用或 FFI 生命周期契约。仍须在发布 head 独立安全评估，
不构成安全证明。结构化 Gap 保持开放，待独立复验与合并。
