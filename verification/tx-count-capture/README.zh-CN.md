# TX 计数捕获兼容性（T-2851）

固定基线为 `ebf56700fc911c6e59ed9756e267a952526f665f`。
`before/` 保存此基线上原版 v3.0.17 与 Rust 公开 API 的观测，包括
PR #1373 未改动的原始反例及普通规则 ID、键和值变体。没有网络流量或插桩。

第一步修复在条件取反和规则动作之前发布成功的 TX 计数正则捕获，复用现有
运行时操作数展开路径。未匹配的组保留旧值，与原版观测一致。
此检查点的三个 `request_count::tx_capture` 分组测试通过。

待完成：独立 multiMatch 的轮次选择、捕获快照及可观察元数据/副作用重放，
保存的 `rounds*`、`string-rounds`、`numeric-rounds` 已复现这些差异，另步修复。
Gap 仍为 OPEN，等待后续修复和独立复验。

复现命令：`OUT=/tmp/t2851-paired bash verification/tx-count-capture/reproduce.sh`。
脚本只使用本地合成输入、未修改原版公开 API 和 Rust 公开 API。
`SOURCE_ROOT` 指定固定 Rust 检出；`WORK` 指定私有临时客户端构建目录。
保留继承的 Cargo 配置和锁定/离线依赖。`generate.py` 仅重新生成普通夹具；
原始反例保持不变。
