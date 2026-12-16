# T-1398 原生 RESPONSE_BODY 留存观测

本报告为参与设计者的原生实测，不是独立验证，也不是 Rust 测试。未修改仓库。夹具来源快照为 `68b511bbc93617df0c194b3e4f0a047d2356f4b9`，不是 PR 实现 head；保留 T-1319/#739 原证据。

## 复现与输入

将归档解压到临时目录，执行 `./reproduce.sh`，再查看 `check.stdout`。需本地原版 `/usr/local` ModSecurity v3.0.17、g++、pkg-config、Python 3。编译命令为 `g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`；源码与可执行文件均已保留。没有源码插桩、网络流量、外部目标或 Rust 编辑/测试。

实际原始配对命令为 `./native /workspace/verification/probes/paired-media/Reject.conf /workspace/verification/probes/paired-media/T-1342-inputs.tsv each`（另运行 ProcessPartial.conf）。原配置和六行输入逐字节保存在 `original/`，原路径运行结果为 `exact-repository-*.stdout/.stderr`。复现脚本使用副本，不依赖仓库；警告文本的绝对路径和时间戳会改变。原 Reject/ProcessPartial/输入 SHA256 分别为 `9cf2c0be2d0b3e8c98149bc2fcf906392d7a67a922f43a6f7583ad56efd142f7`、`fbcd8cc8296048fba7aa01b89dd22ebb2d66f03ba76d885e3fb9ccc70392516b`、`e783e4c7c2a2ad04c41a5fce24764721e135b8d39adf84fef0db7acb01f426ab`。

根目录的增强配置不是原夹具的替代品。保持 On/AccessOn、text/plain 选择、上限5、分别 Reject/ProcessPartial；增加阶段3/4/5带分隔符的 msg/logdata，以及 pear、计数零/一、空正则直接选择器。准确字节在配置与 inputs.tsv 中，make-fixtures.py 可重新生成。增强 Reject、ProcessPartial、输入 SHA256 分别为 `d1c683e9e6dba7aaa42621bd6fa251f41c4b6b43383e947df8061f453f255d74`、`6bf586400bece62912ee2c10ef14ea516eba1c1d067474fe6ba92ed489f758fa`、`50aeb1ec07475ad49a7f60bbfd437e4b8644ed99b95800778e98f53e34f28c2a`。

执行 `./native "$PWD/Reject.conf" "$PWD/inputs.tsv" each`；分别替换 ProcessPartial/minimal 和 each/defer-p4/defer-p5。minimal 仅有阶段5宏动作。每次加载配置一次，按行创建新事务，GET `/fruit` HTTP/1.1，响应200、字面 Content-Type/Length、一次完整追加；processURI 参数顺序为 URI、方法、版本。两种媒体各覆盖空、pear(4)、peach(5)、banana(6)、新事务 pear；再追加未选中媒体后的选中 pear，以及两种媒体均不调用追加的控制。后者记录 append-skipped，不伪造返回值。

## 结果

原六行配置阶段5的 m_message 始终为 FRUIT_P5；选中 Reject 的 m_data 依次 pear/peach/空，选中 ProcessPartial 为 pear/peach/banan；未选中均为空。原 msg 是常量，不能证明消息宏展开；增强夹具才测试该点。

增强夹具：选中空、pear、peach 的阶段5消息/数据分别为 P5<>/D5<>、P5<pear>/D5<pear>、P5<peach>/D5<peach>。选中 banana Reject 为空，ProcessPartial 为 banan 前缀；未选中所有长度以及不追加控制均为空。选中阶段4执行并使用同样留存字节；未选中阶段4完全无消息，不是一个匹配到空值的阶段4动作。

追加前阶段3所有行留存 P3<>/D3<>。阶段5仍保留早期消息，未重新展开早期宏。宿主原始字符串始终不变；banana 不会变成空或 banan。最后选中 pear 恢复 pear，没有前事务泄漏。

**空与不存在：** 每行（含不追加）阶段3/5的 `&RESPONSE_BODY @eq 1` 均匹配，计数零从不匹配；`RESPONSE_BODY @rx ^$` 在空值时匹配，pear 直接选择器仅匹配实际留存 pear。因此原生端观测是存在但为空，不只是日志缺失，也不是不存在。Rust 不可用/错误语义须由作者测量，此归档不作 Rust 结论。

阶段4/5返回值均为1。立即轮询仅选中超限 Reject 得到403且 disruptive，重复轮询不活跃。其他不活跃轮询保留调用方默认状态200，不能解释为响应状态。**纠正旧文字：** 选中超限 ProcessPartial 的 appendResponseBody 返回 **0**，其他追加为1；副本与实际原路径都证实。T-1319旧报告“全部为1”的表述与此次不符，须保留来源，不可静默替换；这不是宏问题，也不要求改变提交状态。

延迟轮询只是控制：增强 Reject 的规则执行在延迟阶段4/5轮询前消耗干预；minimal 仅阶段5规则时，阶段4延迟轮询仍可观察干预，阶段5规则会在阶段5延迟轮询前消耗它。因此不能从阶段返回或标记推断此前无干预。

## 环境、证据及限制

environment.txt/.stderr 保留 UTC、编译器、版本、ldd、可选组件、归档/动态库哈希、许可证和安全政策；source-integrity.txt 比较四个相关本地源码/头文件与发布包，全部一致。发布包 SHA256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`，运行时动态库位于 /usr/local。没有修改原生构建或插桩。已阅读本地 Apache-2.0 许可证、安全政策、CHANGES 中已发布公告编号（local-advisory-identifiers.txt）；未增加依赖，不宣称在线公告的时效完整性，也未发起实时查询。

两次 C++17 warnings-as-errors 构建成功，单独留存构建输出。根目录共117事务（3配置×3轮询模式×13行），实际仓库路径12事务，原副本另12事务。check-observations.py **2957条断言通过**，含原始消息解析、留存字节、直接选择器、早期消息稳定性、阶段跳过、追加返回、立即干预、宿主字节；断言数包含解析检查，不代表2957个独立用例。完整源码、输入、命令、原始输出均保留，SHA256SUMS 覆盖除自身外的文件。setup-failure/ 保存最初空参数 @streq 被拒绝的配置，属于夹具语法错误；正式测量前已改为接受的 @rx ^$。

仅参与者原生实测；作者仍须使用完全相同的物理配置和输入分别运行集成 Rust 新提交与旧附加路径，并记录其准确 SHA。不覆盖独立验证、通用宏、流式、请求错误、AccessOff、任意媒体归一化、头策略、持久化、流量、语料、漏洞或安全测试。未执行或暗示 Rust build/test/Clippy/fmt。公共 API 快照按原客户端方式分配正文副本，无内部插桩。计数控制仅用于辨别观测的空/不存在，不要求扩大宏修复范围。
