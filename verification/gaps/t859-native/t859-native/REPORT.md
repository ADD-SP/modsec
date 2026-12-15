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


## rules.conf

```apache
SecRuleEngine On
SecAuditEngine Off
SecDebugLogLevel 0
SecRule REQUEST_METHOD "@streq apple" "id:85901,phase:1,pass,log,t:none,msg:'literal exact',logdata:'method=%{REQUEST_METHOD};name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR};names=%{MATCHED_VARS_NAMES};values=%{MATCHED_VARS}'"
SecRule REQUEST_METHOD "@contains apple" "id:85902,phase:1,pass,log,t:none,msg:'literal contains',logdata:'method=%{REQUEST_METHOD};name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR};names=%{MATCHED_VARS_NAMES};values=%{MATCHED_VARS}'"
SecRule REQUEST_METHOD "@streq APPLE" "id:85903,phase:1,pass,log,t:none,t:uppercase,msg:'uppercase exact',logdata:'method=%{REQUEST_METHOD};name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR};names=%{MATCHED_VARS_NAMES};values=%{MATCHED_VARS}'"
SecAction "id:85904,phase:1,pass,log,msg:'later macros',logdata:'method=%{REQUEST_METHOD};name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR};names=%{MATCHED_VARS_NAMES};values=%{MATCHED_VARS}'"
SecRule REQUEST_METHOD "@streq pear" "id:85905,phase:1,pass,log,t:none,msg:'later pear',logdata:'method=%{REQUEST_METHOD};name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR};names=%{MATCHED_VARS_NAMES};values=%{MATCHED_VARS}'"
```


## client.cpp

```cpp
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iomanip>
#include <iostream>
#include <string>

void dump(const modsecurity::Transaction &tx, const char *point) {
    std::cout << "point=" << point << " retained=" << tx.m_rulesMessages.size() << "\n";
    for (const auto &rm : tx.m_rulesMessages) {
        std::cout << "id=" << rm.m_rule.m_ruleId << " phase=" << rm.getPhase()
                  << " disruptive=" << rm.m_isDisruptive
                  << " match=" << std::quoted(rm.m_match)
                  << " message=" << std::quoted(rm.m_message)
                  << " data=" << std::quoted(rm.m_data)
                  << " reference=" << std::quoted(rm.m_reference) << "\n";
    }
}
int main(int argc, char **argv) {
    if (argc != 2) { std::cerr << "usage: client RULES\n"; return 2; }
    modsecurity::ModSecurity ms;
    std::cout << "runtime=" << ms.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "loaded=" << loaded << " parser_error=" << std::quoted(rules.m_parserError.str()) << "\n";
    if (loaded < 0) return 1;
    unsigned ordinal = 0;
    for (const char *method : {"apple", "pineapple", "pear", "APPLE", "apple", "pear"}) {
        modsecurity::Transaction tx(&ms, &rules, nullptr);
        std::cout << "transaction=" << ++ordinal << " uri=/fruit method=" << std::quoted(method) << " version=1.1\n";
        // Public API's second argument is the method (despite its header parameter name).
        int uri = tx.processURI("/fruit", method, "1.1");
        std::cout << "processURI=" << uri << "\n";
        dump(tx, "before_request_headers");
        int headers = tx.processRequestHeaders();
        std::cout << "processRequestHeaders=" << headers << "\n";
        dump(tx, "after_request_headers");
    }
}
```


## raw.txt

```text
runtime=ModSecurity v3.0.17 (Linux)
loaded=5 parser_error=""
transaction=1 uri=/fruit method="apple" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=4
id=85901 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' )" message="literal exact" data="method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple" reference="v0,5"
id=85902 phase=1 disruptive=0 match="Matched \"Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' )" message="literal contains" data="method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple" reference="o0,5v0,5"
id=85903 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `apple' )" message="uppercase exact" data="method=apple;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE" reference="v0,5t:uppercase"
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=apple;name=;value=;names=;values=" reference=""
transaction=2 uri=/fruit method="pineapple" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=2
id=85902 phase=1 disruptive=0 match="Matched \"Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `pineapple' )" message="literal contains" data="method=pineapple;name=REQUEST_METHOD;value=pineapple;names=REQUEST_METHOD;values=pineapple" reference="o4,5v0,9"
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=pineapple;name=;value=;names=;values=" reference=""
transaction=3 uri=/fruit method="pear" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=2
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=pear;name=;value=;names=;values=" reference=""
id=85905 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `pear' against variable `REQUEST_METHOD' (Value: `pear' )" message="later pear" data="method=pear;name=REQUEST_METHOD;value=pear;names=REQUEST_METHOD;values=pear" reference="v0,4"
transaction=4 uri=/fruit method="APPLE" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=2
id=85903 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `APPLE' )" message="uppercase exact" data="method=APPLE;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE" reference="v0,5t:uppercase"
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=APPLE;name=;value=;names=;values=" reference=""
transaction=5 uri=/fruit method="apple" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=4
id=85901 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' )" message="literal exact" data="method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple" reference="v0,5"
id=85902 phase=1 disruptive=0 match="Matched \"Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' )" message="literal contains" data="method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple" reference="o0,5v0,5"
id=85903 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `apple' )" message="uppercase exact" data="method=apple;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE" reference="v0,5t:uppercase"
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=apple;name=;value=;names=;values=" reference=""
transaction=6 uri=/fruit method="pear" version=1.1
processURI=1
point=before_request_headers retained=0
processRequestHeaders=1
point=after_request_headers retained=2
id=85904 phase=1 disruptive=0 match="" message="later macros" data="method=pear;name=;value=;names=;values=" reference=""
id=85905 phase=1 disruptive=0 match="Matched \"Operator `StrEq' with parameter `pear' against variable `REQUEST_METHOD' (Value: `pear' )" message="later pear" data="method=pear;name=REQUEST_METHOD;value=pear;names=REQUEST_METHOD;values=pear" reference="v0,4"
```


## environment.txt

```text
Tue Dec 15 11:30:27 UTC 2026
Linux d6e7aca1120b 6.8.0-151-generic #151-Ubuntu SMP PREEMPT_DYNAMIC Wed Nov 11 01:28:36 UTC 2026 x86_64 GNU/Linux
PRETTY_NAME="Debian GNU/Linux 13 (trixie)"
NAME="Debian GNU/Linux"
VERSION_ID="13"
VERSION="13 (trixie)"
VERSION_CODENAME=trixie
DEBIAN_VERSION_FULL=13.8
ID=debian
HOME_URL="https://www.debian.org/"
SUPPORT_URL="https://www.debian.org/support"
BUG_REPORT_URL="https://bugs.debian.org/"
g++ (Debian 14.2.0-19) 14.2.0
3.0.17
-I/usr/local/include -lmodsecurity 
	linux-vdso.so.1 (0x00007ffef70f4000)
	libmodsecurity.so.3 => /usr/local/lib/libmodsecurity.so.3 (0x00007274bab66000)
	libstdc++.so.6 => /lib/x86_64-linux-gnu/libstdc++.so.6 (0x00007274ba8fc000)
	libgcc_s.so.1 => /lib/x86_64-linux-gnu/libgcc_s.so.1 (0x00007274ba8cf000)
	libc.so.6 => /lib/x86_64-linux-gnu/libc.so.6 (0x00007274ba6db000)
	libcurl.so.4 => /lib/x86_64-linux-gnu/libcurl.so.4 (0x00007274ba5e9000)
	libGeoIP.so.1 => /lib/x86_64-linux-gnu/libGeoIP.so.1 (0x00007274ba5ab000)
	libxml2.so.2 => /lib/x86_64-linux-gnu/libxml2.so.2 (0x00007274ba3f3000)
	liblua5.4.so.0 => /lib/x86_64-linux-gnu/liblua5.4.so.0 (0x00007274ba3af000)
	libpcre2-8.so.0 => /lib/x86_64-linux-gnu/libpcre2-8.so.0 (0x00007274ba300000)
	libmaxminddb.so.0 => /lib/x86_64-linux-gnu/libmaxminddb.so.0 (0x00007274ba2f9000)
	libfuzzy.so.2 => /lib/x86_64-linux-gnu/libfuzzy.so.2 (0x00007274ba2f0000)
	libyajl.so.2 => /lib/x86_64-linux-gnu/libyajl.so.2 (0x00007274ba2e4000)
	/lib64/ld-linux-x86-64.so.2 (0x00007274bade7000)
	libm.so.6 => /lib/x86_64-linux-gnu/libm.so.6 (0x00007274ba1f4000)
	libnghttp3.so.9 => /lib/x86_64-linux-gnu/libnghttp3.so.9 (0x00007274ba1ca000)
	libnghttp2.so.14 => /lib/x86_64-linux-gnu/libnghttp2.so.14 (0x00007274ba198000)
	libidn2.so.0 => /lib/x86_64-linux-gnu/libidn2.so.0 (0x00007274ba163000)
	librtmp.so.1 => /lib/x86_64-linux-gnu/librtmp.so.1 (0x00007274ba145000)
	libssh2.so.1 => /lib/x86_64-linux-gnu/libssh2.so.1 (0x00007274ba0fc000)
	libpsl.so.5 => /lib/x86_64-linux-gnu/libpsl.so.5 (0x00007274ba0e8000)
	libssl.so.3 => /lib/x86_64-linux-gnu/libssl.so.3 (0x00007274b9fd8000)
	libcrypto.so.3 => /lib/x86_64-linux-gnu/libcrypto.so.3 (0x00007274b999a000)
	libgssapi_krb5.so.2 => /lib/x86_64-linux-gnu/libgssapi_krb5.so.2 (0x00007274b9942000)
	libldap.so.2 => /lib/x86_64-linux-gnu/libldap.so.2 (0x00007274b98de000)
	liblber.so.2 => /lib/x86_64-linux-gnu/liblber.so.2 (0x00007274b98cd000)
	libzstd.so.1 => /lib/x86_64-linux-gnu/libzstd.so.1 (0x00007274b9803000)
	libbrotlidec.so.1 => /lib/x86_64-linux-gnu/libbrotlidec.so.1 (0x00007274b97f5000)
	libz.so.1 => /lib/x86_64-linux-gnu/libz.so.1 (0x00007274b97d5000)
	liblzma.so.5 => /lib/x86_64-linux-gnu/liblzma.so.5 (0x00007274b97a2000)
	libunistring.so.5 => /lib/x86_64-linux-gnu/libunistring.so.5 (0x00007274b95ba000)
	libgnutls.so.30 => /lib/x86_64-linux-gnu/libgnutls.so.30 (0x00007274b9391000)
	libhogweed.so.6 => /lib/x86_64-linux-gnu/libhogweed.so.6 (0x00007274b9346000)
	libnettle.so.8 => /lib/x86_64-linux-gnu/libnettle.so.8 (0x00007274b92f0000)
	libgmp.so.10 => /lib/x86_64-linux-gnu/libgmp.so.10 (0x00007274b9264000)
	libkrb5.so.3 => /lib/x86_64-linux-gnu/libkrb5.so.3 (0x00007274b918c000)
	libk5crypto.so.3 => /lib/x86_64-linux-gnu/libk5crypto.so.3 (0x00007274b915e000)
	libcom_err.so.2 => /lib/x86_64-linux-gnu/libcom_err.so.2 (0x00007274b9158000)
	libkrb5support.so.0 => /lib/x86_64-linux-gnu/libkrb5support.so.0 (0x00007274b914a000)
	libsasl2.so.2 => /lib/x86_64-linux-gnu/libsasl2.so.2 (0x00007274b912c000)
	libbrotlicommon.so.1 => /lib/x86_64-linux-gnu/libbrotlicommon.so.1 (0x00007274b9109000)
	libp11-kit.so.0 => /lib/x86_64-linux-gnu/libp11-kit.so.0 (0x00007274b8f68000)
	libtasn1.so.6 => /lib/x86_64-linux-gnu/libtasn1.so.6 (0x00007274b8f52000)
	libkeyutils.so.1 => /lib/x86_64-linux-gnu/libkeyutils.so.1 (0x00007274b8f4b000)
	libresolv.so.2 => /lib/x86_64-linux-gnu/libresolv.so.2 (0x00007274b8f38000)
	libffi.so.8 => /lib/x86_64-linux-gnu/libffi.so.8 (0x00007274b8f2b000)
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz
e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0  /usr/local/lib/libmodsecurity.so.3
e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0  /usr/local/lib/libmodsecurity.so.3.0.17
LD_LIBRARY_PATH=/usr/local/lib
PKG_CONFIG_PATH=/usr/local/lib/pkgconfig
CHANGES
LICENSE
SECURITY.md
modsecurity.conf-recommended
modsecurity.pc
modsecurity.pc.in
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
32:    [PR from private repo - @airween; fixed CVE-2026-52761]
34:    [PR from private repo - @sondt99, @dungNHVhust, @hnakamura, @airween; fixed CVE-2026-52747]
48:    [PR from private repo - @fumfel, @airween; fixed CVE-2026-42268]
50:    [PR from private repo - @EsadCetiner, @fumfel, @airween; fixed CVE-2026-30923]
142:    [PR from private repo - @theseion,@airween; fixed CVE-2025-27110]
161:  - Fix modsecurity-regression-test-secremoterules.txt URL in example
181:  - Adjust reference to modsecurity::utils::string::VALID_HEX
215:  - Do not assume ModSecurityIntervention argument to
256:  - Add support to build libModSecurity v3 on Windows
264:  - Deleted redundant code in 'ModSecurity::serverLog(...)'.
290:  - Set the minimum security protocol version for SecRemoteRules
291:    [Issue security/code-scanning/2 - @airween]
378:  - Adjust parser activation rules in modsecurity.conf-recommended
396:  - Add SecArgumentsLimit, 200007 to modsecurity.conf-recommended
426:  - Add SecRequestBodyJsonDepthLimit to modsecurity.conf-recommended
482:  - modsecurity.pc.in: add Libs.private
490: - Fix: ModSecurity 3.x inspectFile operator does not pass
530:   security numbers.
572: - Regression: Sets MODSECURITY env var during the tests execution
582: - Correct the usage of modsecurity::Phases::NUMBER_OF_PHASES
698: - Use rvalue reference in ModSecurity::serverLog
720: - Fix memory leak in modsecurity::utils::expandEnv()
CONFIGURE:
  $ ./configure --prefix=/usr/local --disable-static
FEATURES:
#define MSC_WITH_CURL 1
SOURCE ORIGIN:
8:![Quality Assurance](https://github.com/owasp-modsecurity/ModSecurity/workflows/Quality%20Assurance/badge.svg)
28:[here](https://github.com/owasp-modsecurity/ModSecurity/tree/v2/master).
44:The 'ModSecurity' branch no longer contains the traditional module logic (for Nginx, Apache, and IIS) that has traditionally been packaged all together. Instead, this branch only contains the library portion (libmodsecurity) for this project. This library is consumed by what we have termed 'Connectors' these connectors will interface with your webserver and provide the library with a common format that it understands. Each of these connectors is maintained as a separate GitHub project. For instance, the Nginx connector is supplied by the ModSecurity-nginx project (https://github.com/owasp-modsecurity/ModSecurity-nginx).
66:git clone https://github.com/owasp-modsecurity/ModSecurity ModSecurity
BUILT LIBRARY:
e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0  /opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17
OPTIONAL BUILD COMPONENTS:
CURL_DISPLAY='-lcurl , -I/usr/include/x86_64-linux-gnu -isystem /usr/include/mit-krb5 -I/usr/include/p11-kit-1 '
CURL_FOUND='1'
CURL_VERSION='8.14.1'
GEOIP_DISPLAY='-lGeoIP , -I/usr/include/ '
GEOIP_FOUND='1'
GEOIP_VERSION='1.6.12'
LMDB_DISPLAY=''
LMDB_FOUND='2'
LMDB_VERSION='0.9.31'
LUA_DISPLAY='-llua5.4  , -DWITH_LUA_5_4 -DWITH_LUA -I/usr/include/lua5.4 '
LUA_FOUND='1'
LUA_VERSION='5.4.7'
MAXMIND_DISPLAY='-lmaxminddb , -I/usr/include/x86_64-linux-gnu '
MAXMIND_FOUND='1'
MAXMIND_VERSION='1.12.2'
PCRE2_DISPLAY='-lpcre2-8 , '
PCRE2_FOUND='1'
PCRE2_VERSION='10.46'
SSDEEP_DISPLAY='/usr/lib/x86_64-linux-gnu/libfuzzy.so, /usr/include'
SSDEEP_FOUND='1'
SSDEEP_VERSION='unknown'
YAJL_DISPLAY='-lyajl ,  -DWITH_YAJL -I/usr/include'
YAJL_FOUND='1'
YAJL_VERSION='2.1.0'
```


## source-check.txt

```text
Archive C/C++ source/header files checked: 485
Build-tree mismatches: []
Installed public headers checked: 25
Installed public header mismatches: ['/usr/local/include/modsecurity/rules_properties.h']
```


## assertions.txt

```text
PASS: six transaction sequences, clean pre-phase messages, public call returns, original-vs-transformed value, full contains subject, later macro clearing.
```


## repeat-result.txt

```text
Repeated raw public-field output identical; cmp exit=0
```


## reproduction-check.txt

```text
3.0.17
```


## stderr.txt

```text
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "4"] [id "85901"] [rev ""] [msg "literal exact"] [data "method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"] [ref "v0,5"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "5"] [id "85902"] [rev ""] [msg "literal contains"] [data "method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"] [ref "o0,5v0,5"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "6"] [id "85903"] [rev ""] [msg "uppercase exact"] [data "method=apple;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"] [ref "v0,5t:uppercase"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=apple;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421240.888032"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `pineapple' ) [file "/tmp/t859-native/rules.conf"] [line "5"] [id "85902"] [rev ""] [msg "literal contains"] [data "method=pineapple;name=REQUEST_METHOD;value=pineapple;names=REQUEST_METHOD;values=pineapple"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421274.875812"] [ref "o4,5v0,9"] [hostname ""] [uri "/fruit"] [unique_id "179733421274.875812"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=pineapple;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421274.875812"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421274.875812"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=pear;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421283.608279"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421283.608279"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `pear' against variable `REQUEST_METHOD' (Value: `pear' ) [file "/tmp/t859-native/rules.conf"] [line "8"] [id "85905"] [rev ""] [msg "later pear"] [data "method=pear;name=REQUEST_METHOD;value=pear;names=REQUEST_METHOD;values=pear"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421283.608279"] [ref "v0,4"] [hostname ""] [uri "/fruit"] [unique_id "179733421283.608279"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `APPLE' ) [file "/tmp/t859-native/rules.conf"] [line "6"] [id "85903"] [rev ""] [msg "uppercase exact"] [data "method=APPLE;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421291.908527"] [ref "v0,5t:uppercase"] [hostname ""] [uri "/fruit"] [unique_id "179733421291.908527"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=APPLE;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421291.908527"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421291.908527"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "4"] [id "85901"] [rev ""] [msg "literal exact"] [data "method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"] [ref "v0,5"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `Contains' with parameter `apple' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "5"] [id "85902"] [rev ""] [msg "literal contains"] [data "method=apple;name=REQUEST_METHOD;value=apple;names=REQUEST_METHOD;values=apple"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"] [ref "o0,5v0,5"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `APPLE' against variable `REQUEST_METHOD' (Value: `apple' ) [file "/tmp/t859-native/rules.conf"] [line "6"] [id "85903"] [rev ""] [msg "uppercase exact"] [data "method=apple;name=REQUEST_METHOD;value=APPLE;names=REQUEST_METHOD;values=APPLE"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"] [ref "v0,5t:uppercase"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=apple;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421236.786798"]
Server log callback is not set -- [client ] ModSecurity: Warning.  [file "/tmp/t859-native/rules.conf"] [line "7"] [id "85904"] [rev ""] [msg "later macros"] [data "method=pear;name=;value=;names=;values="] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421276.913188"] [ref ""] [hostname ""] [uri "/fruit"] [unique_id "179733421276.913188"]
Server log callback is not set -- [client ] ModSecurity: Warning. Matched "Operator `StrEq' with parameter `pear' against variable `REQUEST_METHOD' (Value: `pear' ) [file "/tmp/t859-native/rules.conf"] [line "8"] [id "85905"] [rev ""] [msg "later pear"] [data "method=pear;name=REQUEST_METHOD;value=pear;names=REQUEST_METHOD;values=pear"] [severity "0"] [ver ""] [maturity "0"] [accuracy "0"] [hostname ""] [uri "/fruit"] [unique_id "179733421276.913188"] [ref "v0,4"] [hostname ""] [uri "/fruit"] [unique_id "179733421276.913188"]
```
