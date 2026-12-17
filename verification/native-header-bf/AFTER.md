# T-2157 participating paired evidence: first AFTER

Author-side participating evidence, NOT independent review or verification. Product untouched.

Endpoints: BEFORE d0e1cfae0696ec72e3d2fa467a9e14558c858eac (actual task workspace.base); AFTER a94cd965fa6776ce34ea22b2f3e6c7f63402d400. Reference is the earlier measured installed unmodified ModSecurity 3.0.17 public API. Native measurements were not repeated for packaging or AFTER. BEFORE originals are in REPORT.md, environment.txt, before-comparison.json and raw/native-* / raw/rust-before-*. AFTER Rust sources were cloned locally into after-src, checked out detached at exact requested SHA and compiled from unchanged preserved rust.rs client with locked dependencies. No product changes, instrumentation or implementation commits.

Physical continuity limitation: /tmp was reset between turns. Restored from immutable source/raw archive a3d81734-0826-469f-954e-330138892615, SHA256 05cd99b06d4d99d6747c906b3313a1be0074146671a1a3c5695648c543d1bc99. These are byte-identical restored inputs, NOT the original physical inodes. Within this restored run both public client invocations refer to the same physical config/TSV paths as reproduction describes. Header arrays are explicitly fixed in each client source (identical label/order choices), not loaded from TSV. The shared physical rules and transaction TSV are unchanged.

Observed AFTER: all four files load; all 20 transaction rows return Continue in each called phase. Messages remain apple for GET and peach for POST. ABZ produces bytes on all five rows. AFZ and ABFZ produce bytes on four attached-header rows and typed MissingSectionFacts(F) on the missing-attachment row. Text bytes carry ordered B/F payload values but omit the B/F marker lines. Serial bytes contain only A/Z, omitting selected B/F payloads and markers. Thus all 15 B/F-selected comparisons differ from reference (13 emitted mismatching records plus 2 explicit bounded-context errors); AZ controls match 5/5. Selected B/F payload equality is 0/15; compare.py's five true selected_payloads_equal values are AZ vacuous empty-section comparisons, not B/F successes. Empty attached header rows serialize, but still omit Serial B/F sections. Changed method/URI/protocol/status/labels appear in text, not Serial. Fresh row reproduces first row values with its distinct transaction ID, no prior changed-label leak.

Assertions vs behavior: after-comparison.json is actual normalized byte comparison, not a claim that all behavioral assertions passed. Whole Serial byte equality is 5/20. Missing F is an explicit bounded API error, not silently treated as equivalent to native output. No whole-text/native equality is claimed because text has a separate framing contract. Normalization inherited from compare.py changes only boundaries and bracketed timestamps; preserves IDs, payloads, ordering and whitespace. Raw native and Rust files remain intact.

Actual AFTER commands (from /tmp/t2157-paired):

    git clone --quiet --no-hardlinks /workspace after-src
    git -C after-src checkout --quiet --detach a94cd965fa6776ce34ea22b2f3e6c7f63402d400
    git -C after-src rev-parse HEAD
    mkdir -p after-src/crates/modsec/examples
    cp rust.rs after-src/crates/modsec/examples/paired_headers.rs
    CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example paired_headers --manifest-path /tmp/t2157-paired/after-src/Cargo.toml > raw/rust-after-build.log 2>&1
    for parts in ABZ AFZ ABFZ AZ; do
      mkdir -p raw/after-$parts
      /workspace/target/debug/examples/paired_headers inputs/$parts.conf inputs/transactions.tsv raw/after-$parts > raw/rust-after-$parts.txt 2>&1
    done
    python3 compare.py after

Build: passed, stable dev profile locked dependencies; public client compiled and 20 rows executed. Tests, Clippy, formatting: not run by Designer (not product quality claims). Reproduce native from source with reproduce.sh's first commands if independently repeating; original raw reference observations reused here. Use any clean checkout path at exact endpoint and dedicated CARGO_TARGET_DIR if desired; adjust executable path accordingly. Existing reproduce.sh defaults rerun native deliberately and uses dedicated target. No full environment collection: allowlisted versions, pkg-config flags, architecture and input hashes only in after-environment.txt.

Limits: finite local ordinary pass/log fruit inputs, supplied synthetic context, no network, corpus, security research, intervention calls, body, other formats or unsafe assessment. No cited public PR at measurement request. Changes beyond exact endpoint not measured. Findings sent directly to author; correction requires a new concrete checkpoint request.
