# Official suite adapter

This directory contains an offline adapter for collecting results from the
unchanged ModSecurity 3.0.17 GoogleTest unit and regression executables. It
does not invoke libmodsecurity, alter tests, infer compatibility, or compare
implementations. Build and run the upstream executables in an isolated local
checkout, ask GoogleTest to emit XML (`--gtest_output=xml:/path/to/report.xml`),
then ingest any number of reports:

```sh
python3 verification/official/ingest.py unit.xml regression.xml -o results.jsonl
```

Each testcase is emitted once per report with its original suite/name and
assertion outcome. Passed tests retain `expected: "pass"`; failed tests retain
the original failure text and are reported as failures, not transformed into
expected passes. Skipped tests are explicitly marked `unsupported` (not
passed). This format only captures GoogleTest-level outcomes; tests requiring
network services, external files, optional build features, or internal
representations are not automatically classified as unsupported—their
upstream result remains authoritative. If no executable report exists, no
cases are claimed as run. XML setup/teardown errors and malformed reports
cause a nonzero exit.

The adapter is batch-only and stdlib-only. It does not decide whether two
implementations are behaviorally equivalent; a passing upstream assertion is
not itself a differential judgment.
