# Relative TX arithmetic: nonnumeric value probe

Local-only probe against the unmodified installed ModSecurity 3.0.17
(`pkg-config --modversion modsecurity` reports `3.0.17`). It runs four
independent transactions to ensure one intervention cannot hide later cases.
The positive and negative cases seed `TX.fruit` with distinct nonnumeric
strings before applying a small relative update; missing-value and literal
assignment cases are separate controls. Each has a unique status and label.

From the repository root:

```sh
g++ -std=c++17 verification/gaps/evidence/relative-tx-nonnumeric/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/relative-native
/tmp/relative-native
```

Raw output:

```text
nonnumeric_plus load=2 headers=1 phase2=1 hit=1 status=451
nonnumeric_minus load=2 headers=1 phase2=1 hit=1 status=452
missing_plus load=2 headers=1 phase2=1 hit=1 status=453
literal_control load=2 headers=1 phase2=1 hit=1 status=454
```

Each phase-1 update is followed by a phase-2 `TX:fruit @streq` rule. Thus the
first two results directly show later-stage readback of `pear` then `+2` as
`2`, and `plum` then `-2` as `-2`. The missing-value and literal-assignment
cases independently show the expected `2` readback controls. This is bounded
to these ordinary small operands and observed v3.0.17 installation; it does
not establish overflow or arbitrary numeric syntax behavior. No external
traffic is sent.
