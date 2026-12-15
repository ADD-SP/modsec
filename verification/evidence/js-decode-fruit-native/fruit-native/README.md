# T-824 public-native fruit-label observations

Native-only participating-designer evidence; not Rust validation or an independent review.
2026-12-15; scratch checkout c34c57022c62effd1274e79b293b099eb3ffa3e0.
No repository edits, network traffic, native source changes or instrumentation.
Existing /usr/local public ModSecurity v3.0.17 shared library used unchanged.
Archive hash and build/environment information are in environment.txt; full existing
native configure records are included. Image context: kon-modsec:swarm-v2.

## Reproduction

Extract this archive in scratch on the reference image. From its fruit-native directory:

    mkdir -p fixtures
    g++ -std=c++17 -Wall -Wextra -pedantic client.cpp -I/usr/local/include -L/usr/local/lib -Wl,-rpath,/usr/local/lib -lmodsecurity -o client
    ./client > outcomes.txt 2> stderr.txt

Expected exit status 0 and ALL=PASS. No script is required.
client is the original executable too, but rebuilding is preferred.
Client embeds exact fixtures; fixtures/manifest.tsv provides byte-exact hexadecimal input.
Each fixtures/NAME.header is the raw X-Fruit header value, with no added newline.
Each fixtures/NAME.conf is the exact generated configuration loaded with RulesSet::load.
These files are emitted as evidence, not read by client: edits require changing embedded fixtures.
processURI("/fruit", "GET", "1.1") then addRequestHeader(std::string("X-Fruit"), input)
then processRequestHeaders(). No processConnection call or network operation occurs.

## Method

SecRuleEngine On, SecAuditEngine Off, phase:1 pass/log rules, t:none first.
Rule input path is REQUEST_HEADERS:X-Fruit, not a URI variable.
Each candidate byte string is tested by @rx with absolute anchors \A and \z and
each byte written as \xHH. Matching logs include unique rule ID, predicate marker,
and a constant candidate-byte hex string. This is an exact-equality predicate:
logdata is not a direct transformed-byte dump. Client reads retained public
tx.m_rulesMessages via rule_message.h and prints m_rule.m_ruleId, m_message, m_data.
For each case the entire marker set must be the singleton expected marker.
Candidates include untransformed input when different, apple, Apple, peach, pear,
and empty (deduplicated). Thus other-fruit, empty and unchanged alternatives remain
negative controls. Empty input has an explicit present empty header.
No nondeterministic fields are normalized in stderr; native transaction IDs there
are raw and expected to vary. stdout markers provide stable semantic association.

## Results

All 24 final fixtures load and match precisely one expected equality predicate.
URI, addRequestHeader and header-phase return values are all 1.

* Literal apple -> 6170706c65 and peach -> 7065616368, empty -> zero bytes.
* \u0061pple and fully uHHHH-spelled apple -> apple, \u0041pple -> Apple (4170706c65).
* \141pple and fully octal-spelled apple -> apple; p\145ach -> peach.
* a\pple, a\p\p\l\e -> apple; \p\ea\c\h -> peach.
  These demonstrate ordinary generic letters p,l,e,c,h only, not every alphabetic escape.
* \x61pple and fully hex-spelled apple -> apple (positive hex controls).
* t:none without jsDecode preserves each first-letter u, octal, generic and hex
  fixture byte-for-byte, and does not match the decoded fruit predicate.
* On \u0041PPLE and \101PPLE: jsDecode,lowercase -> apple;
  lowercase,jsDecode -> Apple. Declared transformation order is observable.
* A\PPLE -> apple in either jsDecode/lowercase order, a commuting generic control.

## Initial fixture correction retained, not hidden

initial/ contains the original client, exact fixtures and raw output. Four initial
generic expectations failed: they used escaped lowercase a in fruit labels
(\apple, \a\p\p\l\e, \p\e\a\c\h, and lowercase-before-jsDecode on \APPLE).
That was a fixture-category mistake: lowercase a is a reserved escape, not an
ordinary generic letter. We did not probe its byte result or broaden into control
characters. The final ordinary-letter fixtures keep a literal and escape ordinary
p/l/e/c/h; order generic uses A\PPLE. All original outputs are retained so this is
not a silent stale-expectation change. No claim about the original four exact
transformed values is made; their candidate sets simply did not match.

## Limits and handoff

This measures only the public native library on these benign offline fruit cases.
No Rust execution, implementation, security testing, adversarial cases, exhaustive
alphabetic/generic escapes, malformed escape semantics, Unicode beyond ASCII
letters, octal nonletters, other transformations (except requested lowercase order),
later phases, intervention or persistent-state behavior is established.
Do not generalize a generic rule to reserved escapes. No compatibility gap can be
closed solely from this native-only result; author must retain Rust regressions
and obtain the independently required current-head checks.
