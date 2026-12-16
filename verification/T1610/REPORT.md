# T-1610 native ordinary Plum measurement

Scope: participating Designer, native measurement only. No independent Rust verification or implementation. Source input is the successful ordinary six-line Plum example in public PR #829 comment 7760232518. Only its LF and CRLF siblings were executed, each with a terminal newline. No other operand spelling, whitespace variant, or unavailable input was reconstructed. No repository edits, native source edits, instrumentation, external traffic, or intervention API calls.

## Reproduction

On the Appendix-A image with unchanged installed public v3.0.17, extract this archive so its directory is `/tmp/plum1610`, then:

```
bash /tmp/plum1610/run.sh
cd /tmp/plum1610 && python3 check.py
```

`fixtures.py` reproduces exact config bytes in `fixtures/lf.conf` and `fixtures/crlf.conf`. Their complete hex, byte lengths, SHA-256, and Include root bytes are in `fixture-bytes.txt`. Root Includes use absolute `/tmp/plum1610/fixtures/{lf,crlf}.conf`; the native invocation uses relative `fixtures/<ending>[-root].conf` from `/tmp/plum1610`. `memory` reads those bytes in binary mode and calls `RulesSet::load(bytes, path)` with that path as label. `file` calls `loadFromUri(path)`. The `-root` variants load the corresponding ordinary Include root. Both modes use identical physical child bytes.

`native.cpp` compiles with g++ C++17, `-Wall -Wextra -Werror`, pkg-config modsecurity flags. `raw/build.*` record successful compilation separately. `raw/status.txt` records all eight exit=0 runs. Raw stdout preserves config hex, load result, exact public retained configuration bytes, phase integer results, and ordered public `tx.m_rulesMessages` rule ID/message/data hex; raw stderr preserves the library's existing default pass/log messages (no server callback installed).

## Measured actuals

All four modes agree. All eight loads return 3 (three rules), with empty parser error. Each load runs two fresh GET transactions, URI `/orchard/plum`, version `1.1`, no headers/body; `processURI` arguments are URI, method, version. Both phase returns are 1.

| Physical config | Public retained label hex | Ordered message IDs per fresh transaction |
| --- | --- | --- |
| LF | `506c756d` | `[82930,82931]` |
| CRLF | `506c756d0d` | `[82930]` |

82930 has text `method-known`. LF's 82931 has text `exact-Plum` and data `label=Plum` (`6c6162656c3d506c756d`). 82932 (`fruit-miss`) is absent throughout. Native default text-log IDs match the public message order. No normalization is applied to raw logs; their generated timestamps/transaction IDs are nondeterministic. The result establishes actual retained CR and changed ordinary positive exact-marker behavior, not just load acceptance.

`check.py` passed all eight loads and sixteen fresh transactions. An initial ad-hoc checker incorrectly assumed stderr would be empty; native default pass/log output made that assertion fail. No engine failure: it was corrected to verify the default log's ordered IDs and rerun successfully, without rerunning valid engine observations.

## Environment, source, license/advisory review, limits

`environment.txt` records compiler, Python, system, pkg-config version/flags, runtime `whoAmI`, shared library resolution and hashes. Appendix-A source tar SHA-256 is the required `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Installed and source-build library hashes match (`e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`). The native source LICENSE is Apache-2.0; existing release CHANGES advisory references were checked and recorded, without investigating their cases or claiming exhaustive advisory clearance. No new dependency or production native linkage is introduced.

Not measured: Rust before/after (author responsibility), no-terminal-newline inputs, other labels, positive contains/logdata controls, diagnostics, later transaction phases, audit sinks, persistence, or any unlisted configuration. These results must not be expanded into full compatibility or safety claims. Build, native runs and checker passed independently; Cargo tests/build, Clippy, rustfmt, coverage and Miri were not run or claimed.
