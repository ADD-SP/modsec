# T-907 native RESOURCE measurement (design evidence only)

This is the self-contained synthetic native reproduction cited by the original T-907 measurement. It measures the unmodified ModSecurity v3.0.17 public API only; it is **not** a Rust-vs-native comparison, and it does not claim this component implements SecLang integration.

## Reproduce

In the supplied `kon-modsec:swarm-v2` environment, with the Appendix A source archive at `/opt/modsecurity-v3.0.17.tar.gz` and installed `pkg-config modsecurity` headers/library, copy this directory's files to `/tmp/resource-measure/` (preserving filenames), then run:

```sh
cd /tmp/resource-measure
bash reproduce.sh
```

`reproduce.sh` compiles `client.cc` with `g++ -std=c++17 -Wall -Wextra` and `pkg-config --cflags --libs modsecurity`, executes only synthetic URIs via `processURI(..., "GET", "1.1")` and `processRequestHeaders()`, and runs `assertions.py`. Each URI is a fresh transaction. No network requests, request body, response processing, source modification, or instrumentation are involved. Raw stdout/stderr are retained as the `*.out` files. `environment.txt` records the measured runtime/library/source identifiers and one corrected environment-inspection mistake; the tar archive SHA matched `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

## Measured public results

- `initcol:resource=apple` and `setvar:resource.fruit=apple` execute. Dot member selectors (`RESOURCE:fruit`, `RESOURCE.fruit`) and macro spellings `%{RESOURCE:fruit}`, `%{RESOURCE.fruit}`, `%{resource.fruit}` yield the same value. Initial missing member reads empty; `&RESOURCE:fruit` is zero.
- For `/read /write /read /pear /overwrite /read /unset /read /write`, macro values are, in order: `empty, apple, apple, empty, plum, plum, empty, empty, apple`. Overwrite replaces apple with plum; unset removes the member. Selector matches identify apple (9101/9102), plum (9103), absent member (9104); whole `RESOURCE` accepts but its apple match (9105) does not occur.
- State remains visible across transactions in the same engine and configured scope; another RulesSet on that engine sees the apple key; missing binding, another literal key, another `SecWebAppId`, and a fresh engine do not read the bound apple value. These are measured in-memory/configuration scope observations, not a disk persistence claim.
- **Explicit empty key versus omitted binding:** `initcol:resource=` is rejected during load (`LOAD=-1`, `unexpected Id`). This is distinct from omitting `initcol`: `unbound.conf` loads successfully, and missing RESOURCE reads empty; writes/overwrite/unset work in its empty-key scope and persist to subsequent transactions there. It is not a runtime error in this measured configuration. A later `initcol:resource=pear` rebind selects pear scope without changing apple scope.
- `initcol:RESOURCE=apple`, unknown `initcol:orchard=apple`, and `initcol:resource` are rejected. Colon write `setvar:resource:fruit=apple` is accepted but does not create a readable fruit member; mere load acceptance is not support.

Exact rules, client, assertions, environment notes, raw outcomes, and source-record checks are included. Local source review covered relevant initcol/setvar/resource/parser files. Apache-2.0 license was checked locally and no Rust dependencies are involved; a local published CHANGES keyword review is included, but no online advisory lookup was made and this is not comprehensive security clearance.

## Limits and paired gap

This finite native result is not independent verification, does not establish behavior in other builds/backends, and does not prove compatibility of the Rust component. It does not cover expiry, dynamic member names, concurrency, restart/disk persistence, complete logs/audit behavior, or whole-set iteration. The Rust API is still not connected to `initcol`, RESOURCE selectors, macros, compiler, evaluator, or transaction execution. Accordingly, this does **not** close the integration gap: paired §5.5 comparison against the Rust implementation and permanent Rust public regression coverage remain future work. In particular, component-level `ResourceCollection::bind("")` validation must not be conflated with native omitted binding's persistent empty-key scope.
