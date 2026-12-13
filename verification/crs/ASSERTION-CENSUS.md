# FTW assertion census

Generated from the adapter's loss-preserving conversion of the installed
OWASP CRS v4.31.0 regression suite (all YAML documents and tests). Source tree:
`/opt/owasp-crs-4.31.0/tests/regression/tests`. The converter produced 5,328
case records from 336 YAML files and 5,334 stage assertion records. This
census counts each output key once per stage where present and each log key
once per log mapping. Empty/absent `output` is not counted as an assertion.

| output assertion | occurrences |
|---|---:|
| log | 5,313 |
| status | 29 |
| retry_once | 5 |
| expect_error | 1 |

| log assertion | occurrences |
|---|---:|
| expect_ids | 4,176 |
| no_expect_ids | 1,088 |
| no_match_regex | 38 |
| match_regex | 12 |

## Coverage status

The current checker evaluates `expect_ids`, `no_expect_ids`, and status
using exact JSON value semantics, with absence of observations reported
pending. It does **not** yet evaluate either regular-expression assertion,
`retry_once`, or `expect_error`; these are explicitly pending rather than
silently accepted. The source expectations remain verbatim in each manifest
record. Thus the inventory is an occurrence census, not a claim that all
assertions pass or that every FTW host behavior is emulated.

Reproduce counts after conversion:

```sh
cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 > cases.jsonl 2> manifest.jsonl
python3 - <<'PY'
import collections, json
out, logs = collections.Counter(), collections.Counter()
for line in open('manifest.jsonl'):
    if not line.startswith('MANIFEST '): continue
    x=json.loads(line[9:]); case=x.get('case')
    if case is None: continue
    for stage in case['assertions']:
        value=stage.get('raw_output') or {}
        out.update(value)
        if isinstance(value.get('log'), dict): logs.update(value['log'])
print('output:', dict(out))
print('log:', dict(logs))
PY
```
