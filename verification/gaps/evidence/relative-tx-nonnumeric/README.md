# Relative TX arithmetic: nonnumeric value probe

Local-only public C++ API probe against the unmodified installed ModSecurity
3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`). Source is
`native.cpp`; compile and run from the repository root:

```sh
g++ -std=c++17 verification/gaps/evidence/relative-tx-nonnumeric/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/relative-native
/tmp/relative-native
```

The fixture now seeds `fruit=pear` before `fruit=+2`, and `negative=plum`
before `negative=-2`. It also includes missing-value `+2` and literal `2`
controls with distinct rule IDs, status codes, and message labels. The current
single transaction reports the first phase-2 intervention only, so its output
directly confirms the nonnumeric positive case and later readback; it does not
claim independent confirmation of the subsequent negative/control rules.
The Rust public-engine regression separately asserts the nonnumeric negative
case and an explicit public message label.

Raw output:

```text
load=4
headers=1
phase2=1
hit=1 status=451
```

The synthetic transaction executes nonnumeric `TX.fruit=pear`, then relative
`TX.fruit=+2`; the later phase rule matching `2` intervenes with status 451.
This confirms ordinary positive relative arithmetic from a nonnumeric value on
the installed reference. Negative and control cases are present in the source,
but because the first intervention terminates the observable transaction they
are not independently evidenced by this raw output. No external traffic.
