# 全新 Python 验证环境

这是离线 CRS 工具和 CRS source reader 唯一支持的 Python 环境方案。使用一次性虚拟环境，不依赖 `/tmp/crsenv`、系统 site-packages 或可变的全局安装。工具使用标准库 `unittest`，无需 pytest。PyYAML 和 ruamel.yaml 仅供验证使用，不是引擎依赖。

在仓库根目录执行（Python 3.10+，含 `venv`）：

```sh
python3 -m venv .venv-crs-verify
. .venv-crs-verify/bin/activate
python -m pip install --disable-pip-version-check -r verification/crs_offline/requirements.txt
python -m pip install --disable-pip-version-check --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock
python verification/crs_offline/check_python_environment.py
PYTHONPATH=verification/crs_offline python -m unittest discover -s verification/crs_offline -p 'test_host_request.py' -v
PYTHONPATH=verification/crs_offline python -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v
```

两个依赖文件有意互补：第一个固定 PyYAML，第二个固定并以哈希验证 ruamel.yaml。即使从获准缓存安装，也必须按顺序安装两者。离线安装时，将获准的这两个固定发行包（以及适合平台的 PyYAML wheel）放入本地 wheelhouse，然后在每条 pip install 命令中用 `--no-index --find-links /approved/wheelhouse` 替代网络索引。source-reader 锁仍须使用哈希；不得绕过 `--require-hashes`，也不得省略 `--no-deps` 允许依赖解析。暂存前须根据可信来源核验 wheel 哈希，并在运行证据中记录 Python/pip 及 wheelhouse 来源。

在解释测试结果前，必须通过上述版本与导入检查。缺失或版本错误会被明确报告并返回非零。独立验证负向路径：创建全新 venv、尚未安装依赖时运行检查脚本，必须失败并指出两个包缺失。错误版本同样必须失败；应重建 venv 并按固定方案安装，不要原地升级。环境配置失败不得记作适配器或原始引擎结果。

以上定向命令仅为适配器/source-reader 自测，不运行原始 CRS 阶段，也不能证明引擎兼容性。请另行执行任务要求的验证命令并保留实际结果。

定向阶段/谓词/适配器检查可在 `verification/crs_offline` 下执行：`python -m unittest test_engine_stage test_original_stage_pair test_empty_id_predicates test_original_predicates test_adapter test_host_authority -v`。这些检查覆盖不同定向范围，不能替代完整验证计划。`python -m unittest test_engine_stage_kat -v` 应单独运行；前置任务尚未完成时，producer KAT 可能因 `load_evidence_unavailable` 失败。须保留为失败/阻塞，不得记为通过。
