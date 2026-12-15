# Response content type phase-3 native evidence

Against the unmodified installed libmodsecurity 3.0.17 (`pkg-config --modversion modsecurity`), compile and run locally:

```sh
g++ -std=c++17 verification/gaps/response-content-type-phase3-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response-content-type-phase3-native
/tmp/response-content-type-phase3-native
```

The C++ probe uses only synthetic in-process transactions. One isolated ruleset exercises a phase-3 direct `RESPONSE_CONTENT_TYPE` target, RHS macro assignment into `TX.kind`, and later predicate over that assigned value. `text/pear` with and without parameters reaches the subsequent deny (462); `text/plum` reaches its distinct direct deny (463); absent content type continues. Captured raw client output is in the adjacent `.out` file. Rule-message IDs establish direct/assignment/predicate path. The synthetic request-header call is followed by response-header processing; no live traffic is sent. This is a narrow observation, not broad ModSecurity compatibility evidence.
