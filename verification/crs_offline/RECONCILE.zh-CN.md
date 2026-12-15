# 结果对账

`reconcile.py` 按精确元组 `(suite, revision, source, ordinal, hash)` 连接 JSONL 声明清单和两侧 runner 形状的终态投影。每行须包含上述字段；终态行还可包含 `content_hash` 和 `error`。`content_hash` 表示待比较的输出身份，与清单输入哈希不同。

运行示例：`python3 verification/crs_offline/reconcile.py --inventory inventory.jsonl --left left.jsonl --right right.jsonl --discovery partial`。发现范围独立声明为 `complete`、`partial` 或 `unknown`；无效值会被报告。摘要分别保留发现范围、两侧终态行数/键数及可用比较数。问题类型区分无效行/范围、重复键、孤立项和缺失项、runner 错误、revision 不一致及输出内容哈希不一致。计数不构成配对依据。只有同一声明身份在两侧各有恰好一条无错误结果时才计为可用比较。报告不证明发现过程穷尽。

自测仅使用无害合成身份：`python3 -m unittest discover -s verification/crs_offline -p 'test_reconcile.py'`。
