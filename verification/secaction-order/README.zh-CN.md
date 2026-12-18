# SecAction 顺序及宿主观测校正

仅为作者证据，不是独立结论，也不关闭 Gap。基线为
`64959e3d4ecbd8db89079f006cc0b59e92613892`。#1400 负责活动重定向的消息保留
（`evaluate.rs`）；本改动仅调整 `compile.rs` 中 SecAction 默认赋值的位置。
未更改依赖、FFI 或 unsafe 代码。

## 校正 #1364 评论 7837487535

`evidence/original*` 保留原规则（289302）和双方原始输出。原生记录只有阶段返回值，
没有干预查询。`processRequestHeaders()` 返回 1 表示调用成功，不表示无干预。
对完全相同的原规则，在每个阶段后显式调用 `intervention()`，两个新事务均在请求头
阶段得到 disruptive 403，与 Rust 的 Deny 403/289302 一致。双方均继续执行完整阶段，
并非宿主遇干预即停止。每次查询初始化状态为 200，之后释放原生 URL/log 分配。
重定向目标只是数据，从不访问。

`corrected-{native,rust}.txt` 保留全部阶段观测：连接、POST URI/查询、普通头和
Cookie、请求头、表单体追加及处理、响应头、响应体追加及处理、日志。Rust 的 URI/
头附加 API 不等同于原生阶段返回 API；不把数字返回值与 Rust outcome 直接比较。
原生成功返回与干预均记录。原探针工件 382cdaec-6971-493d-9db9-e73fd62688d9 和
bf9b995d-4b61-439c-aa8e-4d46c9abb515 在工件 API 中不可用，故不声称审计过原程序。
现有原输出缺少干预查询，新公开 API 执行直接补齐此观测。

## 实际缺失的有效动作语义

另一个普通 SecAction 控制揭示真实差异：阶段默认 TX 赋值追加在最终干预动作之后，
Deny/Redirect/Allow 提前返回导致赋值丢失。原生先执行显式赋值，再执行阶段默认
赋值，最后执行干预动作。修复只把 SecAction 的默认赋值插入最终干预动作之前，
不改变条件 SecRule。保留的修复前测试显示 apple 而非 pear。没有按输入或 ID 特判。

固定矩阵含原始及缩减重定向/drop 顺序、非活动控制，以及 deny/drop/redirect/
三种 allow/pass 与先后声明默认动作：20 个规则集，各两个新事务。双方日志阶段
读回 fruit=pear/count=1。永久 Rust 回归直接检查 TX 和宿主结果。此范围不证明所有
消息、日志、审计兼容；任意自定义运行时动作的默认赋值顺序、条件规则的干预默认
以及所有动作更新组合不在范围内。

## 离线复现

命令与英文版完全相同：设置 `CARGO_NET_OFFLINE=true`，锁定构建 `secaction_order`
示例，用 pkg-config 的 modsecurity 编译 `native.cpp`，运行 `test_run.py` 控制及
`run.py`，最后运行 `secaction_default_assignments_precede_effective_disruption`。
详见英文版可直接执行的完整命令段。

探针断言显式干预存在性、状态、disruptive 及目标，不以阶段成功代替。已知答案控制
区分成功且有/无干预；缺失及截断观测必须失败。进程退出、加载和版本均检查。
`paired-results.json` 保留命令、输入名、退出码及原始 stdout/stderr；环境版本和
原生源码归档摘要见 `environment.txt`。使用未修改的本地 v3.0.17 公开 API，无网络、
原始夹具修改或插桩。C++ 探针不链接进生产库。

检查按版本、命令、配置和结果分别记录于 PR。§2.2 尚未满足；Gap 等待独立及集成复验。
