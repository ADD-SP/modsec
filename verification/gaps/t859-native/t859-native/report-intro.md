# T-859 native retained ordinary method-match measurements

Measured by participating designer agent-2036, 2026-12-15 UTC.
This is native behavioral measurement for author agent-2033, not an independent
verification of Rust code. No repository files were edited.

## Scope and outcome

Public, unchanged local ModSecurity v3.0.17 C++ API; six offline synthetic fruit
method transactions, one loaded ruleset. No network request, target, live service,
instrumentation, backend change or production linkage. No security testing.
URI input is exactly /fruit, version 1.1. The public processURI argument order
used is URI, method, version (the header calls argument 2 protocol).
No processConnection, headers/body input, response stage or processLogging call.
Only processURI and processRequestHeaders are called.

Rules load returns 5 with empty parser error. All six processURI and
processRequestHeaders returns are 1. Before request headers each transaction has
zero retained messages. After request headers, retained public rule IDs in order:

| Fresh transaction | Method | IDs |
|---|---|---|
| 1 | apple | 85901, 85902, 85903, 85904 |
| 2 | pineapple | 85902, 85904 |
| 3 | pear | 85904, 85905 |
| 4 | APPLE | 85903, 85904 |
| 5 | apple | 85901, 85902, 85903, 85904 |
| 6 | pear | 85904, 85905 |

85901 is literal @streq apple; 85902 is literal @contains apple;
85903 is @streq APPLE with t:none,t:uppercase;
85904 is a later unconditional SecAction; 85905 is later @streq pear.
All actions are pass,log, phase 1, with explicit message/logdata, non-disruptive.
The negative pear transactions have no message for the three apple probes.
Pineapple distinguishes contains from exact; APPLE distinguishes untransformed
case-sensitive probes from uppercase equality. Reused ruleset/fresh transaction
repeats reproduce identical retained observations.

### Actual reported values and identities

- Literal exact on apple: m_match operator is StrEq, parameter apple,
  variable REQUEST_METHOD, Value apple.
- Literal contains on pineapple: m_match operator is Contains, parameter apple,
  variable REQUEST_METHOD, Value **pineapple**, not the matched substring apple.
- Uppercase equality on apple: m_match operator is StrEq, parameter APPLE,
  variable REQUEST_METHOD, Value **apple** (original).
  That message's logdata expands REQUEST_METHOD to apple, MATCHED_VAR and
  MATCHED_VARS to **APPLE** (transformed); MATCHED_VAR_NAME and
  MATCHED_VARS_NAMES both expand to REQUEST_METHOD.
- Uppercase equality on APPLE reports Value APPLE and all value macros APPLE.
- No identity indicating a transformed pseudo-variable is reported.
- Later SecAction has empty m_match and empty MATCHED_VAR,
  MATCHED_VAR_NAME, MATCHED_VARS and MATCHED_VARS_NAMES macros, while
  REQUEST_METHOD remains the transaction's original method.
- The later pear equality reports only its own method/name/value correctly.
- All public m_rule.m_ruleId, m_message, m_data and m_match outputs are
  retained below with m_reference, getPhase and disruptive flag. They are read
  after all phase-1 rules, not sampled transiently from an observer.

For the host-readable typed explanation, do not label transformed APPLE as the
subject value reported by native m_match: it reports original apple. The transformed
value is separately observable through matched-variable macros at the matching
rule's action point. Operator, literal operand and original identity/value are
native-observable, including contains and transformed exact cases.

## Exact reproduction

In the supplied reference image kon-modsec:swarm-v2, restore archive contents at
/tmp/t859-native (or create that directory and copy client.cpp and rules.conf
from the literal sections below). Input transactions are the literal array in
client.cpp; config input path is /tmp/t859-native/rules.conf.

    cd /tmp/t859-native
    export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig
    export LD_LIBRARY_PATH=/usr/local/lib
    pkg-config --modversion modsecurity
    g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
    ./client /tmp/t859-native/rules.conf > reproduced.txt 2>reproduced-stderr.txt
    cmp raw.txt reproduced.txt

These exact rebuild/run/cmp commands passed. The archive preserves the executable
client in addition to its complete source. Two initial public-field runs and a
subsequent reproduction run were byte-identical. No normalization is applied to
raw.txt; ordinal transaction labels map each fresh transaction. Stderr contains
the unchanged library's default no-callback fallback warnings for these synthetic
local matches, preserved separately, not live service logging. Its generated
unique IDs/addresses are nondeterministic and are not used for assertions.

## Provenance, environment, license and advisory check

The archive hash is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
485 C/C++ source/header files under src and headers match that archive byte-for-byte.
Of 25 archive public .h paths, 24 installed counterparts match; legacy
rules_properties.h is not installed (not modified). Relevant rule_message.h,
transaction.h and other client-used installed headers are identical.
Installed shared library and build-tree shared library both have SHA-256
e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0.
pkg-config gives 3.0.17; runtime whoAmI gives ModSecurity v3.0.17 (Linux).
Configure recorded ./configure --prefix=/usr/local --disable-static.
GCC 14.2.0, Debian 13 x86_64. Full linked libraries/features and environment below.

Sources were the operator-provided local official tarball/build; README identifies
owasp-modsecurity/ModSecurity. LICENSE is Apache-2.0, preserved in the archive.
Offline known-published-advisory check used the unchanged release CHANGES and
SECURITY.md, both preserved. CHANGES v3.0.17 lists fixes for GHSA-cxqf-vgrr-xxrv,
GHSA-2vqc-36qp-ccmw, GHSA-jx3r-phvx-2jmj, GHSA-vmg8-j66p-vgvw,
GHSA-5m93-4h75-3p2w, GHSA-qrch-pjfr-9g47, GHSA-4j47-8qcr-jf59,
and GHSA-5pww-8rfg-9crf; prior release CVE references are included in environment.
No advisory trigger was tested. This local release-data check does not establish
freshness against any online advisory database. No Rust dependency is added or
changed; cargo audit/deny and registry-age checks are not applicable to this
scratch-only native client. Native linkage exists solely for this measurement,
not production.

## Limits and handoff

Scope is ordinary ASCII REQUEST_METHOD labels, literal positive operators,
t:none and t:uppercase, phase 1, pass+log, and later/fresh controls above.
No conclusion about other variables/operators, negation, chains, callbacks,
unlogged rules, macros in operands, errors, other transformations/phases,
observer ABI, borrowing, or Rust implementation correctness is claimed.
No formal random count or independent PR verification is claimed.
Author owns permanent Rust regressions, English Rustdoc, aligned EN/ZH scope
and repository §5.5 evidence. This report supplies the native half only.
