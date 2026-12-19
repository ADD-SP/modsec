# XML external entity configuration and unresolved runtime behavior

- **Category/status:** functional gap; open (runtime behavior).
- **Scope:** `SecXMLExternalEntity` configuration in the Rust engine; XML external-entity resolution and DTD/schema validation.
- **Discovery/source SHA:** `5e9638d54cd09868f6ab1bc27c4a2f485ee71ddc` (T-3369 branch before this update).
- **Pre-fix evidence:** the Rust parser rejected this directive before reaching the rule-set load branch. Paired historical evidence for official local case `config-xml_external_entity.json#1` is in `verification/modsecurity-regression/evidence/T2843/cases.jsonl` (line 199); source SHA-256 `6c432c147c10f1d904cbfdf61cdde45f593023877b58dd8a575fc56d051e934c`. Native accepted and executed the case; Rust rejected load. Cases #2 and #3 (lines 200-201) likewise show native execution versus Rust load rejection. These are partial observables, not full compatibility.
- **Current implementation:** accepts `On`/`Off`, rejects malformed values, and retains the last parsed value in `CompiledRules::xml_external_entity_enabled()`. `On` is metadata only: the engine does not resolve external entities or perform DTD/schema validation and does not access external resources. No behavior support is claimed.
- **Remaining:** establish fresh paired native/Rust observations for both values, malformed/repeated settings, effective configuration and the applicable official local inputs. Do not close until runtime semantics have been implemented and independently verified or compatibility is otherwise established.
- **Regression:** `body_declaration_case_tests::xml_external_entity_directive_loads_both_native_boolean_values` covers On/Off, last-setting-wins, and malformed forms.
