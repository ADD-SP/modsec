# T-3350 current-main PCRE limit comparison

## Baseline and reproduction

Tested the assigned integrated main revision `3cb466752ea054b33c1f8bca92124994db54e017` (branch `kon-swarm/.../T-3350`), unmodified before this evidence-only update. The native oracle is the installed, unmodified ModSecurity v3.0.17 API; all fixtures are local synthetic transactions and no external traffic is sent.

```sh
g++ -std=c++17 verification/gaps/evidence/pcre-limit-admission/native.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/pcre-admission-native
/tmp/pcre-admission-native > verification/gaps/evidence/pcre-limit-t3350/native.txt
cargo test -p modsec --test label_semantics --locked pcre_limits:: -- --nocapture \
  > verification/gaps/evidence/pcre-limit-t3350/rust.txt 2>&1
```

The producer is the unchanged `../pcre-limit-admission/native.cc`. It tests @rx and @rxGlobal, static and dynamic-expanded operands, configured values 0, 1000, 10,000,000, 10,000,001 and u32::MAX, and `/pear`, `/fig`, `/plum` transactions. Its trailing load probes cover malformed syntax, overflow, signs, quotes, extras, leading zeros and case variation. `native.txt` is raw stdout (72 lines); `rust.txt` is raw Cargo output for the nine selected tests. Native identifies itself as `ModSecurity v3.0.17 (Linux)`. All nine selected Rust tests passed, including boundary admission and dynamic policy propagation; existing assertions compare ordinary matching, intervention/status and captures. Inspect these raw files for each observation.

## Scope and limitation

The current code already admits the complete unsigned decimal range, preserves the configured value in ruleset metadata, and propagates policy through expanded @rx/@rxGlobal compilation. Existing regressions cover the prior 10,000,000 boundary and adjacent 10,000,001 as well as u32::MAX. Ordinary runtime observations for the above matrix agree with native.

This does **not** establish runtime enforcement semantics for adversarial/high-complexity expressions or prove that the configured value can raise the backend's default match-context ceiling. The current safe `pcre2` 0.2.11 API exposes no match-context match-limit setter (its builder exposes compile/JIT options only). Pattern `(*LIMIT_MATCH=...)` can lower a budget, but cannot raise a limit imposed by the dependency's default match context. Consequently no production change is made to imitate a raised limit: doing so safely requires a supported safe match-context API or a separately reviewed FFI/unsafe implementation, with the required independent safety evidence. Existing T-2663/T-2697 evidence records this remaining limitation. Gap remains open.

## Safety inventory

This evidence-only change adds no Rust code, FFI, unsafe object or dependency. The existing safe regex implementation and its indirectly affected dependency-owned PCRE2/JIT paths are inventoried in `../pcre-limit-dynamic/README.md` and `../pcre-limit-admission/README.md`. Those records are not independent safety clearance.
