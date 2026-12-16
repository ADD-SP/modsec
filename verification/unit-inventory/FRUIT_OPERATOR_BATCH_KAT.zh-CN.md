# 五条水果用例实测 KAT

仅运行此显式 KAT：

```sh
python3 -m unittest verification/unit-inventory/test_fruit_operator_batch.py
```

该测试仅在 `fruit_batch_ledger.py` 声明的两个源文件中创建五条普通合成用例，经提取器发现账本处理，并保持此临时源目录存活。它对精确的五用例发现调用真实原生 `contains`、`lowercase`/`none` 生产者以及实际 Rust 操作符/转换适配器，再将结果传给 `paired_report.report`。空输入转换也实际运行。KAT 控制覆盖保留身份重排、丢弃/缺失观测、改变输入/观测、有意不运行生产者、两个生产者均与预期不符，以及缺少预期值。实际观测、生产者断言一致性检查（其 pass/fail 声明是否符合观测及夹具预期）、实际值是否符合夹具预期分别保留。`assertion_consistent_with_observation` 不是实测结果；`observation_agrees_with_fixture` 才是实测结果与预期的比较；缺失预期不会抹去可信的实际观测，但会明确标记预期状态。此命名 KAT 不调用旧版水果发现命令、默认 CLI、工作区测试套件或实时流量。

`test_decoder_to_paired_ledger_rejects_repeated_first_frame` 使用合成的三条操作符批次，并将第一条有效线路响应重复三次。它实际运行原生帧解码器、原生投影和配对账本：重复帧造成响应身份重复且有歧义，因此三行（包括第 0 行）均不是可靠测量。每个不可用行都保留原始帧证据，账本测量数为零。这不同于“一个身份唯一且完整的兄弟行 + 一个缺失或截断行”：完整兄弟行仍可测量，不可用行则不能。参见已集成的 [#819](https://github.com/ADD-SP/modsec/pull/819) 及范围限定的 §5.5 记录 [VERIFICATION-NATIVE-PROJECTION-001](../gaps/VERIFICATION-NATIVE-PROJECTION-001.md)。

`test_decoder_to_paired_ledger_retains_missing_count_and_truncation` 仅使用两条合成操作符请求，注入一条身份唯一且完整的帧，后接缺失行或未终止尾部。完整兄弟行仍是可信测量；缺失/截断行保持不可用。精确保留接收字节（包括截断样例中的非 UTF-8 字节）作为原始证据。解码批次错误绝不转换为 verdict。

原生生产者调用前后都会重新读取已准入源文件，并核对原始字节/摘要及发现清单。负向 KAT 会修改并删除源文件，确认两者均不能被当作有效测量。

生产者路径还支持按文件稀疏投影：选中的用例携带源文件序号，而非压缩后的请求序号。`test_sparse_operator_projection_keeps_original_file_ordinals` 在两条合成操作符用例之间放置一条不支持的 JSON 行，并运行两个组件生产者，检查原始序号和有效输入。旧版按位置索引的流水线仍未改造；此增量范围有限，不涵盖该旧路径。

两个生产者均会在不支持的已声明操作符两侧保留受支持的同级用例。Rust 适配器精确的 `not_supported_operator` 响应，以及原生运行器经 ID/输入回显认证的 `ERROR\tunknown operator` 帧，均明确表示无结果，绝不作为测量值。原生 KAT 使用不可变源字节及摘要、原始序号，并通过实际本地参考生产者运行合成 `contains`、不支持操作符及 `streq` 用例。格式错误或其他错误响应、重复 ID、缺失/多余身份仍会失败关闭。发现账本仍是分母；这是 §5.5 的工具/验证范围证据，不是引擎行为结果。

## 显式快照调用接口

本地 QA 也可调用 `fruit_operator_batch.measure(snapshots)`，传入由合成相对名称映射到不可变 `bytes` 的映射。接口会创建新的临时聚合，执行实际声明发现与摘要绑定，并将投影后的声明输入交给两个现有 producer 和比较器。覆盖多个来源、每文件原始序号、保留不支持的同级项，以及区分实际值与预期断言；仍会验证来源。范围仅限本地合成 fruit 标签的操作符/转换 JSON，不是通用 runner、语料执行、安全输入测试或覆盖率声明。无参旧 KAT 仍保留。

转换证据将 producer 观测与测试预期断言分开。未知名称的原生原始结果与 Rust 的 `unsupported_transformation` 独立保留；本 KAT 中原生返回未变化的输出，而 Rust 明确报告不支持。两侧都不会被改写成与另一侧一致。若原生返回有效的 `ERROR`，也会作为带原因码的不可用结果保留，不会当作转换成功。测试分别覆盖缺失 `output`、显式空输出及故意错误输出。原始发现 ledger 保留全部来源位置及摘要。

用以下命令复现真实 producer 路径及同级项/预期状态检查：

```sh
python3 -m unittest verification.unit-inventory.test_fruit_operator_batch
python3 -m py_compile verification/unit-inventory/fruit_operator_batch.py verification/unit-inventory/project_outcomes.py
```
