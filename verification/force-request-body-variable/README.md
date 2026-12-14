# `forceRequestBodyVariable` native evidence

This is a harmless local C++17 public-API probe against the installed, unmodified ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` reports `3.0.17`; source tree `/opt/modsecurity-3.0.17`). It uses only synthetic fruit labels / form data. No CRS or external traffic is involved. `RulesSet::load` reports successful rule count (nonnegative is success).

Environment: `pkg-config --modversion modsecurity` => `3.0.17`.

```sh
g++ -std=c++17 -Wall -Wextra -Werror $(pkg-config --cflags modsecurity) \
  verification/force-request-body-variable/native_matrix.cpp \
  $(pkg-config --libs modsecurity) -o /tmp/native_matrix
/tmp/native_matrix
```

The initial matrix runs matched phase-1 `SecAction ... on`, matched phase-1 `SecRule ... off`, and omitted-control cases; each consumes `REQUEST_BODY` in phase 2. It also covers a nonmatching ordinary fruit label, invalid spelling, phase-2 control after an earlier phase-2 match, and empty versus absent body. Each case is a fresh transaction; phase return values and interventions are recorded.

The extended matrix compares host-side `getRequestBodyLength()` with separate phase-2 rules reading `REQUEST_BODY` and `ARGS:fruit`. It crosses phase-1 `SecAction` on/off/omitted controls with `SecRequestBodyAccess On/Off`, `text/plain` versus `application/x-www-form-urlencoded`, and each rule-visible variable. The synthetic raw bytes are `fruit=apple` (11 bytes). With access On, `REQUEST_BODY` matches for both media types and `ARGS:fruit` matches only for URLENCODED; with access Off neither matches, while host buffering still reports 11 bytes. For all combinations the on/off/omitted controls leave those outcomes unchanged. Thus control has no observed effect in these exercised processor/access paths and the raw retained bytes are distinct from rule-visible values. This is bounded evidence, not a claim about every processor or policy. Invalid `perhaps` fails to load. The unmodified 3.0.17 parser source also constructs only generic `actions::Action($1)` for both on and off (`src/parser/seclang-parser.yy`, productions around 2775). The native library emits default warning callback text for matches; output is intentionally not filtered.

Raw run output is in `native.raw`. Public evidence is limited to this matrix and version/build environment; it does not claim full compatibility.
