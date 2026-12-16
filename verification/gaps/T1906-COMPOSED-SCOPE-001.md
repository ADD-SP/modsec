# T1906-COMPOSED-SCOPE-001

**Status:** unresolved declared API boundary / out of scope for PR #955. **Source:** public #943 independent post-merge report comment `7779695076`, tested integrated `b15643de8e9cd2d60ce5624d68589f2fde95ea33`; participating paired raw replay and route definitions are in `verification/fixtures/T1915-paired-replay.tar.gz` (SHA-256 `7c54efd6ea2dabb9dbc60488e3973741e34491090d59bdb9518bd91445ac492c`), see `README.md` and `t1915/`.

The scoped composed loader rejects phase-2 and nolog defaults, including in single combined physical files, by its supported-default restriction. Native and applicable ordinary Rust routes accept these examples. This is distinct from an ordinary-loader load failure and is not evidence that the scoped API silently accepts these directives. The paired archive's route-level outcomes distinguish ordinary from restricted/composed behavior; no scope expansion is claimed for PR #955.
