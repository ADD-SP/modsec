# T-2496 ordinary whole-TX retained logdata

Author independently reproduced T2492-001 on assigned base
cf2d72fee038c890248eb7a83ab5e509c3816959. `before.out` retains the failing
public Rust API test (multiple case). The permanent test then compares four
fixtures to real unmodified installed Appendix A 3.0.17. Native raw stdout and
stderr are retained, as is Rust `after.out`. All fixtures load successfully.
POST/GET/POST stays distinct by position; native return 1 maps to Rust Continue;
no intervention occurs. Message IDs, text, logdata and subsequent echo match.
Native keyed echo rules observe equivalent action state; Rust additionally
checks public TX readback. No native internal collection inspection is used.

Commands (repository root, inherited flags):

```sh
g++ -std=c++17 verification/whole-tx-logdata/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2496-native
for case in multiple repeated single empty; do
  /tmp/t2496-native text verification/whole-tx-logdata/$case.conf > verification/whole-tx-logdata/$case.native.out 2> verification/whole-tx-logdata/$case.native.stderr
done
cargo test -p modsec --locked --test label_semantics whole_tx -- --nocapture
```

Version/archive/compiler/environment details: environment.txt. Runtime is
3.0.17; release digest matches Appendix A. No instrumentation or modified native
source. Only benign local fruit rules, public APIs and trusted released source.
No official suites, external traffic, policies or randomized coverage. No
normalization needed: compared semantic records, not incidental native metadata.
Empty values are produced via an absent ordinary TX macro, not quote literals.

Design: reuse the existing successful candidate snapshot solely at logdata
expansion for standalone whole TX. Regex-selected TX, chains, action replay,
plural metadata and scalar evaluation keep their previous behavior. No lexer,
parser, dependencies, lockfile or public API changes. No broad compatibility
claim: exhaustive operators, captures, chains, unions/exclusions/counts,
audit serialization and host ordering are outside this increment.

§6.4 affected-object inventory: none identified. No added/modified unsafe block,
unsafe function/method, unsafe impl, contract, or FFI wrapper. The only changed
production path selects a borrowed tuple in an existing owned snapshot and
passes unchanged byte slices into existing safe macro expansion. Candidate
lifetimes, concurrency markers, operator/transform/native call inputs and
project-owned unsafe invariants are unchanged, directly and indirectly.
This inventory is not a Safety proof.
