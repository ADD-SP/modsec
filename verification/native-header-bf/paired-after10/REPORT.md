# T-2157 participating author BEFORE evidence

This is participating engineering evidence, not independent verification. Measured Rust source is clean disposable clone at task workspace.base d0e1cfae0696ec72e3d2fa467a9e14558c858eac. Only a scratch example client was added. Product workspace untouched.

20 transactions: four selected part sets ABZ, AFZ, ABFZ, AZ; five fixed rows per set. Both clients read the exact same physical .conf and .tsv files under inputs/. Rules are ordinary synthetic fruit pass/log only. Addresses are supplied documentation-only synthetic context. No intervention calls, network, corpus, instrumentation, or security tests. No public PR was cited, so no external example is claimed reproduced.

Installed public v3.0.17 accepts every rules file (load result 2 counts the rules), phase APIs return 1; Rust accepts all and all phases return Continue. tx.m_rulesMessages and tx.messages() both yield X-Fruit apple for the four GET rows and X-Fruit peach for POST. Raw native stdout also retains existing default server log output.

Native B emits METHOD URI HTTP/version, each attached header in original insertion order including repeats, then a blank line. F emits supplied protocol and numeric status separated by one space (no reason phrase), then ordered headers and a blank line. Changed POST/URI/protocol/status/labels are reflected. Empty attached headers and absent header attachment are observably indistinguishable in native; Rust distinguishes availability as host input, but baseline serialization does not reach it. Fresh apple row reproduces payload without earlier changed labels leaking.

BEFORE Rust both serializers reject ABZ and ABFZ as UnsupportedSection(B), AFZ as UnsupportedSection(F), for all rows. AZ serial emits bytes and matches native after narrowly normalizing boundary and bracketed timestamp. Text API has its separate documented framing contract, not whole native byte equality. Baseline comparison.json captures raw-normalized serial records and error outcome; raw text remains in raw/.

Framing observation: Native A followed by B or F has no intervening blank line; Native AZ has a blank line after A. Both B and F payloads terminate in two LF bytes. These observations are finite, not a claim covering other parts or formats.

Normalization only replaces random native boundary with BOUNDARY and bracketed A timestamp with HOST-TIMESTAMP; transaction IDs and association, all payload values, header order, and whitespace remain. Native repeated generated boundaries across separate executable invocations are not interpreted as transaction identity. Raw originals remain unchanged.

Reproduction: source native.cpp, rust.rs, make.py (creates fixed inputs), compare.py, reproduce.sh. Original compile used CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example paired_headers --manifest-path /tmp/t2157-paired/before-src/Cargo.toml; example binary invoked with config, TSV and stage/parts output directory. reproduce.sh documents portable dedicated target variant. Reference compile uses c++ -std=c++17 and pkg-config modsecurity. Versions, pkg flags, source tar checksum, OS/architecture only are in environment.txt; no process environment was collected. Build passed; no product tests, Clippy or formatting claims are made.

Limitations: finite ordinary labels; supplied start-line facts only; no missing method/protocol/status experiment, body, audit H, routing, sink, other formats, rule execution changes or unsafe assessment. AFTER pending exact author checkpoint request. All physical inputs, sources, raw outputs and normalized records retained at /tmp/t2157-paired across turns. Source-only evidence archive excludes binaries, target and source checkout.
