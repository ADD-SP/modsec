# Count transformation public-reference probe

Synthetic-only public C++17 probe against the unmodified local ModSecurity v3.0.17. It tests `&REQUEST_HEADERS_NAMES` before `t:length` and a numeric operator. The `fruit` input has two distinct headers (`X-Fruit-One: pear`, `X-Fruit-Two: plum`); `empty` has no headers. No external traffic or live targets are used.

```sh
pkg-config --modversion modsecurity
# 3.0.17
g++ -std=c++17 verification/gaps/evidence/request-count-transform/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/count-transform-native
/tmp/count-transform-native '@eq 1' fruit  # transformed decimal count 2 -> length 1, match
/tmp/count-transform-native '@eq 2' fruit  # t:length retained; does not match
/tmp/count-transform-native '@eq 1' empty  # transformed decimal count 0 -> length 1, match
/tmp/count-transform-native '@eq 0' empty  # t:length retained; does not match
sed 's/,t:length//g' verification/gaps/evidence/request-count-transform/native.cpp >/tmp/count-transform-raw.cpp
g++ -std=c++17 /tmp/count-transform-raw.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/count-transform-raw
/tmp/count-transform-raw '@eq 2' fruit   # raw count control, match
```

The README and `REQUEST-COUNT-TRANSFORM-001.md` record author-side outcomes; they do not constitute independent verification.
