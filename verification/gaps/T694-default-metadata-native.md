# T-694 native reference probe: literal SecDefaultAction metadata

Reference: local installed ModSecurity `pkg-config --modversion modsecurity` (3.0.17). Probe directly uses public C++ `ModSecurity`, `RulesSet`, `Transaction`, and retained `Transaction::m_rulesMessages`; no CLI wrapper and no modified reference source. Synthetic fruit labels only.

Build/run: `g++ -std=c++17 verification/gaps/T694-default-metadata-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t694-native && /tmp/t694-native`

The probe's actual phase-1 caller executes `processURI("/", "GET", "1.1")`, then `processRequestHeaders()`. Native observation: accepted configuration with `SecDefaultAction "phase:1,pass,msg:'default-apple',logdata:'default-pear',tag:'fruit:plum',tag:'fruit:plum'"` and matching ordinary explicit `log` rule ID 777 retains message `default-apple`, data `default-pear`, and two ordered duplicate `fruit:plum` tags. Comparable explicit rule ID 778 with own msg/logdata/tag yields `own-apple`, `own-pear`, and tags `[fruit:plum][own-plum]`, i.e. inherited tag retained before own tag, while scalar fields are overridden. These observations establish only these literal matching logged-rule cases. No claims for misses, phases other than 1, SecAction, macros, or invalid configuration.

The first compile failed because `transaction.h` forward-declares RuleMessage; adding `#include <modsecurity/rule_message.h>` resolved the incomplete-type error. The resulting probe compiled and ran successfully. Both loads returned 1.

## T-722 follow-up: ordinary literal tag inheritance

Fresh expanded probe source is `T694-default-metadata-native.cpp`; it includes public `rule_message.h` before inspecting `Transaction::m_rulesMessages`. Reproduce with the build command above. It uses the installed unmodified v3.0.17, one loaded ruleset, explicit phase-1 ordinary `SecRule`s each with its own nonempty `msg`, and independent synthetic GET, PUT, GET transactions. No custom logger observation is used; the noisy unset-server-callback warnings are separate from the stored records.

Native `loadFromUri` returned 3. Each GET retained exactly two records, in rule order: 777 `first plum` with tags `[fruit:apple][fruit:apple]`; 778 `own pear` with `[fruit:apple][fruit:apple][fruit:pear]`. PUT retained zero records. The repeated GET reproduced both records without cross-transaction accumulation. Thus this tested native behavior inherits default literal tags before explicit tags, preserves repetition, applies them only to matching ordinary rules, and isolates transaction records. It does not establish behavior for phases other than 1, SecAction, macros, transformations, or other metadata.

Rust regression `literal_default_tags_inherit_in_order_and_are_phase_scoped` covers this same literal matching/nonmatching/repetition/explicit-tag and independent-transaction scope. Existing `DefaultAction` remains structurally source-compatible: new tag storage is internal `defaults::Metadata`, parallel to default-message storage, not a public struct field. Native evidence concerns only literal tags; no ordering beyond the observed inherited-before-explicit placement and no deduplication is assumed.

### Declaration-order follow-up (native observation)

The probe now also places ordinary phase-1 matching rule 776 before the phase-1 `SecDefaultAction`; rule 776 has its own `msg`, explicit `log`, and explicit literal `fruit:kiwi` tag. Re-running the same public-API command on installed unmodified 3.0.17 reports `load=4`. On each GET, rule 776 records `early kiwi` and tags `[fruit:apple][fruit:apple][fruit:kiwi]`, ahead of later matching rules 777 and 778; PUT still records zero messages. The second GET reproduces the same three records. Therefore native effective default tags apply to this earlier ordinary rule too, and precede its explicit tag; this is not a declaration-order boundary. The Rust regression now includes the same earlier explicitly tagged matching rule and asserts that behavior. Scope remains phase-1 literal tags on ordinary matching logged rules, repeated tags preserved; no inference for other default metadata or rule kinds.
