# Local ModSecurity count comparison evidence

Reference: unmodified locally installed ModSecurity `3.0.17` (`/usr/local/lib/libmodsecurity.so.3.0.17`, SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`). Release source archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Environment details and build metadata are in `environment.txt`, `build-config.txt`, and `upstream-config.log`.

Reproduce in the described local reference environment with `bash run.sh`; this runs `python3 generate.py`, compiles the probe from `client.cpp` using `g++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)`, executes each checked-in fixture and verifies all results with `python3 check.py`. `checks.txt` reports 60 ordered transaction observations over ten fixture/ruleset runs. `*.raw` are unmodified captured stdout; paired `*.stderr` preserve reference diagnostics. `fixtures/` and `generate.py` provide inputs, and no compiled binary is retained.

Scope includes ordinary synthetic fruit-named request headers and TX values as comparison targets, zero/one/two member controls, later-rule observations, retained rule IDs, and repeated transactions. This is measurement evidence only for TX values; this change does not implement TX count changes. The native runs were offline and used no external traffic.
