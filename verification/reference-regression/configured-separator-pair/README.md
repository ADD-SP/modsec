# Ordinary configured-separator public API paired evidence

Participating design evidence for T-721 / PR #418, **not independent review**.
Rust checkout: 0d8928358ce35e83e1976ba2e90f4140a7656a09.
Reference: installed native ModSecurity v3.0.17, unmodified public API.
No instrumentation, original corpus, network transactions, or security testing.
Only ordinary synthetic labels in locally constructed transactions.

## Reproduce and retain

Retain this directory under verification/reference-regression/configured-separator-pair/
(excluding target/ and native binary), retaining fixture bytes, both probe sources,
Cargo.lock, reproduce.sh, raw stdout/stderr, environment and this report. Path dependency
is parameterized at runtime: `MODSEC_REPO=/path/to/modsec ./reproduce.sh`.
Pin checkout to the SHA above for the recorded result. The supplied lockfile is the
standalone probe lockfile derived from the repository lockfile. No new production
or workspace package is needed. Both probes consume the SAME .rules file for each
configuration. `./reproduce.sh` was executed successfully after initial build.

Observed initial commands:
- `c++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native`
- Initial `cargo build --offline` failed: json-event-parser absent from local index.
  This is an environment/setup failure, not a Rust engine outcome. No results counted.
- Copied `/workspace/Cargo.lock` to probe; `cargo build` fetched missing locked crates.
- `./reproduce.sh` rebuilds with `cargo build --locked`, then invokes each probe
  with default.rules and colon.rules, saving individual stdout and stderr files.

## Inputs and observations (all eight paired transactions)

All requests POST /labels, HTTP/1.1, Host labels.invalid, URLENCODED Content-Type,
correct Content-Length. In body cases payload is only in body. In query cases
identical payload bytes follow '?' and body is empty. Real request-header phase
precedes append/body phase in native; Rust processes real headers then body.
No caller-supplied parsed arguments, no direct parse_form calls.
Each configuration loads six ordinary phase-2 `pass,log,msg` rules.
Native `load=6`, Rust `load=accepted`. Six rule labels/IDs in fixture give exact
assignment predicates. Message order is retained below and in raw output.

| Config | Location | Payload | Native and Rust labels (ordered) |
|---|---|---|---|
| default | body | fruit=pear:color=green | fruit_whole_pear |
| default | query | fruit=pear:color=green | fruit_whole_pear |
| default | body | fruit=plum:color=blue | fruit_whole_plum |
| default | query | fruit=plum:color=blue | fruit_whole_plum |
| colon | body | fruit=pear:color=green | fruit_pear, color_green |
| colon | query | fruit=pear:color=green | fruit_pear, color_green |
| colon | body | fruit=plum:color=blue | fruit_plum, color_blue |
| colon | query | fruit=plum:color=blue | fruit_plum, color_blue |

Thus default matches fruit's whole unsplit value; explicit ':' matches split fruit
and color values in both locations. The plum/blue input is a nonmatching control
for pear/green and vice versa. Exact whole-value rules additionally discriminate
configured/default parsing rather than interpreting a phase integer as a match.
Native conn/setup/header/append/body integer returns were all 1; intervention false,
status 0. Rust both phase outcomes Continue. Matching is established by actual
m_rulesMessages.m_message via modsecurity/rule_message.h (and Rust messages()),
not native phase returns. Native stderr preserves public default logging including
matched variable/value and rule ID. No normalization is applied to raw files.

## Scope and limits / section 5.5

No discrepancy observed in this eight-case matrix at the stated Rust SHA.
This is supporting design evidence, not comprehensive compatibility certification,
independent review, independent post-merge verification, or random test credit.
Covered only default vs ':' ordinary automatic form ingestion and same-byte query,
phase 2, exact label assignments, pass/log messages and no intervention. Does not
cover other separators, malformed bytes, alternate processors, response phases,
audit sinks, persistent state or all public observables. These remain untested,
not passing claims. The comparison preserves matching assignment predicates;
it does not introspect internal parser representations.

Environment, native library hash/loader resolution and source provenance are in
separate retained files. 926 C/C++/lexer/parser files in the installed source tree
matched the official tarball byte-for-byte. This is evidence about source state;
it does not independently prove binary reproducible-build identity. Native runtime
reports v3.0.17; archive SHA matches Appendix A. Native binary itself is excluded
from this portable source artifact and is rebuilt using the recorded command.
