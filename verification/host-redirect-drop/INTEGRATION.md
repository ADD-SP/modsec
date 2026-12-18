# T2840 integration follow-up

Code/test revision: `6b0e784991e99ad40ef956d3803de1182ca9c1bc`.
Integrated main `dc536386006fdfc4109e6bc54229b15a894605eb`, including
T2839/#1374. Actual conflicts were in redirect evaluation, representation comments
and bilingual docs. Ordinary redirects continue to expand supported transaction,
matched-value and rule metadata and terminate returned text at NUL. Updated
redirects retain T2839's bounded request-only macros and typed UTF-8 errors.
Neither route resolves or contacts destinations.

The merged `expand` flag selects the update path, not whether ordinary
redirects expand. SecRule and SecAction ordinary constructors both select the
ordinary path. Permanent action-update tests now include declared drop, absolute
redirects, and ordinary TX macro redirects overridden by update redirects.

## Separate check results

Inherited Cargo settings, locked dependencies, unchanged official fixtures.
No RUSTFLAGS override, instrumentation or external traffic.

| Command | Configuration/scope | Result |
|---|---|---|
| `cargo test -p modsec --test message_logging redirect_host_outcome --locked` | Warmed affected suite | 10 passed |
| `cargo test -p modsec --test target_update action_update --locked` | Warmed affected suite | 54 passed |
| `cargo build -p modsec --locked` | Clean container, no preheat/shared sccache; checked out exact revision above | pass; artifact 973832fc-3aa7-405a-86fd-2eb47c88a771 |
| `cargo test --workspace --locked` | Integrated revision, complete workspace regressions, including §2.1 | pass; job-0000000000004952; artifact c672eaa0-38df-4c2a-82cd-5a83c678f1de |
| `cargo clippy -p modsec --all-targets --locked -- -D warnings` | All affected crate targets | pass; same job; artifact 4f43ad37-8741-4697-87f4-bcef36700ffe |
| `cargo +nightly fmt --all -- --check` | Workspace | pass; same job; artifact 966f0716-e69e-4f09-b73f-2f0b8a8c1f35 |

The README's native build and fixed-matrix commands now exercise 69 cases,
including 18 ordinary/SecAction declarations paired with pass/allow/redirect
updates. All 69 load and intervention/status/destination projections match the
pristine installed v3.0.17 public API. Raw inputs, commands, source hashes and
outputs: `evidence/integrated-host-results.json` (also artifact
17224a0b-4f02-48ed-8507-8df7bea6c649). Previous original paired evidence remains
valid for unchanged ordinary paths; the matrix also repeats their original rule
text. This does not replace full original transactions or score their assertions.

The initial integrated build found a missing SecAction constructor flag; fixed
before the successful checks above. No test expectations were relaxed.

## Review and Safety response

Review 6407096945 found no bounded blocking issue on the preceding revision;
it is not a verdict on this integration. Safety comment 7834811182 is explicitly
not complete clearance. The indirect detector and GeoDatabase paths must receive
independent current-head reports: safe detector wrappers/bridges and GeoDatabase
lookup, drop, Send/Sync and transaction lookup. No unsafe object, ABI, contract
or dependency changes here. Ordinary macro expansion reads populated GEO values
rather than opening a database. Existing operator combinations can become
loadable when redirects are newly admitted. Author regression success is not a
replacement for the independent safety checks; request routing is through Driver.

Known original redirect message/debug discrepancies remain recorded in README
and Gap records, which remain open. No full parity or self-closure is claimed.
