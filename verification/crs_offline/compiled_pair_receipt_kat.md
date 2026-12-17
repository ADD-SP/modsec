# Fixed retained-fruit compiled producer KAT

Run only from the repository root with the approved local v3.0.17 installation:

```sh
python3 verification/crs_offline/compiled_pair_receipt_kat.py
```

The KAT builds the checked-in C++ fixture and `modsec-unit-replay` with locked Cargo dependencies, feeds the exact checked-in `rust-input.txt` to Rust `--stage --retain-v1 --load-receipts-v1`, and joins the newly emitted producer receipts. It does not use checked-in stdout/stderr snapshots as observations. It exercises only the fixed synthetic `GET /fruit` then `GET /vegetable` pair.

Measured here: both streams report ordered IDs `[73021, 73022]` then `[]`; Rust's receipt bundle joins exact load bytes, load ordinal and observed transaction IDs to retained message siblings. The KAT checks repeated ordered tags, transaction-local identity, and distinguishes empty native strings from unavailable Rust values. In-memory negative controls reject identity swaps, changed source/load evidence, missing receipts/messages, altered IDs and sibling leakage. The report gate remains `incomplete`: independent inventory, startup, profile and expectation links are absent. This is not authentication, an official-suite result, or a compatibility claim. Native empty strings do not prove action presence.

## 固定 retained-fruit 编译生产者 KAT

在仓库根目录、具备获准的本地 v3.0.17 安装时运行：

```sh
python3 verification/crs_offline/compiled_pair_receipt_kat.py
```

KAT 会编译检入的 C++ 夹具及锁定依赖的 `modsec-unit-replay`，将原样检入的 `rust-input.txt` 输入 Rust `--stage --retain-v1 --load-receipts-v1`，并关联本次新生成的生产者回执；不会把检入的 stdout/stderr 快照当作观测。仅执行固定合成 `GET /fruit`、`GET /vegetable`。

实测两路的有序 ID 均为 `[73021, 73022]`，随后为空；Rust 回执将精确加载字节、加载序号和观测到的事务 ID 关联到保留消息。KAT 检查重复有序标签、事务局部身份，并区分原生空字符串与 Rust 不可用值。内存负向控制检查身份交换、源/加载证据篡改、缺失回执/消息、ID 修改及兄弟事务泄漏。由于缺少独立 inventory、startup、profile 和 expectation 关联，报告状态仍为 `incomplete`。这不构成认证、官方套件结果或兼容性声明；原生空字符串不能证明 action 存在。
