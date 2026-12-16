# T-1616 原生 SecAction 实测（参与设计者）

## 对象及范围
2026-12-16 新运行本地未修改的 ModSecurity v3.0.17，仅用公开 C++ API。运行时 whoAmI、pkg-config 均为 3.0.17，ldd 指向 /usr/local/lib/libmodsecurity.so.3。上游压缩包实测 SHA256 为 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50。编译器 g++ 14.2.0，C++17，-Wall -Wextra -Werror。环境、可选组件、动态库与输入校验值、许可证及本地公告记录均随附。

这是供作者使用的原生测量，不是 Rust 独立复验、实现、审查或 Gap 关闭。未运行 Rust 构建、测试、Clippy、格式检查；未修改仓库、原生源码或库。仅合成水果标签，无插桩、干预、过滤、网络流量、真实数据或安全测试。

## 复现
解包到 /tmp/secaction-native，运行 ./run.sh，再运行 python3 assert_native.py。
共享物理输入为 fixtures/*.conf 及 transactions.tsv。事务依次为 GET、POST、PATCH、GET，URI /quince，版本 1.1；每个规则集加载一次，四个全新事务，无请求头、正文或响应。processConnection 中回环地址仅为元数据，不创建网络连接。processURI 参数依次是 URI、方法、版本；15 号控制仅在 PATCH 留存事件，验证参数顺序。

两个新编译 C++ 可执行消费者：raw-client 从物理文件读字符串后调用 RulesSet::load；file-client 由相同源码加 -DLOAD_FILE 编译，调用 loadFromUri。这是加载路径交叉检查，并非两个独立实现。两者读取同一事务文件。无需重新生成输入；generate.py 和 extend.py 可重建输入。完整 stdout/stderr 保存在 raw/。成功输入的输出逐字节一致；拒绝输入只比较是否拒绝，因为诊断中的文件名本来不同。原始诊断保留不改。

输出直接读取公开 m_rulesMessages 的规则 ID、消息和数据，保留顺序、加载与阶段返回值及事件数量，不从私有状态推断 ID。stderr 保留默认日志及不确定 ID，不声称整段错误日志相同。

## 实际结果
22 配置 × 两个消费者，共 44 次执行完成。每端接受 19 个，拒绝 3 个，执行 76 个事务；合计 152 个第一阶段事务。所有连接、URI 和第一阶段返回值均为 1。除 15 号方法控制外，同一配置四个事务的事件序列均相同；精确断言全部通过。

原始公开依据为 #834 评论 7760511223，记录 Rust ac35ad21044ce34e6eaf945fe1365f614c3c94bb 及此前 65310a061e80f20764306c8ecbebabd32e7762ae 的九个既存 SecAction 差异。本次重新阅读该公开记录，01/02/03 保存其中三个完全相同的最小规则输入。14 号新矩阵使用固定水果更新标签，而非方法插值；不冒称重跑原始 43 个输入及其事务。

* 01：加载返回 1，每事务确实留存 89440|quince-late|；未声明 msg 时后续更新能创建事件。
* 02：加载返回 3，每事务依序留存 89441|quince-solid|kept=[]、89442|picked-present|picked=[]、89443|picked-empty|。普通后续规则证明 picked 存在且为空；声明的非空事件标签并不等于 SecAction RULE:msg 读回值。
* 03：加载返回 2，每事务无事件。11 号增加普通 seed-present、seed-empty、fruit-control 见证，89444 仍不留存。这不是缺失 TX 用例。
* 06：声明 quince-solid 后重复更新，事件仍是原声明，picked 存在且空。08：未声明时重复更新，事件采用最后 quince-last，picked 仍存在且空。
* 07/10：显式 nolog 抑制主事件，后续 picked 存在且空的见证保留。
* 14 的八种组合包含声明前、中间、最后三次更新，声明为字面量、缺省、现存空模板或现存非空模板，分别 log/nolog。均加载返回 6；均保留 seed-present、seed-empty、picked-present/picked=[]、picked-empty 四个见证。log 时主标签依次为 quince-gold、quince-last、不留存、quince。nolog 时都不留存主事件，四个见证仍在。非空 TX.fruit 模板只影响事件，不令 SecAction RULE:msg 读回非空。
* 12 SecRule 控制：更新后保留 quince-solid，picked 也为 quince-solid；输出 89600|quince-solid|kept=[quince-solid]、89601|picked-present|picked=[quince-solid]，无空值见证。不请求重做已解决 SecRule 行为。
* 04 无声明无更新：无主事件，picked 见证仍为存在且空。
* 05/09 字面空声明因逗号语法报错拒绝，13 非法 phase 拒绝；均为 -1，拒绝后不执行事务。这些只是错误/边界控制，不新增字面量准入任务。

## §5.5 分类与后续
保留三个可观察类别并链接原始公开记录：(A) 未声明时更新创建事件；(B) SecAction 声明消息的普通 TX 读回与留存事件标签及更新优先级；(C) 现存空模板不留存事件。全部最小输入、相关矩阵与原始输出均保存。不主张它们一定是三个独立实现根因；作者应查明原因后决定合并或拆分 Gap。

本报告不制造当前 Rust 结果。原 Rust 差异仍归属于原公开实验。作者须用公开 Rust 消费者读取本包同一物理配置和事务文件，记录当前完整 SHA，每版本使用独立 CARGO_TARGET_DIR 并确认二进制身份，加入正常/边界/错误永久测试，将证据纳入双语 Gap 清单，并安排规定的独立复验与审查。本报告本身不能关闭 Gap。

## 检查与局限
两个 C++ 构建成功，最终 run.sh 返回 0，44 次消费者执行完成；拒绝作为输出数据。assert_native.py 返回 0。Rust 构建/测试/Clippy/格式检查未运行；不声称覆盖率、随机、官方清单、CRS、性能或 unsafe 验收。

首次开发运行因比较拒绝诊断中的文件名而停止；已改为比较拒绝结论并保留两端诊断，完整重跑通过。首次默认日志未重定向较嘈杂，最终全部按命令保存在 stderr 文件。最初不存在顶层 config.h，已改用 src/config.h 记录可选组件。

检查了本地 Apache-2.0 许可证、压缩包与安装库身份、SECURITY.md 及 CHANGES 中公开 GHSA/CVE 修复记录；这不是联网最新公告全面核准。无依赖或 Cargo.lock 变更，无 Rust 发布时龄准入。cargo audit/deny 可选，本次未运行。

仅实测第一阶段合成 pass/log/nolog 标签、加载准入、公开留存消息和普通 TX 见证。不声称完整审计/错误日志等价、响应/正文/日志阶段、#831 缺失 TX 修复、干预、持久化、并发、广泛语法或安全属性；无随机数量。结论仅限当前安装 v3.0.17 的这些实际结果。
