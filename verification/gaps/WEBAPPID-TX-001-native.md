# WEBAPPID assignment native v3.0.17 evidence

- Scope: public C++ API comparison for omitted `SecWebAppId`, configured `fruit`, explicit pass assignment of `%{WEBAPPID}` to TX, and a later TX predicate.
- Reference: locally installed, unmodified ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` => `3.0.17`).
- Probe: `verification/gaps/WEBAPPID-TX-001-native.cpp`.
- Reproduce: `g++ -std=c++17 verification/gaps/WEBAPPID-TX-001-native.cpp -o /tmp/webapp $(pkg-config --cflags --libs modsecurity) && /tmp/webapp`.
- Native results: omitted configuration with explicit `SecRule WEBAPPID "@streq " ...` is rejected during load (`LOAD=-1`, syntax error at line 2); request headers run with no intervention because the failed ruleset has no applicable rules. With `SecWebAppId fruit`, load succeeds (`LOAD=2`); the pass rule using `setvar:tx.label=%{WEBAPPID}` runs, and the following `TX:label @streq fruit` rule denies with status 419. Native emits its benign local warning that no server log callback is configured.
- Limits: the omitted-config probe cannot test the assignment rule because v3.0.17 rejects the empty `@streq` operand at load. It establishes no affirmative omitted-config TX behavior. Explicit configured fruit behavior is directly demonstrated end-to-end. Different independent ruleset values require an additional public-API probe and are not claimed here.
- Status: unresolved/partial evidence. This does not establish full requested parity; keep the gap open pending omitted-config-compatible test and independent differently configured rulesets.
