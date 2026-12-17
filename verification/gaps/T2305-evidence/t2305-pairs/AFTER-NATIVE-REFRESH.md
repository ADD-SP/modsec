# Fresh native endpoint confirmation after production Rust AFTER

This is a supplemental execution, not part of agent-5449's earlier measurements. It resolves the specific missing fresh-native execution noted in the PR review.

## Provenance and method

- Production Rust source endpoint associated with this paired fixture set: `310a2d8089064cf3ad6893f50b26690f8c23d183` (see `after/endpoint.txt`). This native-only supplemental step did not rebuild or modify Rust.
- Same shared on-disk rule fixtures and transaction input used by the retained Rust runs: `fixtures/*.conf` and `fixtures/cases.tsv`. Hashes are recorded in `after-native-refresh/fixtures.sha256`.
- Native endpoint: installed unmodified ModSecurity v3.0.17. `pkg-config --modversion modsecurity` returned `3.0.17`; installed library SHA-256 is in `after-native-refresh/library.sha256`. Source is `native.cpp`; it creates transactions, loads each physical rule file, calls public `processURI(uri, "GET", "1.1")`, and writes ordered public rule-message snapshots.
- Compile command: `g++ -std=c++17 -O2 verification/gaps/T2305-evidence/t2305-pairs/native.cpp -o /tmp/t2305-native $(pkg-config --cflags --libs modsecurity)`.
- Run command, for each fixture basename `N`: `/tmp/t2305-native verification/gaps/T2305-evidence/t2305-pairs/fixtures/N.conf verification/gaps/T2305-evidence/t2305-pairs/fixtures/cases.tsv > verification/gaps/T2305-evidence/t2305-pairs/after-native-refresh/N.native.tsv 2> verification/gaps/T2305-evidence/t2305-pairs/after-native-refresh/N.native.stderr`.
- All five source rule files were executed afresh by that binary. Raw ordered stdout TSV and stderr are retained under `after-native-refresh/`. The data was not copied from the earlier native records. `native-command.txt`, binary hash, endpoint, version, fixture hashes and library hash are retained alongside.

## Result

Fresh native outputs for `bare`, `case-reduction`, `msg-miss`, `quoted`, and `tag-control` are byte-identical to the earlier native reference TSVs. Their individual SHA-256 values and equality checks are recorded in this report's reproducible comparison below; complete stdout is retained in the raw files. This confirms the native endpoint against the shared physical inputs contemporaneously with the exact-production Rust AFTER records. The existing normalized comparison and assertions remain in `after/normalized.json`, `after/comparison.json`, and `after/assertions.txt`; no new semantic scope is claimed. In particular, the ByTag control remains its distinct behavior and is not claimed as fixed.

Reproduce equality check:

```sh
python3 - <<'PY'
from pathlib import Path
import hashlib
root=Path('verification/gaps/T2305-evidence/t2305-pairs')
for fresh in sorted((root/'after-native-refresh').glob('*.native.tsv')):
    old=root/'after'/fresh.name
    print(fresh.name, fresh.read_bytes()==old.read_bytes(), hashlib.sha256(fresh.read_bytes()).hexdigest())
PY
```

This is finite synthetic fruit-label conformance evidence only. It does not assert historical fixture inode continuity, unspecified historical fixture bytes, or broad compatibility.
