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
