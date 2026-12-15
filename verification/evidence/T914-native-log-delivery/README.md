# Native v3.0.17 log-channel fixture

Offline synthetic public-API observation; no network or live destination. The C++ client uses `ModSecurity::setServerLogCb`, `Transaction::m_rulesMessages`, and `Transaction::intervention` independently and checks transaction pointer identity.

## Reproduction

In the assigned reference image with the unmodified v3.0.17 release archive installed under `/usr/local`:

```sh
cd verification/evidence/T914-native-log-delivery
sha256sum -c <(printf '%s  %s\n' f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 /opt/modsecurity-v3.0.17.tar.gz)
pkg-config --modversion modsecurity # 3.0.17
./run.sh > reproduced.txt
```

`run.sh` compiles with `g++ -std=c++17 -Wall -Wextra -Werror` and pkg-config flags, then executes every fixture against `/usr/local/lib`. Compare deterministic fields in `reproduced.txt` with `raw.txt`; unique IDs, timestamps, and generated intervention strings are expected to vary. The checked-in `raw.txt` preserves the original complete outputs. `environment.txt` records the source/runtime checksums, compiler, runtime and linked-library environment; `source-comparison.txt` records source integrity checks. The fixture source and all five rule inputs are included here so these observations do not depend on an inaccessible artifact.
