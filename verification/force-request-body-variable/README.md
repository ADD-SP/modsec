# `forceRequestBodyVariable` native evidence

This is a harmless local C++17 public-API probe against the installed ModSecurity v3.0.17. It uses only synthetic `red apple` / `red pear` bodies. No CRS or external traffic is involved. `RulesSet::load` reports successful rule count (nonnegative is success).

Environment: `pkg-config --modversion modsecurity` => `3.0.17`.

```sh
g++ -std=c++17 -Wall -Wextra -Werror $(pkg-config --cflags modsecurity) \
  verification/force-request-body-variable/native_matrix.cpp \
  $(pkg-config --libs modsecurity) -o /tmp/native_matrix
/tmp/native_matrix
```

The matrix runs matched phase-1 `SecAction ... on`, matched phase-1 `SecRule ... off`, and omitted-control cases; each consumes `REQUEST_BODY` in phase 2. A nonmatching pear transaction and invalid spelling load are controls. Additional cases apply `on` in phase 2 (after an earlier phase-2 match), and submit empty versus absent bodies, consuming `REQUEST_BODY` in phase 2 in each. Each case is a fresh transaction; phase return values and interventions are printed. On/off/omitted have identical results for supplied `red apple` bytes, and phase-2 on does not alter the later rule's result. Empty and absent bodies do not match, with or without body data supplied. These observations support the bounded no-effect model; they do not establish behavior for other body processors/access policies. The unmodified 3.0.17 parser source also constructs only generic `actions::Action($1)` for both on and off (`src/parser/seclang-parser.yy`, productions around 2775). The native library emits default warning callback text for matches; output is intentionally not filtered.

Raw run output is in `native.raw`. Public evidence is limited to this matrix and version/build environment; it does not claim full compatibility.
