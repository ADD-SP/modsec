# 公开主线 #1414 组合验证

合并 eecb8fbc61bafca2ddfd554747dc799191f21940，合并提交
72d74452153e5fab87634f1ebbe7e914a56b70c2，无文本冲突；保留双方原始证据、既有
解决方案及回归。未将文本合并成功当作行为正确。实测版本
231ff460ff8160e29826efd6a106b4f4d54d2390。

job-0000000000005097 使用继承配置、锁定离线依赖：受影响构建、message_logging309、
default_action_groups80（另有2项原有忽略，不计通过）、replay12、Python69已知答案/
负向/故障控制、workspace（含§2.1及文档测试）、全workspace全target Clippy
-D warnings、nightly fmt均通过。分开的命令、结果、版本、原始输入/预期/双端观测
保存在checks.tar.gz，汇总见summary.json；制品及哈希见同目录英文报告。

clean=true 容器起初无target、无预热或共享sccache，仅供给公开Cargo registry缓存和
索引后离线锁定构建通过；步骤见main1411/clean-build.md及公开评论7839630950。
clean-build.log保留准确SHA、版本、配置、供给哈希及结果，额外的library/replay
cargo rustc -- -D warnings也通过，未替换继承配置。

原始server用例仍为native6通过、Rust5通过加1项既有debug失败，退出1。原始audit
用例在集成main1414后变为native8/Rust8通过，退出0，不能归功于T-2895单独实现。
旧失败证据仍永久保留。各清单780项完整保留，未选/held不计执行或通过。全部比较
仍为部分/held，不代表完整日志等价、Gap关闭或§2.2达成。运行时、body-parser、
干预记录及任意操作符/规则链仍不在范围内。此次组合未新增依赖/锁文件/unsafe
变更，仍需独立当前head直接/间接安全范围评估。最终仅证据提交复用相同受测代码。
