# ARGS-PHP-ARGS-NAMES-BINDING-001

- **Category:** semantic difference / reference-component binding
- **Status:** open; author-side evidence only, independent verification pending
- **Scope:** ordinary synthetic argument-name labels and the `phpArgsNames` transformation binding; no bracket syntax or security-oriented inputs
- **Found at:** `733b1776bb8883bca2b513b9283e8265c610fd3d`
- **Related PR:** #1169

## Expected and observed

The Rust engine exposes `phpArgsNames` through its normal built-in transformation resolver. For ordinary labels, its observed transformation maps `Apple.Pear` and `Apple Pear` to `Apple_Pear`, preserving case; `Apple_Pear` remains unchanged.

The author-side public-component measurement against unmodified ModSecurity v3.0.17 found that a `SecRule` using `t:phpArgsNames` is rejected (return `-1`, expecting an action). The native transformation factory also treats `phpArgsNames` as an unknown transformation: direct instantiation reports the generic identity fallback (`false`) and leaves `Apple`, `Apple.Pear`, `Apple Pear`, and `Apple_Pear` unchanged, the same as an unknown synthetic `t:fruitLabel`. Native `none` and `lowercase` controls loaded and logged their original/lowercase labels. The Rust component accepted and emitted the transformed label. Therefore these are distinct observations: native component syntax rejection, native factory identity fallback, and Rust named transformation behavior. Do not claim component-level compatibility from the shipped language fixture alone.

## Evidence and limits

Participating designer agent `agent-5773` supplied author-side results, source excerpts, client/reproducer source, and raw and normalized observations in artifact `fd02332c-7228-478e-870c-7a989570d38d` (SHA-256 `90030c9196e20eab6b80b4bf6451872553e06194a4eea4715f0bc11762d66b76`). The reported measurements were made at the SHA above; the artifact is the reproduction record. The official UNIT suite was not run. Its use of the native source factory is evidence about dispatch only, not a UNIT test result. These observations are author-side and require independent verification before closing this Gap.

## Follow-up

Keep the engine transformation implementation and generic unknown-name behavior separate. Determine with independent verification whether the native source factory's missing named mapping is a reference-driver/adapter limitation or the reference component's observable behavior. Any adapter remedy must call the shared actual transformation for explicitly observed native mappings; never substitute identity or fabricate official results. If there is no legitimate native binding, retain the observed rejection/fallback distinction and scope the implementation claim accordingly.
