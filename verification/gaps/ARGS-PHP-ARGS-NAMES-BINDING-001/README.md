# ARGS-PHP-ARGS-NAMES-BINDING-001

- **Category:** semantic difference / reference-component binding
- **Status:** open; author-side evidence only, independent verification pending
- **Scope:** ordinary synthetic argument-name labels and the `phpArgsNames` transformation binding; no bracket syntax or security-oriented inputs
- **Found at:** `733b1776bb8883bca2b513b9283e8265c610fd3d`
- **Related PR:** #1169

## Expected and observed

The original Rust branch exposed `phpArgsNames` through its built-in resolver, transforming dots and spaces to underscores. This was a compatibility regression: v3.0.17 rejects this named transformation in SecRule syntax, and its factory falls back to identity for the name. The implementation and resolver mapping were removed in the corrective commit; the Rust engine now rejects the unsupported name rather than introducing acceptance absent in the reference.

The author-side public-component measurement against unmodified ModSecurity v3.0.17 found that a `SecRule` using `t:phpArgsNames` is rejected (return `-1`, expecting an action). The native transformation factory also treats `phpArgsNames` as an unknown transformation: direct instantiation reports the generic identity fallback (`false`) and leaves `Apple`, `Apple.Pear`, `Apple Pear`, and `Apple_Pear` unchanged, the same as an unknown synthetic `t:fruitLabel`. Native `none` and `lowercase` controls loaded and logged their original/lowercase labels. The Rust component accepted and emitted the transformed label. Therefore these are distinct observations: native component syntax rejection, native factory identity fallback, and Rust named transformation behavior. Do not claim component-level compatibility from the shipped language fixture alone.

## Evidence and limits

Participating designer agent `agent-5773` supplied author-side results, source excerpts, client/reproducer source, and raw and normalized observations in artifact `fd02332c-7228-478e-870c-7a989570d38d` (SHA-256 `90030c9196e20eab6b80b4bf6451872553e06194a4eea4715f0bc11762d66b76`). The reported measurements were made at the SHA above; the artifact is the reproduction record. The official UNIT suite was not run. Its use of the native source factory is evidence about dispatch only, not a UNIT test result. These observations are author-side and require independent verification before closing this Gap.

## Follow-up

No compatible component mapping is implemented or claimed. Independent verification should confirm the native rejection/factory fallback using the recorded benign measurements. If later work establishes legitimate dispatch through a compatible production path, scope it narrowly and test that path; do not register this name generically or fabricate UNIT results.
