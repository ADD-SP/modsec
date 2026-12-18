# 元数据引号对核对（T-2768）

## 结论与范围

在主线 `58df8578be9d04e5203055ee8bf0db462bc88a54`，相同字节
`accuracy:'7',maturity:8` 在未修改的 v3.0.17 与 Rust 公开消息接口中均为
accuracy 7 / maturity 8。Gap 中该输入的 7/0 描述过时，并非另一种可观察结果。
`2d749a37a170f168b14ea2a712988983ceef3b3e`（#1218，T-2531 /
T2525-002）已修复独立字段赋值并把旧测试的 7/0 改为 7/8。本任务不修改引擎。
错误 Gap 语句始于 `ee148637f66ffbbfa96fbb7d58dede2ea8e0a261`，随后未同步更新。
历史补丁及原 Gap 全文保留在 `evidence/`。

以下每行均分别执行 SecAction 和 SecRule；逗号分隔、ASCII 单引号：

| 用例前缀 | 末尾元数据 | 两端结果 |
|---|---|---|
| qf、original | `accuracy:'7',maturity:'8'` | 接受，7/8 |
| qr | `maturity:'8',accuracy:'7'` | 接受，7/8 |
| mo | `accuracy:'7',maturity:8` | 接受，7/8 |
| mr | `accuracy:7,maturity:'8'` | 拒绝 |
| ra | `accuracy:1,accuracy:2,maturity:3` | 接受，1/0 |
| rm | `maturity:8,accuracy:7,maturity:9` | 接受，0/8 |
| bare_forward | `accuracy:7,maturity:8` | 接受，7/0 |
| bare_reverse | `maturity:8,accuracy:7` | 接受，0/8 |
| mixed_space | `accuracy:'7', maturity:8` | 接受，7/8 |
| reverse_mixed | `maturity:'8',accuracy:7` | 接受，7/8 |

共实跑 22 配置：两端均接受 20、拒绝 2。消息数量、顺序、ID、文本、accuracy、
maturity 一致。接受后的请求头处理无干预。原版 severity 0/空 data 与 Rust
缺省 severity/logdata 均原样保存，不声称可选 API 表示相同；拒绝配置不执行事务。
扫描器 FREE_TEXT_QUOTE 允许逗号但终止于单引号，因此引号与字段顺序不可互换。
只读源码依据为 seclang-scanner.ll:442、556–557、577–578 及
accuracy.cc、maturity.cc:36–38；无插桩或参考源码改动。

## 来源与复现

T-612 原报告（#328 评论 #7722931094，Rust
`54e9ac0329861d1dcb7b1e60dc9b9923069eae8f`）针对两个字段均有引号：
原版 7/8、当时 Rust 7/0。该历史差异未被本报告否定。
`cases/original_*.conf` 按 Gap 重建原单行输入，不增加 engine 或 log 指令。
T2744 输入增加 SecRuleEngine On、log 并换 ID；这些版本均在本次执行，数值相同。
永久测试还在末尾数值对前放置 logdata/tag/rev/ver/severity，不构成 7/0 的原因。

原 T2744 存档为 `3781361e-8a55-4039-8b86-153730844f4b`，SHA-256
`12892e5f2564e6c2f88dac96bcaea7d970ce6d4f2c4cc45c1571991258a13543`，
记录版本 `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`。其公开客户端、12 个输入、
原始结果和 README 原样保存在 archive-t2744/；不复制二进制、构建目录和独立 Cargo
清单。原调用未锁定且更新依赖，不作为锁定构建证据。本次不重跑该历史 SHA。
新 Rust 客户端直接读取两端共享文件，使用仓库锁文件离线构建。SHA256SUMS 校验
保留文件，不认证无法取得的历史存档。

从仓库根目录运行（完整命令与英文报告相同）：

```sh
bash verification/metadata-pair-reconciliation/reproduce.sh /tmp/t2768
(cd verification/metadata-pair-reconciliation && sha256sum -c SHA256SUMS)
cargo test --offline --locked -p modsec --test message_logging
cargo test --offline --locked -p modsec --test phase1
cargo +nightly fmt --all -- --check
cargo clippy --offline --locked -p modsec --all-targets -- -D warnings
```

主 evidence/native/、rust/ 是原主线实跑；runtime-identified/ 在引擎等价的
`6030feec5edeffdb1818cc13a636bfbe180a9ded` 重跑同 22 输入。新原版客户端仅增加
运行时版本输出、参数及文件检查，保留原公开 API 操作，原源码另有存档；运行时报告
ModSecurity v3.0.17 (Linux)。evidence/ 保留允许记录的工具版本、参考源码哈希、
链接与原始输出。两端仅处理内存 GET /x，不使用网络、外部数据、hook、改动的官方预期
或参考实现。继承 Cargo 配置。脚本临时创建并清理一个 example，应在干净仓库根运行。
没有新自动兼容判定器；表格来自限定范围原始输出，含接受、裸数值及拒绝的已知答案控制。
永久回归为 message_logging::rule_messages::quoted_accuracy_and_maturity_are_independent_metadata_fields，
覆盖两种指令、原控制及周边元数据；本次新增逗号空格与反向混合控制。相关回归为
message_logging::numeric_following_message 和 secaction_numeric_boundary。

## held 与限制

- held：原源码 `4c1467c7-3dad-4807-9d31-9cb9a2774015`、原结果
  `1a6af2ca-e103-4d9b-861f-58eab34cbedf`、修正 SecRule 源码
  `d77eb551-c670-4324-b57a-d3397a1b7efa`、结果
  `6fdb07f3-324b-4599-8c10-5de475867282`；后两项下载返回 artifact unavailable。
  无法确定旧探针精确顺序或旧原始报告是否转录错误，不计重跑或通过。
- 历史 Rust 行为来自 Git/报告，不是旧引擎新执行。当前结果不能证明历史探针相同，
  只消除当前相同输入期望的矛盾。
- 独立当前 head 审查和集成复验仍待完成；Gap 不关闭，不声称整体元数据兼容。
- T2531-001 源码分帧、裸字段后的其他动作、转义引号完整性、默认动作、Include、
  官方全套、CRS、随机验证均 held/本次未执行，不计兼容。
- 无生产/API/依赖/锁文件修改，直接及间接受影响的项目自写 unsafe/FFI 对象为空。
  测试与离线观察客户端不改变生产内存契约；不为无关对象出具 Safety 结论。
  快速迭代阶段 §2.2 仍未满足。

## 作者检查

clean=true 容器无预热和共享 sccache，检出上述主线，并复制最终变更的测试文件
（SHA-256 `1051e0bcf54d51c88b53cffc05adbb0ba4d5d038e265d52474404e34176034f2`）。
锁定离线 message_logging 共 282 通过，包含指定成对回归；生产源码与 Cargo.lock
和本 PR 相同。首次干净离线尝试因缺少缓存 json-event-parser 而 held/环境失败，
未执行测试；在暖工作区执行 `cargo vendor --offline --locked /tmp/t2768-vendor`，
本地转移生成的依赖源与配置后，干净重试通过。命令为
`cargo --config /tmp/t2768-vendor-config.toml test --offline --locked -p modsec --test message_logging`。
仅改变离线依赖源，不覆盖编译链接参数；原始干净构建测试日志另存档。
Shell 语法和 SHA256SUMS 检查通过；原版客户端缺失参数和不存在文件均返回 2，
正常/加载错误控制见原始成对输出。phase1、fmt、all-target Clippy 结果在 PR
按精确检查版本报告。
