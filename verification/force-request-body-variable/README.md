# `forceRequestBodyVariable` native evidence

This is a harmless local C++17 public-API probe against the installed ModSecurity v3.0.17. It uses only synthetic `red apple` / `red pear` bodies. No CRS or external traffic is involved. `loadFromString`/`RulesSet::load` reports successful rule count (nonnegative is success).

Environment: `pkg-config --modversion modsecurity` => `3.0.17`.

```sh
g++ -std=c++17 -Wall -Wextra -Werror $(pkg-config --cflags modsecurity) \
  verification/force-request-body-variable/native_matrix.cpp \
  $(pkg-config --libs modsecurity) -o /tmp/native_matrix
/tmp/native_matrix
```

The matrix runs matched phase-1 `SecAction ... on`, matched phase-1 `SecRule ... off`, and omitted-control cases; each then consumes `REQUEST_BODY` in phase 2 with a fruit match rule. A separate nonmatching pear transaction and invalid spelling load are controls. `on` and `off` both reach the same phase-2 `418` intervention as omission, while pear continues: this supports the production no-effect model. Each case is a fresh transaction; phase return values and interventions are printed. The native library emits its default warning callback text for the matching SecRule; output is intentionally not filtered.

Raw run output is in `native.raw`. Public evidence is limited to this matrix and version/build environment; it does not claim full compatibility.
