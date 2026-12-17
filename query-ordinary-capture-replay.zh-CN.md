# 普通命名查询的捕获效果

对于单个普通、非链式 `ARGS_GET:<name>` 选择器，在启用 `capture` 且 TX 赋值依赖捕获值时，每个匹配的物理查询项现在会将自身捕获及对应输入传给即时赋值展开。每项赋值顺序采用实测 ModSecurity v3.0.17 顺序；同一项及前序项的写入对后续依赖赋值可见。该条件匹配在公开事务结果中仍只保留一条规则消息，最终捕获仍是操作符遍历中最后适用的捕获。

永久回归位于 `ordinary_macro_setvars` 集成测试二进制的 `t1205_keyed_args_get::repeated_capture_effects` 子模块，覆盖 1/2/3 项、未匹配及重复值、交错查询键、下游 RHS 依赖、规则消息数量、最终捕获、新事务隔离以及仅执行一次的标签/自定义动作。可用 `cargo test -p modsec --test ordinary_macro_setvars t1205_keyed_args_get::repeated_capture_effects::` 单独运行。既有 `multi_match`、标量及相邻选择器行为仍由各自测试覆盖。未命中时，尚未初始化的 TX 变量保持不存在。

## 兼容性证据与范围

完整公开反例来自 PR #1050 讨论评论 #7796084525，参与设计者证据包位于 `verification/evidence/T2165-participating-author/T2165-pairs/`。缩减规则和 URI 输入是 `inputs/public.conf` 与 `inputs/crate.uris`；`source/public-7796084525.json` 保存完整评论。证据包保留相同物理客户端输入、由源码构建的客户端、有序原始原生/Rust 观测、规范化数据、哈希、命令、版本、筛查输出和局限。包内记录的原始差异为 `/crate?crate=Nectarine&crate=Apricot`：原生 TX path 为 `/Apricot/Nectarine`，修复前 Rust 为 `/Nectarine/Nectarine`；双方最终捕获均为 `Nectarine`，且都只保留一条 fruit 规则消息。精确生产检查点 `d91aa1cf63118d21e2bb1fc0f47aa3eec82d2638` 的 AFTER 证据单独保存在 `verification/evidence/T2165-exact-after-d91/T2165-pairs/`：有序消息一致性 80/80，消息数量一致性 80/80，之前的 21 个差异均已一致。该结果复用原生/BEFORE 原始记录，并披露输入字节恢复及 inode 连续性局限。以上均为参与实现者证据，不是独立确认；本文不声称整体兼容。

此处不改变或关闭普通混合选择器及无捕获行为。该普通命名选择器以外的候选顺序、方法转换、模式选择器、混合选择器、链式规则、桥接层和通用候选顺序均不在范围内。本次没有 unsafe/FFI/依赖变化，不影响 §6.4 对象。仅使用本地有限的合成果实名 pass/log 夹具。
