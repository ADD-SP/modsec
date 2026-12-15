# SecDebugLogLevel 0: scoped load evidence

## Exact inputs and reproducibility

The directive under examination is the single ASCII line `SecDebugLogLevel 0\n`. It has no surrounding directives, include files, or configuration side effects. The same exact line is present in `verification/gaps/evidence/native-unique-id/rules.conf` and in `verification/gaps/t859-native/t859-native/rules.conf`; these are project-retained SecLang inputs.

Native reference provenance: the assigned local source tree `/opt/modsecurity-3.0.17` and installed `pkg-config modsecurity` both identify ModSecurity v3.0.17 (`pkg-config --modversion modsecurity` prints `3.0.17`). The source release archive is `/opt/modsecurity-v3.0.17.tar.gz`, SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50` (assignment-provided provenance). This is offline, local reference testing; no network target or real log is involved.

A standalone native loader check can be reproduced with the ordinary upstream `RulesSet::load` API. In a temporary directory create `rules.conf` containing exactly the line above, and `load.cc`:

```cpp
#include <iostream>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
int main() {
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  int rc = rules.loadFromUri("rules.conf");
  std::cout << "load_rc=" << rc << "\\n" << rules.getParserError() << "\\n";
  return rc < 0 ? 1 : 0;
}
```

Build/run from that directory: `c++ -std=c++17 load.cc $(pkg-config --cflags --libs modsecurity) -o load && ./load`. The expected result is a nonnegative load return code and no parser error. Version check: `pkg-config --modversion modsecurity`.

Recorded execution in the assigned isolated container: `pkg-config --modversion modsecurity` printed `3.0.17`; the archive SHA-256 matched the provenance above; compilation succeeded; running `./load` exited 0 and printed exactly `load_rc=0\\n\\n` (the sample program deliberately prints backslash-n markers). Thus the exact isolated directive is accepted by native v3.0.17. This is an actual observation, not merely the expected result.

Rust reproduction: from the repository root run `cargo test -p modsec --test debug_log_level --locked`. This regression's input is exactly the same line, followed by controls for empty, negative, nonzero, and malformed values; inspect `crates/modsec/tests/debug_log_level.rs`. On the recorded run both tests passed (native comparison was separate): zero loads and the subsequent synthetic rule message remains exposed by `Transaction::messages()`; empty, negative, nonzero, and malformed values reject. The pre-change failure was a generated directive-recognition rejection (the prior generated keyword set omitted this directive); it was not a native rejection. The public report 7740229006 reported a harmless load failure, but its original harness/configuration is not retained here. Therefore this evidence establishes native acceptance of the isolated line and this implementation's load behavior; it does not independently reproduce the original reporter's full harness, nor claim native host callback equivalence.

## Scope and observed behavior

This change recognizes only level `0`, the disabled-debug setting. Other values remain explicit load errors because operational debug levels are not implemented. It adds no debug sink or I/O. The regression also checks that a subsequent synthetic `fruit` rule's message remains observable via the Rust public `Transaction::messages()` API. This does not assert or imply equivalence of native host logging callbacks.
