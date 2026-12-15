# T-694 native reference probe: literal SecDefaultAction metadata

Reference: local installed ModSecurity `pkg-config --modversion modsecurity` (3.0.17). Probe directly uses public C++ `ModSecurity`, `RulesSet`, `Transaction`, and retained `Transaction::m_rulesMessages`; no CLI wrapper and no modified reference source. Synthetic fruit labels only.

Build/run: `g++ -std=c++17 verification/gaps/T694-default-metadata-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t694-native && /tmp/t694-native`

The probe's actual phase-1 caller executes `processURI("/", "GET", "1.1")`, then `processRequestHeaders()`. Native observation: accepted configuration with `SecDefaultAction "phase:1,pass,msg:'default-apple',logdata:'default-pear',tag:'fruit:plum',tag:'fruit:plum'"` and matching ordinary explicit `log` rule ID 777 retains message `default-apple`, data `default-pear`, and two ordered duplicate `fruit:plum` tags. Comparable explicit rule ID 778 with own msg/logdata/tag yields `own-apple`, `own-pear`, and tags `[fruit:plum][own-plum]`, i.e. inherited tag retained before own tag, while scalar fields are overridden. These observations establish only these literal matching logged-rule cases. No claims for misses, phases other than 1, SecAction, macros, or invalid configuration.

The first compile failed because `transaction.h` forward-declares RuleMessage; adding `#include <modsecurity/rule_message.h>` resolved the incomplete-type error. The resulting probe compiled and ran successfully. Both loads returned 1.
