# T-2932 UNIT 残余用例处置与注册桥接

证据路径核验：链接的 JSON 已纳入 PR 跟踪，路径为
`verification/unit-inventory/evidence/T2844/residuals.json`（Git blob
`aafa275956cadf528463d3f20f55df52db8def00`，SHA-256
`18ec77507654afa9dc942ffe0795207fcc35a3a22f9b08d816ecd73b8771fe27`）。

本文将 T-2844 截止时的 28 个残余位置逐项列明。机器可读主记录仍为
[`evidence/T2844/residuals.json`](evidence/T2844/residuals.json)：其中 `source`、`ordinal`、`source_sha256`、原始
`source_case`、`classification`、转换/执行状态、双方原始进程字节、实际字节及原始断言结果均为权威数据。本文不修改任何原始输入或预期。

| 来源位置 | 逐项适用的处置 |
|---|---|
| `operators/detectSQLi.json` #0、#1、#2 | `explicit_scope_exclusion_not_executed`：不支持的安全语言用例；双方记录明确为保留未执行，不是通过。 |
| `operators/detectXSS.json` #0、#1、#2 | 同上，明确排除；不声明执行或通过。 |
| `operators/rx.json` #8、#11、#12 | 同上，受限范围排除；不声明执行或通过。 |
| `operators/rxGlobal.json` #8、#11、#12 | 同上，受限范围排除；不声明执行或通过。 |
| `operators/geoLookup.json` #1 | 历史 T-2844 记录分类为 `public_adapter_capability_limitation`。当前通过单例双端执行，原样表示并传递 `TestCase` 操作数：native 和 Rust 均初始化成功、实际观测为 `false`（双方兼容，原始断言均通过）。详见 [`evidence/T2963/geoLookup-ordinal-1.json`](evidence/T2963/geoLookup-ordinal-1.json)。这仅更新当前组件观测可用性，不证明原 UNIT 注册，也不更改历史 T-2844 记录。 |
| `operators/validateByteRange.json` #1、#2、#3 | `public_adapter_capability_limitation`：保留原生初始化失败后仍有求值观测；Rust 构造器拒绝且无错误后的组件。不得当作 Rust 布尔结果。 |
| `transformations/escapeSeqDecode.json` #5 | `reference_harness_indeterminate_conversion`：原始 `%3x` 对 `\\xga` 的转换使输入及预期均不确定；双方不执行，不推断实际值或比较结果。 |
| `transformations/phpArgsNames.json` #2–#12 | `shared_reference_expectation_deviation`：双方按未修改的通用工厂回退执行并保留输入；每一原始预期输出断言在双方均失败。失败不是通过，也不是引擎间差异。 |

历史 `base64Decode.json` #5 不是上述 28 项之一，而是额外的历史残余；固定 SHA 重跑已观测到一致。完整 29 项历史仍保留在 [`evidence/T2844/residuals.json`](evidence/T2844/residuals.json)。

## 注册/计数桥接状态

已验证的源出现位置总数为 4336（3955 个 operator 加 381 个 transformation 数组位置），并绑定源字节及序号。这并不能证明原 runner 注册。归档的 `unit.cc` 显示数组加载及追加逻辑，但不是逐位置运行时回执；资源跳过分支也不能证明未分派。现有静态 source-selection crosswalk 同样认证 4336 个被选择位置，而 T-2890 直接捕获的原 runner 回执仅覆盖 13 个 `phpArgsNames` 用例。

历史 4329 标题无法映射到具体身份：缺少经认证的历史命令、源清单或逐位置输出。七项差值只是算术，并非七项漏注册的证据。因此没有回执的位置继续标记为 `unknown_no_original_harness_receipt`，不伪造或丢弃任何位置。此差异和缺少回执仍是明确验证阻塞；4336 项组件账本及本处置不表示原 UNIT 可执行文件运行了全部用例，也不表示 §5.2 已完成。

## 复现与已知限制

仅重现新增的 GeoLookup 单例双端观测（不运行上游 UNIT runner）：

```sh
python3 verification/unit-inventory/reproduce_t2963_geolookup.py \
  --native /tmp/t2963-native --rust target/debug/modsec-unit-replay \
  --output /tmp/t2963-row.json
```

命令在分派前验证固定本地夹具摘要和序号。native runner 的构建命令、实际观测及测试 SHA
记录于 [`evidence/T2963/geoLookup-ordinal-1.json`](evidence/T2963/geoLookup-ordinal-1.json)。


通过以下命令复现固定 SHA 组件观测及 reconciliation：

```sh
bash verification/unit-inventory/reproduce_reconciliation.sh /tmp/unit-accounting
```

该 runner 离线运行，并保留不支持、held、转换不确定及断言失败结果。`evidence/T2844/summary.json` 与 [`evidence/T2844/residuals.json`](evidence/T2844/residuals.json) 提供计数和详细原始证据。本证据集没有其余 4323 个位置的原 runner 回执。12 个排除项、仍未解决的三个 `validateByteRange` 初始化后适配限制和一个转换缺陷均未表示为成功执行。GeoLookup 单例结果不代表完整上游 runner 重跑，也不证明注册。本工作不涉及生产引擎或依赖变更。
