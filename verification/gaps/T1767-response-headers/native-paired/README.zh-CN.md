# T-1767 同夹具补充实测

agent-4225 参与设计侧官方原版 v3.0.17 C++ 公开 API 实测，非独立验证或 Safety 结论。实际 UTC 起始时间见 observed-time.txt；原始证据 f404d333-c1a1-44af-b8a0-341d228b0c41 保持不变。来源、编译配置、许可及发行说明中的公开公告摘录沿用并保留；不声称穷尽当前公告，未测试公告行为。无仓库修改、插桩、套接字或流量。

与作者配对输入：在 phase1 前按 X-Fruit=apple、Content-Type=text/plain、X-Fruit=pear 顺序附加。text/plain 仅为作者提供的普通合成头值，未探测正文或协议。九种时序、空值、未附加、新事务及增量场景均重跑。processURI 参数顺序为 /fruit、GET、1.1；SecRequestBodyAccess On 确保实际执行 phase2；响应正文关闭且没有正文。phase3 仅推进阶段，无标量观测，规则均 pass/log。

参考镜像临时目录运行 `sh reproduce.sh`；client.cc 是可编译执行客户端源文件，二进制仅在 /tmp，不打包。78 条规则及生成器、24 条计数复制规则、原始输出、保序规范化 JSON 和校验器均保留。未运行 Rust 构建、测试、Clippy、格式化或前后对比；这些由作者负责。

两套规则各验证 27 个阶段快照。总数/命名数：预附加三个阶段均3/2；阶段间附加依次0/0、3/2、3/2；后附加0/0、0/0、3/2；未附加/新事务均0/0；空值均1/1且普通值确实为空；增量1/1、3/2、3/2；单值均1/1。名字计数相同。完整值顺序 apple、pear、text/plain；名字 X-Fruit、X-Fruit、Content-Type：同键重复顺序保留，而非跨键全局插入顺序。旧 TX 副本后续读取不变，回调与最终公开保留消息逐条一致。

新增计数复制夹具中，`&RESPONSE_HEADERS @ge 0` 使用 `setvar:'tx.total1=%{MATCHED_VAR}'`，后续 `TX:total1 @rx .*` 读取。预附加 phase1 的计数及 TX 读回均为3。四类计数选择器在全部快照复制/读回均符合预期，未附加也复制0。精确源语法见 counts-copy.conf；等值计数语法见 rules.conf（@eq 3 / 命名 @eq 2）。

局限：仅这些普通合成夹具；不作广泛兼容、Gap 关闭、Rust API 生命周期/线程或 §6.4 结论。不覆盖非法顺序、删除、正则选择器、大小写变体、非文本、phase4+ 或无关标量/tag/ById。
