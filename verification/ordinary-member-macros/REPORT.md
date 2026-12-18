# Ordinary named member macros (T-2860)

Author evidence on baseline `24d73d9730f3d96bb6293a319bbc9e3005220505`,
not independent verification or Gap closure. Local inert garden data only.
Public #1376 T2843 ledger identifies partially observed macro/logdata behavior;
this narrower reproduction uses public APIs without the REG adapter, native
source changes, instrumentation, persistence, distinct actions or external traffic.

`garden.conf` is the complete shared input. Both clients reuse its ruleset over
36 independent GET transactions: six query inputs crossed with six cookie
headers. Raw observations retain URI, cookie, TX copy, current retained message,
logdata and a later-rule readback. No normalization except omitting native's
version banner for comparison. Native integer header return and Rust success
are displayed as 1 only on actual successful calls. Scope does not cover the
entire logging surface, phase lifecycle or general compatibility.

Baseline observations: `RULE.msg` already correctly expands empty in retained
logdata and to the literal declaration in TX assignment. Both ARGS delimiters
already resolve a single member. For repeated keys native chooses the last
case-insensitive member: Rust retained colon ARGS incorrectly chooses first,
while dot ARGS and assignment already choose last. Native selected cookie
macros also choose last; Rust selects first in both logdata and assignment.
The empty last duplicate is significant and must not fall back to an older value.

Sources and raw baseline observations are adjacent; `versions.txt` binds the
initial code, lock and installed reference archive. `invalid-assignment.conf`
preserves the initial invalid multi-equals fixture (both rejected); it is a fault
control, not an engine counterexample. No official fixture was edited.

Reproduction commands (repository root):

```sh
g++ -std=c++17 verification/ordinary-member-macros/native.cpp -o /tmp/t2860-native $(pkg-config --cflags --libs modsecurity)
cargo build -p modsec --locked --example ordinary_member_macros
/tmp/t2860-native verification/ordinary-member-macros/garden.conf
 target/debug/examples/ordinary_member_macros verification/ordinary-member-macros/garden.conf
```

No dependencies/lockfile or unsafe/FFI Rust code changed by these probes. The
standalone C++ client calls the installed unmodified reference library. Native
callbacks discard the server log; retained native records and TX values are
read directly, not synthesized from expectations.
