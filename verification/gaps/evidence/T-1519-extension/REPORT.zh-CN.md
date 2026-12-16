# T1519 原版原生标签补充实测

这是 Driver 为 #800 评论6364287873 指派的参与设计证据，不是独立验证、Rust 结果或兼容性关闭。原始四个公开输入及合法后续规则的排序证据保留在旧存档384a7de5-5653-4ef5-a537-e82d3b4e0440。本轮不修改仓库，不插桩，不发网络流量，不做安全测试。

选定六类各两个普通标签：混合 ASCII 字母数字 AbC7/Z9x2，数字17/204，中文水果梨/桃，西里尔文水果манго/банан，水果符号🍐/🍒，字母与符号A🍐/桃🍒。确切 UTF-8 输入见labels.json、generate.py、fixtures/。输入结构见英文报告；仅改变标签、语句间LF/CRLF、末尾无换行/普通换行/完整引号对照，不增加声明或其他语法探测。

72个输入各用memory/file在新进程加载，共144次。每个新规则集按GET、POST、GET创建独立事务，URI /fruit，HTTP1.1。公开保留消息读取实际字节、规则ID、阶段、顺序和data，不靠日志文本推断。所有load=1，错误为空。GET恰有一条id98641、phase1、data为空；POST无消息；第三个GET重现首个GET。阶段返回1，无干预，disruptive=0，status200。

全部标签的实测模式相同：无末尾换行时消息为标签UTF-8字节+22；末尾LF时为标签+220a，CRLF时为标签+220d0a；补全单引号的合法对照仅为标签。summary.tsv逐项记录，raw/保留全部输出。分析断言通过144个进程、432个事务。未运行Rust或其回归，不得据此关闭语义差距。

源码依据见source/及英文报告逐行索引：scanner.ll的msg进入单引号谓词状态；FREE_TEXT_QUOTE_MACRO_EXPANSION包含宽泛的[^%']文本分支，并非只认ASCII或水果名字；其中双引号和换行可成为文本。parser.yy把文本加入run_time_string，Msg::evaluate直接赋给m_message。这支持本轮普通字节类的解释，并不证明任意Unicode、标点、空白、宏、转义、NUL、续行、Include或不完整消息后有其他声明的行为。未探测这些范围，作者仍须保护已有错误与回归。

复现：解压后进入T1519-extension，依次执行bash commands.sh、python3 analyze.py、bash env.sh、sha256sum -c fixture-hashes.txt。单例可执行./native memory "$PWD/fixtures/cjk1-lf-eof.conf"或file模式。命令编译原样公开C++客户端；保留可执行文件、源代码、确切夹具、环境、编译及原始日志。

环境为Debian13 x86_64、g++14.2、pkg-config及运行时3.0.17；使用既有未修改原版构建。必需tar哈希通过，494个原始源码/头文件与tar逐字节一致，七个安装头文件一致，安装库与构建库一致。完整哈希、配置、ldd和相关环境变量见environment.txt/source-integrity.txt。保留并只读检查Apache-2.0许可证、SECURITY.md、发布记录及其中公开安全公告引用；不声称在线最新或安全无缺陷，不复现安全问题。没有生产依赖变更，cargo audit/deny可选且未运行。

检查分别记录：C++编译、144进程执行、分析、最终环境/来源检查均exit0。首次环境捕获因尚无二进制/夹具失败，编译及生成后重跑成功。Rust构建、测试、Clippy、格式化和覆盖率均未执行或声称通过。无产品提交，不能视为某个PR head的验收。

FINAL-ACTION-DELIMITER-001保持OPEN。作者须补齐相同Rust观察、永久回归与双语差距记录；保留旧存档，不回滚既有范围。本证据不是独立审查或合并决定。
