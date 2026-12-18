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
- Clean locked build, existing regression suite, §2.1, Clippy and final fmt:
  pending, not inferred from targeted results.
  干净锁定构建、既有回归、§2.1、Clippy 和最终 fmt 尚待执行，不能由定向结果推断。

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
