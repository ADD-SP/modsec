# Local batch accounting / 本地批次记账

This verification-only layer binds already-produced local stage records to the structural inventory. It does not read or run a corpus, generate requests/rules/payloads, launch commands, evaluate predicates, or claim CRS completion. It reuses `inventory.py`, `prepared_ingress.py`, and the existing replay producer's records; producer execution remains a separate explicit local action.

本验证专用层将已有的本地阶段记录绑定到结构清单。它不读取或运行语料、不生成请求/规则/载荷、不启动命令、不评估断言，也不宣称 CRS 已完成。它复用 `inventory.py`、`prepared_ingress.py` 和现有回放生产器记录；生产器仍须由调用方单独显式运行。

Inputs are the inventory JSON, an array of existing producer records, explicit root and digest-source attestations, plus source/config files whose SHA-256 values are recorded. Each record must include the ingress bindings, path, inventory digest, test ordinal and stage ordinal. File path is part of identity, so equal basenames in different directories remain distinct. Stage order follows inventory order. `observed` and `not_called` are distinct local observations; `failed`, `timed_out`, missing, duplicate and invalid statuses remain terminal failures on their stage without erasing sibling results. Raw-output references are retained verbatim. Neither row totals nor an `accounted` status asserts fixture success.

Existing single-producer accounting remains the default. For two or more explicitly named producers, pass repeated `--producer-id NAME` options and put the same `producer_id` in each record. Each expected producer is reported separately for every inventory stage; absent, failed, malformed-status and repeated records on one producer side remain visible. Records tagged with undeclared producer IDs are explicitly reported as `unexpected` and fail that stage rather than being silently accepted. Stage order/source digest are unchanged. This is an accounting dimension, not execution or outcome comparison.

`paired_report.py` also reports each producer's fixture assertion verdict independently (`native_vs_expected`, `rust_vs_expected`), plus exact observed-list agreement (`observed_behavior_agreement`). Comparisons require exactly one trustworthy completed observation on each side. Missing expectations/producers and unsupported or incomplete observations remain unavailable; assertion failures do not erase raw records or observed lists. `run_status` is incomplete whenever any inventory stage lacks a usable verdict/comparison, and is never pass for a partial inventory run. Matched records include their source-array index for traceability.

输入为清单 JSON、已有生产器记录数组、显式 root/digest-source 证明，以及用于记录 SHA-256 的来源和配置文件。每条记录必须包含 ingress 绑定、路径、清单摘要、测试序号和阶段序号。文件路径属于身份，因此不同目录中的同名文件不会合并。阶段顺序遵循清单；`observed` 与 `not_called` 是不同的本地观测；失败、超时、缺失、重复及无效状态会作为阶段终态失败保留，不会抹除兄弟阶段结果。原始输出引用原样保留。行数及 `accounted` 状态均不表示夹具断言成功。

默认仍采用既有单生产器记账。对于两个或更多显式命名的生产器，可重复传入 `--producer-id NAME`，并在每条记录中提供相同的 `producer_id`。每个清单阶段都会分别报告各预期生产器；缺失、失败、状态格式错误及同侧重复记录均会保留。带有未声明生产器 ID 的记录会显式标为 `unexpected` 并导致该阶段失败，不会被静默接受。阶段顺序和来源摘要不变。这只是记账维度，不执行生产器或比较结果。

`paired_report.py` 还分别报告每个生产器相对夹具断言的结论（`native_vs_expected`、`rust_vs_expected`），以及实际观测列表是否一致（`observed_behavior_agreement`）。只有双方各有一条可信且完成的观测时才比较。缺失预期/生产器以及不支持或未完成的观测均保持不可用；断言失败不会抹除原始记录或观测列表。任一清单阶段缺少可用结论/比较时，`run_status` 为 incomplete；部分运行绝不会标记为 pass。匹配记录包含原始数组索引以便追溯。

```sh
python3 verification/crs_offline/batch.py --inventory inventory.json --records existing-records.json \
  --root /absolute/local/root --digest-source supplied-config-v1 --source inventory.json \
  --config local-config.conf --output-dir raw-output --output batch-report.json
python3 -m unittest discover -s verification/crs_offline -p 'test_batch.py'
```

```sh
python3 verification/crs_offline/batch.py --inventory inventory.json --records existing-records.json \
  --root /absolute/local/root --digest-source supplied-config-v1 --source inventory.json \
  --config local-config.conf --output-dir raw-output --output batch-report.json
python3 -m unittest discover -s verification/crs_offline -p 'test_batch.py'
```
