# Response content type phase-3 native evidence

Against the unmodified installed libmodsecurity 3.0.17 (`pkg-config --modversion modsecurity`), compile and run locally:

```sh
g++ -std=c++17 verification/gaps/response-content-type-phase3-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response-content-type-phase3-native
/tmp/response-content-type-phase3-native
```

The C++ probe uses only synthetic in-process transactions. Its phase-3 ruleset exercises a direct `RESPONSE_CONTENT_TYPE` target, RHS macro assignment into `TX.kind`, and a later predicate over that assignment. `text/pear` with and without parameters reaches the later deny (462); `text/plum` reaches its distinct direct deny (463); absent content type continues. A separate phase-1 ruleset is evaluated before response headers: no intervention occurs, and subsequent response processing completes. Thus a value supplied after phase 1 does not retroactively change that evaluation. Each value is run in a fresh transaction against the same immutable ruleset, showing the prior pear intervention does not leak into plum or absent cases. Captured raw client output is in the adjacent `.out` file. Rule-message IDs establish the direct/assignment/predicate path. No live traffic is sent. This is narrow evidence, not broad ModSecurity compatibility evidence.
