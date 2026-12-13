# Oracle2 (independent compatibility harness)

Oracle2 is a standalone Python 3, standard-library-only tool. It is intentionally
outside production code and has no network client. Use only local reference and
candidate adapters and synthetic transactions; never aim generated traffic at
external systems.

## Generator

```sh
python3 verification/oracle2/generate.py --seed 12345 --count 1000 --output /tmp/cases.json
```

The deterministic grammar-derived subset emits `SecRule` directives, supported
variable selectors, four operators, transformations and actions, plus synthetic
request data. It also mutates directives to exercise rejection. The version and
seed are stored with cases. This is a starter grammar, not a claim of complete
ModSecurity grammar coverage; expand the productions and record a version bump
when doing so. Repeated identical cases are deduplicated.

## Adapter protocol and differential run

Each adapter command is run once per batch with a JSON object on stdin:

```json
{"protocol":"oracle2-batch-v1","cases":[{"id":"...","rules":"...","config":{},"transactions":[{}]}]}
```

The adapter writes JSON to stdout with `{"results":[...]}`; each result should
include loading acceptance/rejection and reason, and all observed transaction
results, variables, actions, intervention and logs. Run adapters against the
same local configuration and isolated state. For example:

```sh
python3 verification/oracle2/differential.py /tmp/cases.json \
  --reference 'python3 local_reference_adapter.py' \
  --candidate 'python3 local_candidate_adapter.py' \
  --output /tmp/oracle2-report.json
```

Comparison is structural. Only explicitly named volatile JSON fields are
normalized; transaction ID references are currently coarsened to a placeholder,
so adapters should preserve ID association in their own event records. Raw
stdout/stderr, exit codes, normalized results, seed and generator version are
saved in the report. Exit status is 1 for a difference, 2 for harness errors.
Adapter failure / malformed protocol is a protocol mismatch, not a passing case.

## Scope

This harness does not itself link or wrap libmodsecurity and does not claim
official reference results. A protocol-compliant adapter must be independently
validated before formal verification. Count completed, deduplicated cases only
when both sides returned reliable results. It is suitable for local synthetic
fixtures and adapter development; no official compatibility coverage is implied.
