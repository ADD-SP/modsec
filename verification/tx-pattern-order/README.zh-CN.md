# 正向 TX 名称模式顺序（T-2518）

仅离线、普通合成 pass/log 兼容性检查；未使用官方测试集、网络流量、
原生补丁或插桩，未增加依赖或 unsafe Rust。

## 复现和观测

基线为 0d5f20a27244565e12512e84fd579a746e9b4f8e。公开发现来自
PR #1206 评论 7817785777，被测集成版本为
664990acaf88887cc9ebf93dfe6aa3e7e1025bff。
原发现归档下载失败（artifact unavailable）；最小输入根据公开描述中的
melon/guava 重建，采用本地 ID 和消息，不声称与无法获取的归档逐字节一致。
legacy-control.conf 保留此前 whole-TX 的原始公开水果对照输入。

min-selected.conf 区分三个观测：
- 原生成功候选顺序为 melon=papaya、guava=lychee；源码解析路径和扩展
  fruit.conf 的动作轨迹共同支持这一顺序。
- 每次成功的动作使 echo 最终为 lychee。基线 Rust 按名称排序，
  先 guava 后 melon，因此最终 echo 为 papaya。
- 原生保留的选择日志为 TX:guava|lychee。基线 Rust 恰好报告相同文本，
  但后续 echo 消息不同。因此仅选择日志一致不能证明动作重放正确。

共 18 个配置，每端 54 个事务；规则集复用，顺序为 POST/GET/POST。
两端均接受配置，标头阶段继续，原生无干预。
before-comparison.txt 有 8 个不同配置；after-comparison.txt 无差异。
分别比较事务保留消息、标签和有序公开宿主回调。Rust 的审计过滤视图
retained_messages() 单独打印，不能替代原生 m_rulesMessages。
未验证实际审计输出端交付。这只是有限范围的结果，并非完整兼容性证明。

变体包括反向创建、哈希碰撞键 ifg/fig、原位更新、删除重建、操作符过滤、
单个和空选择、whole-TX 对照、动态消息/标签/logdata，以及事务隔离。
动态 whole-TX 对照还暴露已有的消息/标签首候选与末候选差异；
相同的最终元数据修正覆盖此情形。保留全部原始前后及原生输出；
基线运行新增的三个永久测试均失败。

## 原因与修正

阅读发布源码 src/collection/backend/in_memory-per_process.cc：
resolveMultiMatches（148 行起）和 resolveRegularExpression（195 行起）
都将无序映射遍历结果插到列表前部。src/variables/tx.h 直接委托这些方法。
因此正向 TX 名称模式应使用已有桶分组快照，不能按 BTreeMap 字典序遍历。
成功上下文保持动作重放顺序；独立普通规则保留的消息、标签及 logdata
使用最后成功上下文，与单个条件上下文分离。生产逻辑未识别任何水果名或规则 ID。

否定选择（包括空否定）不变。超出既有 1000 项预留模型的重哈希、过期、
其他标准库、捕获、链及 multiMatch 元数据不在本次对照范围。
保留已有回归，不声称已证明捕获或链的普遍兼容性。
已向 #1154 作者说明 evaluate.rs 具体重叠位置；未更改 collection_order 调用。

## 命令与证据

在仓库根目录、继承 Cargo 配置执行：

    g++ -std=c++17 verification/tx-pattern-order/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-pattern-native
    for f in verification/tx-pattern-order/*.conf; do /tmp/tx-pattern-native text "$f" > "${f%.conf}.native.out" 2> "${f%.conf}.native.stderr"; done
    cargo run -p modsec --locked --example tx_pattern_order -- verification/tx-pattern-order/*.conf > /tmp/tx-pattern-after.out
    python3 verification/tx-pattern-order/compare.py /tmp/tx-pattern-after.out
    cargo test -p modsec --locked --test label_semantics tx_pattern_order

before 输出使用逐字节一致的基线 evaluate.rs，配合同一公开客户端和新增测试源码，
然后恢复修正；基线测试退出 101，修正后通过。
before.out 是首次最小复现，before-all.out 是最终完整基线复现。
compare.py 仅适用于这些三规则配置（加载计数 3），以基线失败作为已知负例检查；
只规范化 Rust Option 包装。原生原始输出没有规范化事务 ID；
回调仅打印稳定语义字段。environment.txt 保存归档、源码、库校验及编译器/
运行时版本。比较了 456 个发布 .cc/.h 文件，均未改动；安装库与源码构建库哈希一致。

永久测试位于 label_semantics 目标下 labels/tx_pattern_order.rs。
相邻正常、边界和错误覆盖保留在 whole_tx、选择及加载测试中，phase1 保留 §2.1。
精确提交的构建、测试、格式及 Clippy 证据在 PR 分别报告。
无依赖或 FFI 契约变更；安全快照顺序及元数据选择未改变正则 FFI 参数、
所有权、生命周期、并发或回调契约。未识别直接或间接受影响的 §6.4 对象。

### 既有复数宏断言

精确版本的相关测试发现两个旧断言将 MATCHED_VAR_NAME 固定为首个候选。
使用未修改的公开客户端重放原测试输入（plural/），官方保留的是
fruit_kiwi|fruit_nectarine，更新动作路径亦如此。本次只修正单数名称的
预期，保留复数及 copy 断言。使用上述官方客户端及 Rust 示例运行
plural/*.conf；原始输出存于该目录。普通配置加载三条规则，更新配置
加载四条规则（含未匹配规则）。

额外输入还显示独立的复数名称动作写入差异：官方 copy=TX:fruit_kiwi，
Rust copy=TX:fruit_nectarine；保留消息中的复数名称一致。它不计入十八个
一致配置，本次不修复，登记为 T2518-002，不宣称复数动作全面兼容。
