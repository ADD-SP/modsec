# Host-field provenance (local adapter v2)

The installed CRS snapshot does **not** resolve absent host fields. Its legacy
`tests/regression/requirements.txt` pins `ftw==1.3.0`; that is a dependency
statement, not an installed implementation or a proven go-ftw serialization
contract. `config.ini` supplies log paths only. `CRS_Tests.py` imports `ftw` and
constructs marker traffic through `HttpUA`; those marker headers/version do not
specify defaults for the test transaction. We do not run that harness, Docker,
hooks, upstream services or external traffic. No official source is modified.

`wire_adapter.bind` now archives `field_provenance` even when a known input's
projection is held: presence, YAML tag/kind and original byte span distinguish
absence, explicit null, empty text and nonempty text. After successful binding,
`local_value_origin` distinguishes an exact declared projection from an
explicit local value. These are provenance observations, not new defaults.
Declared headers are ordered public-API pairs, **not** proof of effective HTTP
wire headers, inserted Content-Length, framing, encoding or termination.
`upstream_serialization` remains held for every field. Unsupported source
controls still fail closed; the report does not authorize unsupported inputs.
The backend record/expectation protocol is unchanged.

Run the normal/boundary/fault controls with the existing locked pure-Python
ruamel.yaml 0.18.6 environment:

```sh
PYTHONPATH=verification/crs_offline /path/to/venv/bin/python \
  -m unittest discover -s verification/crs-source-reader -p 'test*.py' -v
```

No new dependency, engine, Rust public API or direct unsafe/FFI change. These
local observations do not meet §2.2 or evaluate official assertions. Complete
upstream response generation, omitted defaults/serialization, log sinks,
marker associations and cross-test persistence remain unresolved. See
`verification/gaps/CRS-HOST-PROVENANCE-2828.md` and the still-open
`CRS-HOST-MATERIALIZATION-001.md`. The pending local-profile #1349 is neither a
prerequisite nor evidence for upstream defaults.
