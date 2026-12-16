# 原始 noMatch 的有界准入

`admit_no_match.py` 仅准入完整的已安装 `operators/noMatch.json`：恰好三个原始位置，并绑定发布归档 SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50` 及规定的已安装文件/归档成员 SHA-256 `c5fba076e49a88c732a89be948a065cb2ad0da1cbd5998679ec24bf8608c6245`。调用共享配对生产者前，会先对全部字节进行被动预检。受限字面量模式只允许 ASCII 字母、数字、普通空格（或空串）、固定操作符声明字段及整数 0/1 预期值。重复键、转义、额外字段或任何不合规位置都会使整份文件拒绝且不派发。

固定测量路径保留原始源字节、摘要、路径和从零开始的序号，并保留 native/Rust 原始生产者观测及配对账本。预期值、native 结果与 Rust 结果分别记录；本次有界扩展不修改现有五文件/28 位置准入。普通 `noMatch` 位置由此专用准入/测量路径处理（`test_admit_no_match.py`），而非转换或通用缺失输出推断。历史 runner 映射仍按未知处理。本任务不表示注册套件已完成，也不是通用运行器。

通过 `python3 -m unittest verification/unit-inventory/test_admit_no_match.py` 复现隔离的正向、负向及失败不派发 KAT。测试仅使用提供的本地源文件和现有公开组件生产者；不涉及外部流量、动作、效果、模式或安全测试。
