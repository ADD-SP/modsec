# 检测器契约基线集成

Swarm merge_base 将主线 2eeabec627cc0abfd80c99859902b1dd18b4c5ad 合入
原发布版本 c4d919f368b99eb33680f6be1d78a24cb9f95262。共同祖先为
f23f5629d24da2a282ec54f8665e2473288406a8，集成提交为
6ab726ada7e2311d420a7bdd19a8530318a2c072。

唯一冲突文件是 build.rs：保留 #1174 的 cc 构建器、检测器编译单元及
编译器/来源输出，不恢复 A2 已删除的 CXX 集合排序桥或依赖。没有手工
搬运无关求值器代码。detector.rs、detector_abi.c、compile.rs、statement.rs、
operators.rs 与该主线逐字相同，保留 #1174 的私有指纹缓冲区、整数 ABI、
错误映射和切片契约，#1217 的引号标签及 #1223 的组件/公开准入区别。
英文同目录说明列出三方核查命令。

实际范围仍为 A2 安全 Rust 集合排序替换及裸名称物理出现分组，不是旧 PR
正文。原有独立实现来源、GNU 常量与位宽策略、复杂度/存储上界及重复项、
大小写、拼写字节不变量均不变。没有新增或升级依赖。#7819637063 的结构化
回调差异仍单列，本次不修复也不隐藏。

§6.4 清单为 modsec::detector 下 detect_sqli、detect_xss 及私有外部声明
modsec_detect_sqli、modsec_detect_xss（含 detector_abi.c 对应函数）。相对
旧头契约直接改变，A2 排序后的编译操作符调用也间接影响这四项。没有新
unsafe impl；旧头桥对象仍已移除，实际 A2 净差异不改变其他保留封装契约。
旧 Safety 不能用于新头；Driver 须安排逐项独立精确版本验证。作者普通
功能测试不能代替该验证，也不运行 raw/unsafe 或安全探测测试。

新头的锁定构建、定向正常/边界/错误回归（含 §2.1）、nightly 格式、全目标
Clippy 及有限公开 API 水果对照分别记录。未受影响范围可保留旧评估的历史
效力。不声称全面兼容、安全证明、跨 ABI 或随机覆盖。
