# Native reference transaction probe

This small C++ probe validates the installed ModSecurity public C++ API in
process, without a listener or network traffic. It loads a synthetic rule set
and runs independent transactions for a benign path, a denied path, and the
benign path again. Its purpose is to establish and test the native transaction
lifecycle before adding official regression JSON decoding.

Build and run with the installed reference library:

```sh
g++ -std=c++17 smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-smoke
/tmp/ms-smoke
```

Expected output: `example=pass deny=status:403 example=pass`.
This is not yet a JSON fixture adapter; it intentionally makes no claims about
coverage of the 780 official regression records.
