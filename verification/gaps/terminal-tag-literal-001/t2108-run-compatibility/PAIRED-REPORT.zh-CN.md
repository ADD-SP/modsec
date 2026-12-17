# T-2108 作者配对测量（2026-12-17）

这是参与设计者的作者证据，不是独立复验或审查。完整命令、版本、观测记录及限制见同目录英文 PAIRED-REPORT.md；两份报告范围一致。

BEFORE 为任务实际 workspace.base cef124f45ffdefb0ed7cd6ecd2f856df14d08414；AFTER 为未修改生产检查点 bd24085431bfaef45df43c6c8c6b51a2204a804f。任务 job-0000000000004005 在干净临时源码检出及空 target 目录以锁定依赖构建客户端，成功退出。

77 个固定物理输入：原版 v3.0.17 接受61、拒绝16；Rust BEFORE 接受35、拒绝42，AFTER 接受47、拒绝30。加载及有序消息/标签相符数从51提高到63。六个原始开放标签 EOF 反例及六个新增较长/混合结束字节输入均由拒绝变为接受，与原版一致。全部已接受用例的有序规则身份、消息、logdata、标签字节及文件来源一致；没有原已接受用例改变，没有观察到新吞掉后续规则。14个开放标签中间/后续规则对照两端均拒绝；已接受的闭合标签后续规则保持顺序，闭合CR情况仍是拒绝差异。

剩余14个均为原版接受、Rust拒绝：六个原有文本/引号输入，五个闭合CR输入，三个混合结束符后有空格/tab/水果文本输入。补充公开评论7792838281的55个输入仅有AFTER：原版接受49，Rust接受37，有序比较43相符，12个文本/comment/no-outer差异。55与77有重叠，不相加，也不声称补充55的BEFORE已测。

两端每次读取相同物理路径文件，运行前后检查输入哈希。跨回合临时目录重置，字节从工件恢复，不是原inode；不能声称跨回合持续保留同一物理文件。Rust公开 load(text)/load_file 与 tx.messages()，C++公开 m_rulesMessages 和 processURI(uri,method,version)，未插桩、未改原版库。OPTIONS/GET/OPTIONS/POST，URI /pear，版本1.1；无网络或干预API。

规范化保留 LOAD/TX/COUNT/MSG/TAG/ORIGIN 顺序及字符串十六进制。text加载无来源故不比较来源；file加载比较路径/行号。错误措辞及API返回形式保留在raw，不强制数值相同。适配器一致性断言通过，不等于全部引擎兼容。

复现：解包至/tmp，确认临时产品检出SHA，将probe.rs复制为 crates/modsec/examples/t2108_measure.rs，执行 bash /tmp/t2108-evidence/run.sh PRODUCT /tmp/t2108-evidence/REMEASURE；再执行 python3 /tmp/t2108-evidence/compare.py REMEASURE。补充55命令及构建参数详见英文报告。版本仅收集允许的编译器、库、系统架构和参考源码归档哈希，无完整环境、凭证或缓存。只测本地固定普通pass/log标签；无安全研究、场景、测试套件、流量或干预。证据包含源码/输入/原始和规范化观测/构建日志，不含可执行文件、target缓存或产品补丁。没有声称测试、Clippy、格式或覆盖率结果，也没有一般正确性证明。
