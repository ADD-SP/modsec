# T-1673 作者侧配对实测摘要

这是参与设计者提供的 §5.3 作者侧证据，不是独立复验、批准或 §6.4 Safety 结论。永久回归、§5.5 及完整双语产品文档由作者负责。

前版本为任务 workspace.base 6c277fb9a71819e3cc820b8a91dbf206b28a1928，后版本为明确指定的 c2cffc6ecb638ebd45d2177afcf9ea446f4c385a。分离 Git worktree 实际 HEAD 已记录，并确认祖先关系。原版公共安装 ModSecurity v3.0.17 使用 C++17/pkg-config；Rust 两端使用 cargo run --locked 和分离 target 目录，全部实际构建运行成功。未使用离线 Cargo 解析、插桩或网络流量。

同一物理规则及输入文件包含四组本地普通 2xx 合成水果标签：200/HTTP1.1；201/HTTP2 在阶段3后更新为204；202/空协议；203/末尾含ff的原始字节标签。空和非UTF8协议仅为宿主输入边界，不声称其是有效HTTP版本。真实阶段3/4规则执行 pass/log，保留 TX、规则ID、消息和原始 logdata。前/后 Rust 分别与 native 的18个公共快照全部一致；每个快照不是独立用例，也没有随机计数声明。状态更新后阶段3仍为201，阶段4为204；原始协议字节没有UTF8替换。

后版本宿主读取支持 RESPONSE_STATUS/RESPONSE_PROTOCOL：未提供返回 None，状态为十进制字节，已提供空协议为 Some(空)。前版本返回明确 UnsupportedSelector。Rust 附加后即可读取；native 在 processResponseHeaders 内设置字段，不能宣称两种宿主API等价。native resolveFirst 对空值返回null，但 evaluate 返回空，实际阶段3/4协议规则仍运行并保存空值。不得将该null直接等同于Rust的存在空值。

另行实测共享别名规则：STATUS 和 STATUS_LINE 都是十进制状态别名，不是协议别名；两端18个公共别名快照一致。当前 Rust 宿主 readback 对这两个名字仍明确报 UnsupportedSelector，属于单独定义的宿主契约。重复附加、晚附加、无效更新、错误选择器均保留实际强类型错误。事务实际跨 scoped thread 移动，同时借用局部非static协议及头存储。

初次 Rustdoc 精确过滤未选择到任何示例，不能当作通过；改为运行全部文档测试，51个示例及1个编译失败示例全部通过。未执行 Clippy/格式检查，不提供该结论。锁文件及依赖清单未变化；登记缓存源码许可证和来源、既有已发布公告元数据，未联网刷新或开展漏洞试验，也不声称无公告。native 仅作对照。

没有产品、GitHub、永久回归或Gap编辑；没有响应媒体、计数、干预行为变更。安全Rust投影增量未发现间接unsafe契约变化；不替代独立Safety报告。不声称覆盖完整兼容性、完整原生日志、最终PR head 或合并验收。英文报告提供详细边界、实际命令、原始结果索引及重现办法。归档仅含源码、脚本、输入和文本结果，不含二进制、target或.git。
