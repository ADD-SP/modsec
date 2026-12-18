# 参数名分组的完整来源顺序

本离线夹具保留 T2764 的普通规则及通过 v3.0.17 原版公开 API 得到的
观测，并在 T2770 中重新执行。`cases.tsv` 每行用制表符分隔用例 ID、
规则文件名（不含扩展名）、URI 和请求体（允许空值）。`native.out`
用 `CASE` 标记连接原版标准输出。每例加载一次规则，依次运行指定请求和
独立的空请求，各执行五个阶段。Rust 永久回归核对有序保留消息及阶段成功
结果，不把不可观察的内部顺序作为兼容性要求。

运行永久回归：

```
cargo test -p modsec --test ordinary_macro_setvars name_source_grouping --locked
```

使用本地未经修改的原版安装重新生成观测：

```
c++ -std=c++17 verification/name-source-grouping/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/name-source-native
python3 verification/name-source-grouping/replay.py /tmp/name-source-native \
  > /tmp/name-source-native.out 2> /tmp/name-source-native.stderr
cmp verification/name-source-grouping/native.out /tmp/name-source-native.out
```

客户端只接受本地夹具路径和无害的 URI/请求体字符串。原版输出记录加载、
阶段返回/干预及完整保留规则 ID、消息和 logdata 快照。消息按十六进制无损
编码。Rust 测试把 `Outcome::Continue` 映射为原版的成功且无干预；原版默认
状态码 200 不表示 Rust 发生额外干预。事件不排序、不合并。原始 stderr
回调输出保存在任务证据中；回调格式及不确定的原版 ID 不作为快照断言。

控制例覆盖三类参数名集合、裸/字面量/斜杠选择器、查询/表单/混合来源、
阶段 1–3 匹配、全部五阶段快照、捕获、t:none/t:lowercase、
unconditionalMatch、重命名、原始 T2371 正向/镜像/不同名/不匹配控制及
独立空事务。完整测试活动和排除范围按
`../gaps/T2770-NAME-SOURCE-GROUP-001.md` 标记为待执行。
本报告不声称一般兼容性，也不是修复的独立验收结论。
