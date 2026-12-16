# 原始字符串 UNIT 文件的有限准入

`admit_string_units.py` 仅准入 v3.0.17 安装目录中的完整 `beginsWith.json`、`streq.json`、`strmatch.json`、`within.json` 和 `unconditionalMatch.json`（共 28 个从零开始的位置）。脚本核对附录 A 发布归档 SHA-256，并逐字节比对归档成员与安装文件；调用任何 producer 前先对全部案例进行被动预检。仅接受字段形状精确、名称相符、`type: op`、整数期望值 0/1，且输入与操作数仅含 ASCII 字母、数字、空格的记录。任一不符即拒绝整个批次，保留原因、不返回结果、不显示源内容；路径不可由调用者指定。

固定准入通过共享提取器，以真实操作符源目录为根，仅过滤这五个相对路径。因此发现记录保留真实源根、发布归档摘要、逐文件完整摘要及原始从零开始序号。共享 `fruit_operator_batch.measure()` 对这些已发现绑定运行两端实际本地 producer。声明台账分别记录发现处置、观测/配对处置及期望可用性；28 个配对结果不会掩盖缺失兄弟观测。原始历史证据原样保存在 `evidence/original-string-units/paired-results.json`；修正结果见 `evidence/original-string-units/corrected-results.json`。原范围故障记录于 `verification/gaps/VERIF-UNIT-DISCOVERY-IDENTITY-001.md`。

这仅是普通文本样本：无动作、正则模式、副作用、外部依赖、流量或命令钩子。明确保留 unsupported/missing 观测；其他合成 fruit 夹具不会被冒称为原始案例。修正证据不是独立集成证据，也不获得官方信用。

## 复现与范围限制

环境：附录 A 的 `/opt/modsecurity-3.0.17`、上述发布归档 SHA、`run_reference.py` 使用的本地 C++17 参考构建，以及仓库 `Cargo.lock` 锁定的 Rust 工具链/依赖。仅运行：

```sh
python3 -m unittest verification/unit-inventory/test_admit_string_units.py
```

正向测试实际运行两端 producer；负向测试验证身份失败时关闭准入。不会运行更广单元清单、官方套件、安全场景；也不代表一般操作符兼容性。记录仅涵盖这 28 个符合条件的位置，不对拒绝记录或其他语料作覆盖声明。
