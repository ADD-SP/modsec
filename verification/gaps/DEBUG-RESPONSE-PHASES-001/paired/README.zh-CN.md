# T-1666 配对实测（参与设计者证据，非独立验收）

Rust 修复前精确版本为 805b512e242e260c2eeb25490431dccc6da6cac4，修复后为 e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5。参照为已安装、未修改的 ModSecurity v3.0.17 C++ 公开接口。本研究未修改产品、Git 或 GitHub；生产 Rust 不链接参照库。

复现：将目录放在 `/tmp/t1666-response-study/evidence`，执行 `bash /tmp/t1666-response-study/evidence/reproduce.sh /workspace`。分别归档源码并在 before/after 独立根目录构建。唯一调试文件为 `/tmp/t1666-response-study/debug.log`，每次调用前后删除。各端读取同一物理配置和输入文件；commands.json 保存命令、退出码和输入哈希。全部使用离线进程内公开接口，无网络、探测器、干预、流量、插桩、原始调用方数据转储、重入接口或阶段控制修改。

输入为四个独立事务 apple、pear、absent、apple。均为 GET /fruit，响应 HTTP/1.1 200、text/plain。存在值时 X-Fruit 与响应体为对应水果；缺失时不附加 X-Fruit 或响应体。十条普通 pass 规则：阶段1/2 REQUEST_METHOD 匹配与不匹配控制；阶段3 X-Fruit 的 apple/pear log 和 apple nolog；阶段4 RESPONSE_BODY 同样设置。先执行阶段1/2。nolog 用于区分真实求值诊断和保留消息。

结果：级别4单次时，原版/修复前/修复后分别有40/16/40条求值结果；回调各14条，保留消息也各14条，其中每种通道各6条响应阶段消息。原版与修复后的有序（事务、阶段、规则、匹配）元组完全一致：阶段1/2各8条、阶段3/4各12条；阶段3/4各含5次真与7次假。修复前仅有相同的阶段1/2元组。回调与保留消息分别核对有序关联，一致。级别0三端调试输出均为0字节，普通通道仍各14条。错误控制 SecDebugLogLevel fruit 三端均加载拒绝、退出3，无事务或求值。第四个 apple 事务在 pear/缺失之后恢复相同结果，用于检查新事务状态。

限制：普通阶段3/4重复调用时原版再次求值（共64条、各通道20条），Rust 保持单次求值（修复前16条、修复后40条，各通道14条）。这是现有接口行为差异，本次未修复，也不宣称重复兼容。未使用重入接口；保留全部原始重复输出。不覆盖其他响应行为、运行时求值错误、链、探测器、特殊输入或完整调试措辞兼容。

原版 Rule returned 0/1 按前一个 Executing operator 的规则、当前 Starting phase 与事务前缀关联；它是求值结果，不是规则消息、回调、保留消息、阶段结果或 pass 动作。Rust rule_evaluated 映射到同一事件角色，不宣称动作/生命周期文字逐字一致。fruit-txN 一一映射为 transaction:N。保留的良性诊断没有时间戳/地址；原始数据与 normalized.json 均保留，normalize.py 有有序结果和通道断言。阶段成功语义为原版1 对 Rust Ok(Continue)，非数值相同。

构建均成功：g++ -std=c++17 加 pkg-config；cargo build -p modsec --locked --offline 默认 dev；rustc --edition=2024 编译公开客户端。分别保存构建日志。本研究不运行产品测试、Clippy、格式检查，作者须分别提供这些检查。锁文件未变。版本、链接、可选组件、归档哈希见 versions.txt；源码归档一致性见 provenance。已核对发布变更日志的公告引用及许可证，但不代表全面、当前的漏洞数据库审计；无新依赖。归档仅含源码、可执行复现脚本和证据，不含二进制或构建树。

§6.4：本证据不引入项目生产代码、FFI 封装或 unsafe 对象。临时 C++ 仅作参照；产品实际影响由作者与独立审查核对。本参与设计者结果不能充当独立审查或 Safety 验证。
