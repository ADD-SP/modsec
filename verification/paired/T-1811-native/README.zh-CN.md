# T-1811 参与式原版测量 / 2026-12-16

本包是参与设计者的原版行为证据，不是独立复验、Rust 测试、审查、全引擎兼容证明或最终验收。只用离线合成果名事务；无流量、插桩、原版源码修改或仓库修改。487 个原版源码/头文件/文法文件与官方 v3.0.17 归档一致；24 个已安装公共头文件也一致。归档摘要符合任务书附录 A。provenance.txt 记录编译器、运行库、可选组件和有界的离线公告元数据。原版许可 Apache-2.0。公告检查仅用发布版 CHANGES 中的标识，不声称当前完整性或安全性。没有 Rust 依赖改动，版本年龄准入及 cargo audit/deny 不适用。

## 精确复现
在有 /usr/local ModSecurity 3.0.17 和 pkg-config 的默认 scratch 容器内：
1. 将本包解压到 /tmp，得到 /tmp/t1811。
2. bash /tmp/t1811/run.sh
3. bash /tmp/t1811/run-supplement.sh
4. python3 /tmp/t1811/summarize.py
5. python3 /tmp/t1811/assert-outcomes.py
6. bash /tmp/t1811/capture-provenance.sh
run.sh 给出完整 C++17 编译命令，启用 -Wall -Wextra -Werror 和 pkg-config 参数；可执行文件位于包外 /tmp/t1811-native。本包不含二进制。
前四个 repo_*.conf 逐字节复制自检出 c6ce68c014edaf7f5fddd542d9fc7151c1df1bed 的 verification/paired/T-1762-native/rules/{independent,standalone,protected_tx,minimal}.conf，使用 /tmp/t1811/inputs-original.txt（与仓库 inputs.txt 相同）。
manifest.txt 中其余 151 个原创配置使用 /tmp/t1811/inputs-fruit.txt。
manifest-supplement.txt 中 20 个独立前缀/后缀补充配置也用 fruit 输入；配置显式开启响应体处理，包括阶段 4。最初 155 个配置及两个输入文件自证据包 449c8b7d-9736-414b-b84f-e6eef275b950 后未改。
单例命令：
/tmp/t1811-native /tmp/t1811/rules/p1_MATCHED_VAR_streq_empty_bare.conf /tmp/t1811/inputs-fruit.txt

## 调用与状态
每个配置加载一次，按输入顺序创建八个全新独立事务，含命中/未命中/缺参重复。processURI(uri, "GET", "1.1") 的 URI/方法/版本次序正确。连接 127.0.0.1:12345 到 127.0.0.1:8080；请求/响应均无头及体字节；响应 200 HTTP/1.1；记录五阶段调用。审计关闭；无持久集合。记录每阶段返回值及每次状态快照后的真实 intervention 查询，全部为 false/status 0/disruptive 0/pause 0，未推断 HTTP 状态。
同时捕获 HOST 回调和累计 tx.m_rulesMessages，保留规则 ID、消息、数据和顺序。公共 getter 在全新状态及各阶段后读取 11 个 TX 键及 MATCHED_VAR/NAME。<absent> 是显示哨兵，和 "" 不同，夹具不将它用作值。日志提供阶段结束前已清理的规则内匹配上下文。
规范化仅解析引号并投影字段，无时间戳/ID 替换。observations.json 源于 raw/*.txt；summary.tsv 投影最终效果及有序回调 ID。原始数据优先。

## 实测结果
175 个配置 × 八个事务 = 1400 个完整事务，assertions.txt 通过。最终配置全部加载；五阶段均返回 1；stderr 为空；全新状态为空；相同输入重复得到除事务序号外完全一致的观测。最终回调列表等于最终保留消息列表。所有生成用例尾规则和第二阶段回读均执行。

非链普通字符串 RHS 缺 MATCHED_VAR 或 MATCHED_VAR_NAME 时行为等于空字符串：
- streq：已存在空 TX 值匹配；缺失 TX 目标没有候选，不匹配；pear 不等于空。
- contains / beginsWith / endsWith：空操作数匹配所有已存在目标（含空值），不匹配缺失目标。
- plum%{missing}quince 匹配 plumquince；单前缀 plum%{missing} 匹配 plum；单后缀 %{missing}quince 匹配 quince。
- 主矩阵在阶段 1/2、两个变量名上结果一致。前后缀补充在阶段 1 到 5 的指定阶段实际命中并修改 TX。
- 命中后的 logdata 使用当前目标的匹配值/名字。例如空 streq 给 value=;name=TX:fruit；pear 的 contains 给 value=pear;name=TX:fruit。空 RHS 不意味着应清空动作/日志的匹配上下文。
- 已存在空 TX 用 setvar:TX.fruit=%{TX.missing} 创建；直接空 setvar 语法被拒绝。相邻 missing/empty TX 操作数控制都展开为空，但宿主回读仍区分缺失项与存在空项。

独立规则在前规则命中、未命中、空值命中、链成功或链失败后，不使用残留 MATCHED_VAR/NAME。其 pear 或 ARGS:a 候选均不会意外命中独立 streq；先前成功链的效果保留，尾规则/回读正常。chain_transformed 的起始和下一链节都 lowercase，将 PeAr 变为 pear，第三 TX 链节使用最新值成功，chain=pear。负例和新事务重复不泄漏 chain/probe。

精确仓库用例：
- repo_independent：原输入 1/6/8 消息 [100,190]，其余 [190]；later 一直缺失，observed=plum；无阶段错误。
- repo_standalone：仅 190；hit/readback 缺失，observed=plum；无阶段错误。
- repo_protected_tx：无消息，unexpected 缺失（GET 不等于 pear）。
- repo_minimal：只有原输入 8 的小写 pear 命中；消息 100，hit=quince；此夹具不做大小写转换，其余均未命中。
所有宿主 MATCHED_VAR/NAME 快照均缺失，即使命中过；目标匹配上下文通过日志/动作数据体现。

## 保存的初始失败与边界
initial-invalid/ 保存直接空 setvar、无参数 streq 的真实加载错误和输入。修正配置用缺失 TX 展开提供空字符串。这是夹具设计失败，不是产品差异，不计最终 1400 个事务。
最初阶段 4 补充未开启响应体访问，因此没有求值；另存其配置、原始输出及错误假设。最终补充显式开启 SecResponseBodyAccess On 并实际命中阶段 4。最初断言假设第二阶段后无规则，只对补充配置修正，未弱化原用例断言。
本参与者未运行 Rust。公开 #896 评论 7772461868 的独立/单独规则错误是公开背景，不是本人的新测量或独立结论。作者须对同一物理文件保存旧/新 Rust 观测并登记差异/回归；本测量不能关闭 Gap。
未测 count/protected_count、正则、持久/自定义变量、复数/目标侧缺失修复、官方/CRS/随机集或安全场景。只抽样四个字符串操作符，不是全部。审计关闭，未对比日志路由。调用了空体/响应阶段但未测体解析。源码核对证明源码/头文件一致，未重建原版或证明二进制可复现。C++ 构建和有界夹具断言通过；未运行或声称 Rust 构建、测试、Clippy、格式检查。许可/公告元数据检查仅限有界离线范围。
