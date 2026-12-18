# Check ledger / 检查记录

Production engine and dependencies remain pristine at
`76eb179f4bd72b3ab0df65c68835918d9baace9c`; tests/fixtures are new.
生产引擎与依赖保持上述主线版本未修改；新增测试和夹具。

- Targeted normal/boundary/error self-test / 定向正常、边界、错误自测:
  `cargo test -p modsec --test request_count --locked --offline capture_readback`:
  PASS, 2 tests executed, 189 filtered. Initial compilation failed for missing
  Observer::on_phase; implemented the required method and reran successfully.
  两例通过；首次编译缺少 Observer::on_phase，补全后重跑通过。
- Paired ordinary matrix / 普通双端矩阵: `OUT=/tmp/t2857/paired
  WORK=/tmp/t2857/probe bash verification/request-count-capture/reproduce.sh`,
  then compare.py: PASS, 18 file pairs /80 transactions /2 rejection pairs.
  18 个文件对、80 个事务、两个拒绝对通过。
- Comparator controls / 比较器控制: `python3
  verification/request-count-capture/compare.py --self-test`: PASS.

- Clean locked affected build / 干净锁定受影响构建: PASS at source/test
  checkpoint `e9111f5e49799baad99975d0ad750750a498fb19`, isolated
  `create_container(clean=true)`, no preheat/shared sccache. Git archive SHA256
  `efe75eba29b8c1be36829223a611ab5d110f4e19d847cb40c448c806950364ea` extracted
  into empty /tmp/t2857-clean. `cargo build -p modsec --locked --offline
  --config /tmp/t2857-vendor-config.toml` used locked vendored dependencies
  (no dependency changes). Artifact `b4eb5662-cda8-4a47-b289-458901c58b1c`.
  First offline attempt lacked cached json-event-parser; supplying the locked
  vendor snapshot fixed the environment and the rerun passed.
  首次离线构建缺少缓存依赖，提供锁定 vendor 快照后通过，无依赖变更。
- Inherited target-dir control / 继承目标目录控制: PASS. Old assumed WORK path
  absent; Cargo JSON selected /tmp/t2857/probe/target/debug/combined-probe;
  full 80 transactions agree. Build artifact
  `4a1fcf74-6013-4d0c-a14c-d222fb703ff7`. Permanent rerun entry point:
  `bash verification/request-count-capture/adapter-kat.sh`.
  旧假定程序路径不存在，实际程序完成 80 例且一致；上列脚本提供永久重跑入口。

## Completed final checks / 已完成最终检查

Checked revision: `8a79ae3125b7b16e49d30b0b98ba8a9b9a405a8e`.
Job `job-0000000000004954` passed with inherited Cargo settings, default
preheated workspace and locked offline dependencies; no RUSTFLAGS override.
以下检查均在上述版本执行，沿用 Cargo 配置、默认预热环境及锁定离线依赖，未覆盖 RUSTFLAGS。
The clean build above remains valid: only scoped adapter/comparator files
changed afterward, not engine, tests, dependencies or build configuration.
上述干净构建仍适用：其后只变更局部适配器与比较器，未改变引擎、测试、依赖或构建配置。

| Check / 检查 | Command / 命令 | Outcome / 结果 |
| --- | --- | --- |
| Affected regression / 受影响回归 | `cargo test -p modsec --test request_count --locked --offline` | PASS, 191 tests / 191 例通过 |
| Library / 库 | `cargo test -p modsec --lib --locked --offline` | PASS, 332 tests / 332 例通过 |
| Integrated regression / 集成回归 | `cargo test --workspace --locked --offline` | PASS, all targets and doctests / 全部目标与文档测试通过 |
| §2.1 example / 示例 | `cargo run -p modsec --example three_transactions --locked --offline` | PASS, GET Continue; POST deny 403; GET Continue |
| Formatting / 格式 | `cargo +nightly fmt --all -- --check` | PASS / 通过 |
| Clippy | `cargo clippy -p modsec --all-targets --locked --offline -- -D warnings` | PASS / 通过 |
| Comparator KAT / 比较器控制 | `python3 verification/request-count-capture/compare.py --self-test` | PASS / 通过 |
| Paired replay / 双端重放 | `OUT=/tmp/t2857-job-paired bash verification/request-count-capture/reproduce.sh` then `python3 verification/request-count-capture/compare.py /tmp/t2857-job-paired` | PASS, 18 pairs / 80 transactions / 2 rejection pairs / 18 对、80 事务、2 拒绝对通过 |
| Adapter KAT / 适配器控制 | `bash verification/request-count-capture/adapter-kat.sh` | PASS, old assumed executable absent / 旧假定路径不存在且控制通过 |

Raw logs and paired observations: artifact
`c7984929-16a0-4b43-ae2a-1e6ac46ff225`, SHA256
`f7be62b598b5e2bc590b1862531f544ecb933cde763c8f32219763d35bf75c38`.
Command/status ledger: `707a6610-4ed2-4a54-ab74-0a015ae2e685`;
checked revision: `25ffbfb3-8599-429f-9326-02c92b704152`.
原始日志、双端观测、命令状态与版本分别保存在上述制品；未将自测当作独立复验。
Independent review/verification remains required; no Gap is closed by self-test.
仍需独立审查与复验；自测不关闭 Gap。
