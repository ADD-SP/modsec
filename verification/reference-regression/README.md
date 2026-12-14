# Native reference transaction probe

`run_fixture.py` uses Python's standard-library JSON decoder on an unmodified
ModSecurity regression fixture and sends a length-delimited-by-line hex frame
through stdin to the C++ public-API runner. Hex framing preserves arbitrary
UTF-8 byte sequences (including tabs/newlines) without shell interpolation.
The runner loads the record's actual rules and executes its request locally;
there is no listener or network traffic.

This vertical slice supports request headers and empty request bodies. Other
body representations are rejected explicitly. The first regression record in
`action-block.json` is intentionally a parser-error case, so the second record
is used to exercise successful loading, transactions, and the fixture's
`http_code` assertion:

```sh
g++ -std=c++17 smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 run_fixture.py /opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json 1
```

Expected: `HTTP 400 matches fixture expectation`. This is one original record,
not coverage of the full regression corpus. Response processing, request-body
records, and non-HTTP observables remain future work.
