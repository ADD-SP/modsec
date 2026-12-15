# In-memory source-reference evidence (T-866)

## Rust regression scope

`cargo test -p modsec --test memory_source --locked` uses only temporary local
fruit/map files. It checks: originless text still fails relative file-backed
operators; `load_with_source` resolves a relative phrase file; an absolute
phrase path works through a file-backed control; missing resource reports a
`SourceError::RuleAt` at line 2; and source-relative Unicode maps work while
`load_with_source_and_config` accepts an explicit configuration. The phrase
rule is evaluated on a synthetic `GET` request and its intervention/status and
rule ID are asserted. No external path or live request is used.

## Native v3.0.17 measurements (designer participant; not independent Rust verification)

The exact C++ public-API client, fixtures, commands, environment and raw output
from the participating designer are retained in `native-evidence.tar.gz`
(SHA-256 `9837e9c89ef032127714ce94282714ee32d44d86547f7e69cff0f1775251b509`).
Reproduction in the mission image: extract the archive in scratch, enter
`t866-origin-evidence`, then run:

```sh
g++ -std=c++17 -Wall -Wextra -Werror client.cc $(pkg-config --cflags --libs modsecurity) -o client
./run.sh > reproduced.txt 2>&1
```

The client reads the config into memory, calls `RulesSet::load(text[, ref])`
(not `loadFromUri`), then runs three synthetic transactions. Twelve fixed
cases showed that changing only a non-existent reference from `a/memory.conf`
to `b/memory.conf` changes the matched relative `@pmFromFile phrases.txt`
resource from `apple` to `banana` when CWD has no such file. An openable CWD
`phrases.txt` containing `pear` takes precedence over either reference and
originless loading. An absolute phrase path selects `apple` regardless of CWD
and reference. Missing resources reject; diagnostics retain ref, line 3,
column 19 (originless diagnostics use ModSecurity's missing-reference marker).
For matches, native public observation retained rule ID 866101, the `fruit
phrase` message, URI data, and status-418 intervention; nonmatches had no
messages or intervention. Each loaded ruleset used fresh transactions for
`/apple`, `/banana`, and `/pear`.

**Scope/caveats:** this is native participant evidence, not independent
verification or proof of Rust parity. It covers Linux, ordinary single
`@pmFromFile` relative/absolute filenames, readable/missing resources and
synthetic URIs only. It does not establish behavior for Include, wildcard
expansion (#476), directory/bare references, normalization, permissions,
special files, other operators, platforms, or audit/response processing. No
hidden/random cases, external network, instrumentation, real configurations,
or security testing. Source provenance and advisory checks are documented in
the archived report; advisory review was offline and is not a latest-advisory
clearance.
