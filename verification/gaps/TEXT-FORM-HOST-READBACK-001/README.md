# Ordinary enabled text-field host readback

Pinned main: `029c38c1a8ea14c5784d2d21f04437e06ff6f96d`. Fresh synthetic
in-memory text-only fields; `SecRequestBodyAccess On`, engine On, audit Off,
pass/log rules. No network traffic, uploads, malformed input, instrumentation,
official-suite inputs, or old artifacts. Native: installed unmodified ModSecurity
3.0.17 (`pkg-config --modversion modsecurity` and public `whoAmI()` both verified).
Release archive SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Compilers: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1
(3acc79c0c 2026-11-05), g++ Debian 14.2.0-19. Inherited Cargo flags, offline,
locked dependencies; no overrides or dependency changes.

## Result

**No host name-readback API gap for this scope.** Existing
`Transaction::request_body_arguments()` exposes `OwnedArgument::name.as_bytes()`
and `value.as_bytes()`. Its old Rustdoc incorrectly described URL-encoded only.
The host slice preserves `mint=green, sage=, mint=fresh` in order and with both
mint occurrences. It is absent before body processing and in a fresh no-body
transaction; survives phases 2, 3 and 5; index 1's raw part headers are available,
index 3 is absent. Three sequential transactions reuse one ruleset: body, no body,
body. Host assertions pass throughout. No redundant API was added.

`exact` records agree on **48 ordered messages**. Official public rules expose
bare/keyed MULTIPART_NAME counts and names, ARGS_POST_NAMES, ARGS_POST:mint,
and retained bare/keyed name macros, in phases 1/2/3/5. Exact name matching avoids
conflating rule candidate selection with host slice order. Native public phase
calls returned 1; Rust returned Continue. Native messages are read through public
`m_rulesMessages`; a public log callback discards the separate default log channel.
Native has no asserted equivalent of the Rust convenience slice. Host order is a
Rust API observation, not an assertion of native internal or collection order.

## Separate reduced ordinary rule difference

`original` uses all-matching `@rx .*` on name collections. Its 48 messages have
12 differences: native MATCHED_VAR is `sage`, Rust is `mint` for bare
MULTIPART_NAME and ARGS_POST_NAMES in phases 2/3/5 on both body transactions.
All other messages agree. Native original output reproduced identically on a
second process execution (`repeat.native.stdout`).

`reduced` keeps only two fields (`mint=green`, `sage=`) and one phase-2
MULTIPART_NAME rule. Native emits `selected=[sage]`; Rust emits
`selected=[mint]` on both body transactions; neither emits on the no-body control.
The same reduced observations reproduced in the retained reproduction run.
Root cause uninvestigated; not a host readback failure, not attributed to #1224.
See `NAME-ALL-MATCH-PROJECTION-001.md`. No production fix is attempted here.

## Reproduction and scope

From repository root:

```sh
sh verification/gaps/TEXT-FORM-HOST-READBACK-001/reproduce.sh exact
sh verification/gaps/TEXT-FORM-HOST-READBACK-001/reproduce.sh original
sh verification/gaps/TEXT-FORM-HOST-READBACK-001/reproduce.sh reduced
cargo test -p modsec --test request_body_contracts --locked multipart_names
cargo test -p modsec --doc --locked request_body_arguments
```

Script checks each engine against retained raw output; exact additionally checks
cross-engine equality. It creates only known local example/evidence paths and
removes the temporary Rust example. Sources, full input and reduced input are
retained beside this report. `original.generate.py` constructs the original input.
The original adapter initially used an unsupported regex count operator and
omitted a native header; after switching count rules to numeric `@ge 0` and adding
`rule_message.h`, both clients loaded/executed normally. Initial adapter failures
are not engine findings. No normalization of message output is applied.

Existing public #1224 comment #7820384899 independently confirms its original
On-access projection scope on main `a22b9436d463fe9cc5e6675b9a810b471bf0cc52`.
That comment's unsupported *selector* readback limitation does not mean names
are unavailable through the existing typed argument API. Its adjacent
disabled-access observation remains unresolved metadata only: not executed,
investigated, or changed here. These fresh results do not close that observation,
prove complete multipart compatibility, or replace independent review.
No direct or indirect §6.4 unsafe objects are affected: Rustdoc, safe-API tests
and evidence only; production function bodies, contracts and dependencies unchanged.
