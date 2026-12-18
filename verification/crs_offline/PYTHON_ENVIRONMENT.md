# Fresh Python verification environment

This is the sole supported Python setup for the offline CRS tools and the CRS source reader. It uses a disposable virtual environment; it does not use `/tmp/crsenv`, system site-packages, or a globally mutable install. The tools use standard-library `unittest`, so pytest is not needed. PyYAML and ruamel.yaml are verification-only, not engine dependencies.

From the repository root (Python 3.10+ with `venv`):

```sh
python3 -m venv .venv-crs-verify
. .venv-crs-verify/bin/activate
python -m pip install --disable-pip-version-check -r verification/crs_offline/requirements.txt
python -m pip install --disable-pip-version-check --no-deps --require-hashes -r verification/crs-source-reader/requirements.lock
python verification/crs_offline/check_python_environment.py
PYTHONPATH=verification/crs_offline python -m unittest discover -s verification/crs_offline -p 'test_host_request.py' -v
PYTHONPATH=verification/crs_offline python -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v
```

For targeted stage/predicate/adapter checks, from `verification/crs_offline` run `python -m unittest test_engine_stage test_original_stage_pair test_empty_id_predicates test_original_predicates test_adapter test_host_authority -v`. These exercise different targeted areas and do not replace the full validation plan. `python -m unittest test_engine_stage_kat -v` is separate; a producer KAT may fail with `load_evidence_unavailable` while its prerequisite task is pending. Preserve that as a failure/hold, not a pass.

The two requirement files intentionally complement one another: the first pins PyYAML, the second pins and hash-verifies ruamel.yaml. Keep both installs, in that order, including when the first file is installed from an approved cache. For offline installation, stage approved wheels for exactly these pinned distributions (and any platform-specific PyYAML wheel) in a local wheelhouse, then substitute `--no-index --find-links /approved/wheelhouse` for each pip install. The source-reader lock still requires hashes; do not bypass `--require-hashes` or allow dependency resolution with `--no-deps` omitted. Verify wheel hashes against trusted provenance before staging. Record Python/pip and wheelhouse provenance with run evidence.

The version/import gate above must succeed before interpreting test outcomes. It reports missing or wrong versions and exits nonzero. To verify its negative path independently, invoke it in a fresh venv before installing requirements: it must fail naming both missing packages. A wrong version likewise fails; recreate the venv and install the pinned recipe rather than upgrading in place. Do not classify setup failures as adapter or original-engine outcomes.

The targeted commands are adapter/source-reader self-tests only. They neither run original CRS stages nor establish engine compatibility. Run the task-specific verification commands separately and preserve their actual results.
