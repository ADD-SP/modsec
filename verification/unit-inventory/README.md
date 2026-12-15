# ModSecurity 3.0.17 operator and transformation unit fixtures

This directory records the immutable upstream fixture inventory used by the
reference-side unit adapter. The authoritative originals are under
`test/test-cases/secrules-language-tests/{operators,transformations}` in the
pinned ModSecurity v3.0.17 source distribution (archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). Do not
edit, filter, or normalize those source fixtures. `cases.jsonl` is a lossless
JSON-value extraction for convenient case-level inventory; `sources.json`
remains the legacy consumer format. Additional `discovery.json` records
per-root/file/case identity, hashes, relative paths, zero-based ordinals,
original JSON values/types and categorized read/parse/shape failures. Malformed
bytes are base64 retained. A bad file or case does not discard siblings. Root
enumeration errors and unresolved case denominators differ from an empty array.
`source_revision` is explicit metadata and is null if not supplied. This does
not claim complete upstream coverage. Regenerate from the unmodified source:

```sh
python3 verification/unit-inventory/extract.py \
  /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests \
  --output verification/unit-inventory --source-revision v3.0.17-archive-sha256:f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50
```

Each case retains its original fields, including `input`, `param`, `name`,
`type`, `ret`, and `output` where present; source path and ordinal are added as
inventory metadata, not injected into the upstream expectation. Operators and
transformations are separate categories. The extraction intentionally does not
claim that a Rust implementation has run these cases: replay requires approved
public/component interfaces. Upstream currently has 29 operator fixtures
(3,955 cases) and 35 transformation fixtures (381 cases), 4,336 total.
