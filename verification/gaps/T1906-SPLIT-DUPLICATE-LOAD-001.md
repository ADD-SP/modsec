# T1906-SPLIT-DUPLICATE-LOAD-001

**Status:** unresolved / out of scope for PR #955. **Source:** public #943 independent post-merge report comment `7779695076`, tested integrated `b15643de8e9cd2d60ce5624d68589f2fde95ea33`; participating paired raw replay is in `verification/fixtures/T1915-paired-replay.tar.gz` (SHA-256 `7c54efd6ea2dabb9dbc60488e3973741e34491090d59bdb9518bd91445ac492c`), `t1915/fixtures/split-duplicate-p1/`.

Native accepts repeated phase-1 defaults across ordered split native `loadFromUri` calls on one ruleset; ordinary Rust `load_sources` rejects duplicate phase-1 defaults across source units. Joined combined bytes reject on both engines. The split and joined configurations are distinct experiments and must not be conflated; scoped composed routes are reported independently. Exact physical inputs, call ordering, commands and raw observations are in the archive. This duplicate-default behavior is not changed by the late phase-2 default ordinary-loader fix.
