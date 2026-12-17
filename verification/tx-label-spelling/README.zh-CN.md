# 普通事务局部标签的拼写

范围：T-2563，快速迭代阶段；公开 #1154 / 评论 7820706153。
仅使用新编写的无害 garden pass/log 用例和公开 API；不使用官方测试输入、
历史捕获、持久化、网络流量、安全用例或插桩。本报告是作者自测，不是独立验证。

基线为 `edc150fff08b023144f65b0ad53e58c794a5eb8b`。
最小反例 `minimal.conf` 先赋值 `tx.Rose=petal`，再匹配整个 `TX`。
原版日志为 `TX:Rose`，修复前 Rust 为 `TX:rose`。
`garden.conf` 保存首次探索的创建、不同大小写更新、整集合/小写模式选择、
大写字面查询和后续宏读取。首次两个 GET 原始输出保存在 `native.raw.txt`；
最终所有配置均执行 POST/GET/POST。

根因是插入时丢失显示拼写。修复将大小写折叠的查询身份与首次创建的显示标签分开。
不同大小写更新只改值，不改标签或顺序；删除后重建采用新拼写；散列仍折叠大小写。
整集合和正向模式使用同一标签快照。字面选择仍显示查询中的拼写，查询与宏仍不区分大小写。
原版发布源码 `src/collection/backend/in_memory-per_process.{h,cc}` 确认上述机制，
并以 `Utils::Regex(var, true)` 创建模式，因此模式编译也须默认忽略大小写，
否则保留标签后原有小写模式不再匹配。中间失败尝试保存在 `intermediate-test.txt`。
运算符正则默认行为不变；不新增依赖、unsafe、FFI 契约或公开 API。

版本与归档校验见 `versions.txt`；使用未修改的已安装 v3.0.17，无插桩。
公开 C++ 客户端 `native.cpp` 使用合成 `/garden` URI，无请求头、正文或连接。
复现命令与英文版相同：

```sh
c++ -std=c++17 verification/tx-label-spelling/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-label-native
for f in verification/tx-label-spelling/*.conf; do
  /tmp/tx-label-native "$f" > "${f%.conf}.native.raw.txt"
done
cargo run --locked -p modsec --example tx_label_spelling -- \
  verification/tx-label-spelling/*.conf > verification/tx-label-spelling/rust.after.raw.txt
python3 verification/tx-label-spelling/compare.py rust.after.raw.txt
cargo test --locked -p modsec --test label_semantics tx_label_spelling
```

修复前用相同新客户端和基线生产源码执行，见 `rust.before.raw.txt`；
`comparison.before.txt` 记录 22 个配置中 21 个有序消息序列不同。
修复后双方各 22 配置、66 个独立事务，有序 `(规则ID,消息,logdata)` 全部一致。
比较器另查原版加载成功及各三次 URI/请求头/日志阶段返回成功。
原始输出均保留且未规范化；比较时仅忽略原版诊断装饰、源码位置和生成的唯一 ID，
不忽略消息内容或顺序。该比较器仅适用于这些用例，对意外消息格式、加载失败、
阶段记录缺失报错；不是通用等价验证器。Rust 的 Continue 不等同原版整数返回或 HTTP 状态。
pass 规则不请求干预。

永久测试位于分组目标 `label_semantics::tx_label_spelling`，覆盖创建、同/异大小写更新、
反向拼写、删除重建、小写控制、无值赋值、相对更新、双成员、折叠散列冲突、
有序动作轨迹、保留元数据、后续读取和 GET 隔离。非法宿主标识符仍报错，既有选择器
正常/边界/错误回归保留。空赋值和未加引号的分支模式导致的初步加载失败保存在
`load-attempts`，不计入最终 22 个接受配置及兼容性统计。

宿主 `readback(TX)` 仍是排序且规范化键名的视图；测试明确与实际规则引用对比，
不将其当作原版拼写证据。不实现 #1228 混合族组合；否定模式的拼写/顺序、
链/捕获/过期、初始容量外再散列、特殊名字及持久化均未验证、保持开放。
不宣称完整 TX 兼容或关闭 Gap。

关联 Git Gap：T2507-001（顺序）、T2492-001（保留上下文）、TX-WHOLE-READBACK-001
（宿主视图）、TX-MEMBER-SPELLING-001（字面查询）。旧证据不变；本次新根因仅登记一次，
见 `verification/gaps/T2563-TX-STORED-LABEL-001.md`。

## 增量审查控制用例

针对提交 `8670c8cb07727b0972ebf8886a7e310af8e25b2d` 的审查
6400336588、6400337064，补充顺序与大小写意图证据；无需修正生产语义。
现有 `bucket` 对显示标签和查询键两端均转小写，与原版 `MyHash` 一致；
改为对原始显示字节求和反而错误。保留原 Rose/sore 碰撞用例，
新增 `folded-collision-{whole,pattern}`，中间插入 mint，实际动作顺序为
`TX:Rose>TX:SoRe>TX:mint`，而非原始字节哈希所导致的创建顺序。

六个简单模式用例区分默认与显式大小写意图：rose 匹配 `^ROSE$`，
Rose 匹配 `^rose$` 与 `(?i:^ROSE$)`。
`(?-i:^Rose$)` 匹配 Rose，`(?-i:^rose$)` 不匹配 Rose，
`(?-i:^ROSE$)` 不匹配 rose。集合选择器默认忽略大小写与原版一致，
显式局部区分大小写仍可覆盖默认值；未修改操作符默认行为。

使用上述相同公开客户端和命令运行这八个配置。各输入旁保留原版原始输出，
`review.rust.raw.txt`、`review.comparison.txt` 保留本次作者观测。
八个配置、每端 24 个 POST/GET/POST 独立事务的有序消息与后续动作读取一致，
包括显式区分大小写未选中的路径。原 22 例输出、失败及中间证据均不变。
永久分组测试保留原有断言并新增碰撞变体及六个模式控制。
未关闭先前任何待验范围，作者观测不替代独立审查。
