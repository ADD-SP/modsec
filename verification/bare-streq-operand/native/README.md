# T-1192 native-only observed evidence (2026-12-15)

Participating designer measurement, not independent verification, not Rust evidence.
Task mounted checkout: 08e3bb37b31a7fc32ebad4da37bf2672d9993cac.
No repository edits. Native library and sources were not modified or instrumented.
Only local synthetic ordinary pass/log fruit-label fixtures; no network, live
requests, security testing or production use.

## Reproduce
Use the prescribed kon-modsec:swarm-v2 environment with the existing /usr/local
v3.0.17 library and /opt/modsecurity-3.0.17 source/build.
Extract this artifact to any scratch directory, then:
    export LD_LIBRARY_PATH=/usr/local/lib
    export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig
    cd t1192
    ./run.sh

run.sh compiles native.cpp with g++ -std=c++17 -Wall -Wextra -Werror and
pkg-config --cflags --libs modsecurity. It then executes all five exact fixture
files via three public API loading paths:
- text: RulesSet::load(bytes.c_str())
- file: RulesSet::loadFromUri(relative_fixture_path.c_str())
- labeled: RulesSet::load(bytes.c_str(), "fruit-label.conf")

All fixtures contain SecRuleEngine On and exactly one SecRule, LF line endings
including final newline. There are no includes, remote resources or extra config.
The source paths and complete bytes are preserved under fixtures/.
The original checkout verification/bare-streq-operand/rules.conf uses deny;
that fixture was deliberately NOT executed because the assigned scope allows
only ordinary pass/log. Here only the quoted operator delimiters differ between
the two complete fixtures. Both use:
    id:71003,phase:1,pass,log,msg:'fruit label',logdata:'apple'
Native C++ processURI receives URI "/fruit", method POST or GET, version
"HTTP/1.1", in that order (the installed header's parameter name is misleading).
No network requests are emitted; these are local API calls only.

## Actual observed results
15 complete loader invocations, 18 synthetic transactions on the accepted cases.
Both complete declarations (unquoted @streq POST and quoted "@streq POST"):
- load returns 1, empty parser error, on each of text/file/labeled paths.
- One ruleset is reused for fresh POST / GET / POST transactions.
- Each processURI and processRequestHeaders returns 1.
- POST retains one public tx.m_rulesMessages entry:
  m_rule.m_ruleId=71003, m_message="fruit label", m_data="apple".
- Fresh GET retains zero messages; the following fresh POST retains one again.
- All transactions intervention=false, status=0, disruptive=false.

All three incomplete shapes reject (load=-1) on every source path:
- @streq POST with no action list: "Rules must have an ID", line 2.
- @streq immediately followed by quoted actions but no comparison operand:
  "Rules must have an ID", line 2. Native also prints a trailing fragment
  label',logdata:'apple' to stdout; preserved unmodified in outcomes.raw.
- @streq alone: syntax error, unexpected end of file, line 2 column 30.
Only error source reference changes with source path (missing reference,
fixture path, or fruit-label.conf). No transaction runs after a rejected load.

## Evidence and environment
outcomes.raw is unnormalized stdout; outcomes.stderr is empty.
native.cpp and executable native are both included.
inputs.sha256 binds client, runner and exact rule bytes.
environment.txt records OS/compiler/environment, archive checksum and components.
linked-libraries.txt records actual runtime resolution; native-library.sha256
records matching installed and build-tree library checksums.
native-config.log records the original configure/build environment:
./configure --prefix=/usr/local --disable-static.
Runtime whoAmI is "ModSecurity v3.0.17 (Linux)" and pkg-config reports 3.0.17.
458 shipped src .cc/.h/.ll/.yy files match supplied release archive byte-for-byte;
source-comparison.txt records the result. The release archive SHA-256 matches
the mission value f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
license.txt is an Apache-2.0 license excerpt; upstream-SECURITY.md and
advisory-review.txt record an offline review of published bundled release notes
and policy. No new third-party dependency was introduced. No claim of complete
current advisory clearance is made; no network advisory lookup was performed.

## Scope and limitations
This establishes native admission AND retained public rule-message effect for
these exact fixtures, not merely an intervention status comparison.
It does not establish Rust parity; the author must run equivalent bytes in Rust.
It does not independently verify the PR, broaden operator grammar support,
cover other whitespace/quoting/target combinations, audit logs, other phases,
or engine completeness. No normalizations were applied.
Rust build/tests/Clippy/formatting were not run (native-only assignment).
The native client compile and all 15 loader invocations succeeded as commands;
nine loader results intentionally reject incomplete controls.
