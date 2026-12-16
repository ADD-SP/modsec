# T-1456 参与设计实测（不是独立复验）
任务基线：adc08a89e4e5594998403d8fb882e4a18d959da8。
仅在临时容器使用未修改的已安装 v3.0.17 C++17 公开 API 和 Rust 基线公开 API。
没有修改仓库或生产实现。附件保存源码、输入、规则、锁文件、环境、命令和原始结果。

复现：解压至 /tmp/namecounts，基线检出至 /workspace，
执行 bash /tmp/namecounts/run.sh；输入 inputs.tsv。
单项：cd /tmp/namecounts; ./native configs/00.conf inputs.tsv
然后 /workspace/target/debug/namecounts-baseline configs/00.conf inputs.tsv。
两端读取同一物理规则和输入，每规则集加载一次，依次新建五个事务。
00/01 为 GET/POST 名称计数，02 合并名称计数，03/04 参数计数，
05–07 直接名称文本，08/09 apple 名称成员。minimal.conf 保存两行最小差异。

原版接受全部规则；Rust 对 00、01、minimal 返回强类型 Unsupported
（unsupported count target），这些 Rust 规则没有执行或保留消息。
Rust 接受 02–09；所测输入的保留规则 ID、消息和 logdata 与原版一致。
阶段1记录在阶段2仍保留，立即再次读取不变。
两端阶段继续（原版返回1，Rust Ok(Continue)），但未以继续推断匹配。

原版阶段1/阶段2计数：
输入 | GET_NAMES | POST_NAMES | ARGS_NAMES
query | 2/2 | 0/0 | 2/2
form | 0/0 | 0/2 | 0/2
both | 2/2 | 0/2 | 2/4
repeated | 3/3 | 0/3 | 3/6
empty | 0/0 | 0/0 | 0/0
GET/POST 参数计数控制在这些输入中与对应名称计数一致。
重复 apple 分别贡献，不是唯一名称数。
直接名称和 apple 成员匹配文本 apple，不匹配值 pear 或计数文本2。
GET 名称两阶段可见，POST 名称仅阶段2可见。
重复匹配名称未使同一普通规则产生多个保留记录。
成员结果来自单独测量，不是从计数推导。

source-excerpts.txt 保存源码阅读：compile.rs 1218 起计数准入表有
ARGS_NAMES/ARGS_GET/ARGS_POST，缺两个名称兄弟；
variables.rs 已按来源提供两者的 argument_names。
原版解析器创建对应成员/无成员类，字典指向对应名称集合。
结论仅支持窄范围计数任务，不扩展其他选择路径。

results/ 含自动 stderr 和公开保留消息的原始日志；无回调或插桩。
原版时间戳和随机 ID 未删。summary.txt 仅提取，不能代替原始记录。
check-results.txt 保存稳定性与控制检查；environment.txt 保存版本、组件、
归档哈希及动态库。初版客户端因 Header 构造和生命周期写法错误编译失败，
修正后成功。未声称工作区测试、Clippy、格式、覆盖率或独立复验。
原版仅用于研究；没有依赖变更。
provenance.txt 仅本地来源、许可证和公告线索，不声称完整公告审计。

覆盖普通计数、重复名称、空事务、基线强类型拒绝。
没有从计数建立自定义解析、顺序、宏、JSON、生成字段或其他未解决选择器模型。
仅良性离线合成果实标签，无外部流量。
作者仍需永久正常/边界/错误回归和双语仓库文档；
本附件是设计输入，不是实现、验收或独立结论。
