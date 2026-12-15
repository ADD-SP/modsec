# Relative TX arithmetic: nonnumeric value probe

Local-only public C++ API probe against the unmodified installed ModSecurity
3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`). Source is
`native.cpp`; compile and run from the repository root:

```sh
g++ -std=c++17 verification/gaps/evidence/relative-tx-nonnumeric/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/relative-native
/tmp/relative-native
```

Raw output:

```text
load=4
headers=1
phase2=1
hit=1 status=451
```

The synthetic transaction executes relative `TX.fruit=+2`, then a later phase
rule matching `TX.fruit` against `2` intervenes with status 451. This is direct,
reproducible evidence for ordinary positive relative arithmetic and later-stage
readback on the installed reference. It does not establish negative arithmetic,
expanded RHS behavior, malformed RHS behavior, overflow semantics, or the
host-seeded nonnumeric case; those remain covered only by Rust tests / prior
limited observations and are not claimed by this probe. No external traffic.
