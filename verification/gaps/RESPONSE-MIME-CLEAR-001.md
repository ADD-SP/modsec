# RESPONSE-MIME-CLEAR-001 — clear remains effective after MIME re-add

- **Category/status:** Semantic difference; fixed in this change, independent verification pending.
- **Scope:** `SecResponseBodyMimeTypesClear` applicability to phase-4 response-body processing only. Does not address response-header selectors or request policy.
- **Discovered at:** `5a1177acac9d59c8a91c4bf008221c22e86d4943`.
- **Original evidence and matrix:** Public #88 comments 7709726214, 7710330930 and follow-up 7710202708. The original native 16-case matrix varied response status/body representation; every no-clear case with phase processing intervened at 492, every clear+re-add case did not, and omitted phase processing did not intervene. The matrix's original individual rows were not preserved in the original artifact; do not interpret the summary as row-level reproducible evidence. The exact paired minimal native case below is reproducible. The original probe artifact has been recovered and its complete text/source is copied below, so reviewers need not access an artifact.
- **Pinned source:** `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`, production around lines 1709–1725 (inspect with `nl -ba /opt/modsecurity-3.0.17/src/parser/seclang-parser.yy | sed -n '1709,1725p'`). `SecResponseBodyMimeType` sets `m_set` and inserts tokens; the separate clear sets `m_set`, sets `m_clear = true`, and clears values. The marker remains distinct from an empty allow-list.
- **Exact paired native probe source (`/tmp/probe.cpp`):**
  ```cpp
  #include <modsecurity/modsecurity.h>
  #include <modsecurity/rules_set.h>
  #include <iostream>
  #include <string>
  static void run(const char* label, bool clear) {
    modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
    std::string conf = "SecRuleEngine On\nSecResponseBodyAccess On\n";
    if (clear) conf += "SecResponseBodyMimeTypesClear\n";
    conf += "SecResponseBodyMimeType text/plain\n";
    conf += "SecRule RESPONSE_BODY \"@contains BODYTOKEN883\" \"id:1883,phase:4,deny,status:403\"\n";
    int loaded = rules.load(conf.c_str());
    std::cout << label << " load=" << loaded << "\n"; if (loaded < 0) return;
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
    tx.processURI("http://example.test/","GET","1.1");
    tx.addRequestHeader("Host","example.test"); tx.processRequestHeaders();
    tx.processRequestBody(); tx.processResponseHeaders(200,"HTTP/1.1");
    tx.addResponseHeader("Content-Type","text/plain");
    const std::string body="BODYTOKEN883";
    tx.appendResponseBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
    int phase4=tx.processResponseBody(); modsecurity::ModSecurityIntervention in{};
    bool has=tx.intervention(&in);
    std::cout << label << " phase4=" << phase4 << " intervention=" << has
              << " disruptive=" << in.disruptive << " status=" << in.status << "\n";
    modsecurity::intervention::free(&in);
  }
  int main(){run("without-clear",false);run("clear-then-readd",true);}
  ```
  Build/run exactly: `g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe`. Environment: `pkg-config --modversion modsecurity` = `3.0.17`; pkg-config flags `-I/usr/local/include -L/usr/local/lib -lmodsecurity`; loaded installed public headers/library from `/usr/local`, corresponding to the local pinned v3.0.17 build. Output: `without-clear load=1`; `without-clear phase4=1 intervention=1 disruptive=1 status=403`; `clear-then-readd load=1`; `clear-then-readd phase4=1 intervention=0 disruptive=0 status=0`. This verifies intact configuration acceptance, matching phase return values, and intervention sampled immediately after the phase call. It uses public APIs only, with no instrumentation or network traffic.
- **Rust public-engine paired probe:** The checked-in Rust regression is `crates/modsec/tests/ported_phase_behaviors.rs`, test `response_mime_clear_is_sticky_and_disables_phase_four_body_processing` (and adjacent MIME allow-list tests). Re-run with `cargo test -p modsec --test ported_phase_behaviors --locked response_mime_clear_is_sticky_and_disables_phase_four_body_processing -- --exact --nocapture`. On the fixed engine, no-clear + `text/plain` + matching body returns `Outcome::Deny { status: 403, rule_id: 1883 }`; clear then re-add returns `Outcome::Continue`. Engine rule loading returns `Ok` in both branches. The Rust API exposes semantic `Outcome`, not a native integer phase return code; native public phase return code is 1 in both arms.
- **Prior main behavior:** At fixed main `5a1177acac9d59c8a91c4bf008221c22e86d4943`, clear followed by explicit MIME re-add enabled the filter and phase-4 rule execution. Existing tests incorrectly expected this after clear; corrected tests retain positive allow-list and accumulation cases without clear, and assert no phase-4 execution after clear even when MIME is re-added.
- **Implementation:** Preserve a separate clear marker; it is sticky for phase-4 applicability. MIME declarations continue to accumulate, but cannot undo an explicit clear. No MIME token special cases.
- **Scope/limits:** Synthetic GET to `example.test`, HTTP 200, ordinary `text/plain`, synthetic literal body token only. Does not establish behavior for other MIME types, selectors, response headers, request policy, or all matrix combinations. The original matrix's row inputs were not retained; only its summary is cited. Paired minimal case and source/commands/results here are complete and independently runnable.
- **Verification commands:** `cargo test -p modsec --test ported_phase_behaviors --locked`; `cargo test --workspace --locked`; `RUSTFLAGS='-D warnings' cargo build --workspace --locked`; `RUSTFLAGS='-D warnings' cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo +nightly fmt --all -- --check`.
