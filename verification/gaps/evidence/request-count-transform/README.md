# Count transformation public-reference probe

Synthetic-only public C++17 probe against the unmodified local ModSecurity v3.0.17. It tests `&REQUEST_HEADERS_NAMES` before `t:length` and a numeric operator. The `fruit` input has two distinct headers (`X-Fruit-One: pear`, `X-Fruit-Two: plum`); `empty` has no headers. No external traffic or live targets are used.

```sh
pkg-config --modversion modsecurity
# 3.0.17
g++ -std=c++17 verification/gaps/evidence/request-count-transform/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/count-transform-native
/tmp/count-transform-native '@eq 1' fruit  # decimal count 2 -> length 1, match
/tmp/count-transform-native '@eq 2' fruit  # raw count control with t:length, no match
/tmp/count-transform-native '@eq 2' fruit  # command below is the raw numeric control without t:length
/tmp/count-transform-native '@eq 0' empty  # zero count -> length 1, no match
```

For the raw numeric control, change only the action string in `native.cpp` to omit `,t:length`, rebuild, and run `@eq 2` with `fruit`; this yields `hit=1 status=451`. This paired control deliberately distinguishes native count transformation from matching raw count. Local actual outcomes for the transformed and empty controls are recorded in `REQUEST-COUNT-TRANSFORM-001.md`; existing untransformed Rust `@eq 2` count regression provides the raw-count control.
