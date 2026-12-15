# XML argument source projection across stages

Scope: one benign nonempty nested XML leaf, `<root><fruit>apple</fruit></root>`, with a separate ordinary query `query=pear`. The unmodified v3.0.17 reference was measured using its public C++ transaction and collection APIs. Exact native config/body/type, executable source, environment/provenance, original outputs, and reproduction script are retained in `xml-args-stage-fixtures/`.

The reference reports `ARGS` and `ARGS_NAMES` containing both the query and `xml.root.fruit=apple` in phases 2, 3, and 5. `ARGS_POST` has zero entries. `ARGS_COMBINED_SIZE` is 28 bytes in all three phases (including query and leaf key/value). Public host collection reads agree. XML `On` and `OnlyArgs` have the same measured result. Matched form controls use ARGS_POST for `xml.root.fruit`; JSON controls use combined ARGS and no ARGS_POST, distinguishing source provenance without changing controls. All actions are synthetic pass/log; no external references or traffic.

Rust transaction projection now treats XML leaf arguments as a non-form combined source (same source class as JSON), while retaining byte ownership and later-stage projection. Host `readback(ARGS:...)` exposes it; `ARGS_POST` excludes it. Regression coverage exercises phase-2 combined-size and phase-3/5 name/value access plus host readback. Limitation: source currently only has selectors for `ARGS`, `ARGS_GET`, and `ARGS_POST`, so direct `ARGS_NAMES` and `ARGS_COMBINED_SIZE` host readback are not public API.

Reproduce native observations with `cd verification/gaps/xml-args-stage-fixtures && ./reproduce.sh` in the supplied environment. This reference evidence is author-generated, not independent verification.
