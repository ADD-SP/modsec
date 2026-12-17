# Public transaction observations for PR1060 apple/pear
Participating Designer author-support evidence, NOT independent review or verification.
Measured now on unmodified exported Rust endpoint e2bebfdd5f6ede0314162d8c9d5afbe1aecbe869; not the old fork or a constructed combination. Public sources: comments 7798309902 and 7798537317, retained in public-comments.json, read in full via read_discussion (next_offset null). Only new transaction outcomes were measured; no prior source-only, combined-tree or earlier witness trials repeated.

## Inputs and interfaces
Four fixed local ordinary fruit pass/log configurations: exact apple.conf and pear.conf content from public comment, LF and CRLF, terminal open-word child without final newline; closed control replaces terminal tag with tag:'plum'". Exact physical .conf files are shared by both clients; input hex/hash is in inputs/inputs.json. The parent ends with its specified newline; the child does not. One fresh local GET /fruit, HTTP/1.1 transaction per accepted load. No sockets, traffic, intervention, instrumentation, policy corpus or safety experiments.
Native: installed unmodified pkg-config modsecurity 3.0.17; runtime whoAmI in native.err, release archive SHA in versions.txt. Calls loadFromUri, processURI(uri,method,version), processRequestHeaders, public tx.m_rulesMessages/m_message/m_tags. Rust: load_file, load_with_source_and_includes and load_sources, safe Request and tx.messages(), process_request_headers. Direct child and file Include are paired; memory Include uses the same parent text and physical child and is Rust-only. Ordered text removes the Include line from the same parent and passes parent/child units; no native direct equivalent is claimed.

## Actual outcomes
All 8 paired loads accept. All native URI/header returns are 1; Rust accepted header calls return Ok(Continue), an API-specific representation, not numeric equality. Native 8 transactions; Rust 14 transactions (two ordered-open loads rejected before creating a transaction).
Messages match across all paired observations: direct [92802, pear], Include [92801, apple; 92802, pear], empty data. Tags are ordered. Parent apple tag is 6170706c65. Closed child tag is 706c756d across both endings/modes and Rust additional APIs.

Exact open child tag HEX (not invented escaping or line-ending normalization):
- LF direct: both 6e6563746172696e65220a706c756d.
- LF Include: both 6e6563746172696e65220a706c756d0a.
- CRLF direct: both 6e6563746172696e65220d0a706c756d.
- CRLF Include native: 6e6563746172696e65220d0a706c756d0d0a.
- CRLF Include Rust: 6e6563746172696e65220a706c756d0d0a.
Thus the extra final newline for Include is also present in native, NOT itself established incompatibility. However Rust loses the first CR of CRLF inside the Include tag; actual transaction tag bytes differ. Rust memory Include has the same difference.
Rust ordered text rejects both open-word children at pear.conf line 3; closed controls accept and emit both records. No native ordered-text equivalence assertion is made.

## Raw, normalization, assertions
native.raw and rust.raw retain output in execution order with exact message/tag octets as hex. normalized JSON only groups records by case basename and loading mode (removing disposable absolute root from the key); does not alter message/tag bytes or coerce return representations. Original input absolute paths remain in raw/manifest; error bytes stay hex. No nondeterministic transaction IDs/timestamps were collected.
compare.py: 8 paired cases, one tag mismatch (crlf-open/include); acceptance and message arrays equal for all 8. Measurement controls assert these actual outcomes and pass. This does NOT convert the failed CRLF tag compatibility assertion into a compatibility pass.
Initial Rust client build failed E0308 (String rather than borrowed str in ConfigSource); fixed only scratch client, rebuilt and ran successfully. Initial client/log retained. Native client build passed. Final Rust cargo run --locked -p modsec --example fruit1060, default features, offline, RUSTFLAGS=-D warnings, passed. No product test suite, Clippy, formatting or Safety checks claimed. Production checkout remains untouched and clean. No implementation commits/GitHub actions.

## Reproduction and scope
From checkout containing exact endpoint, bash /path/to/reproduce.sh creates a disposable source export, regenerates identical bytes, compiles source clients and runs both on shared files. Compare command python3 compare.py is also independently rerunnable on retained raw output. Cargo.lock retained; allowlisted versions/settings only, no full environment. Executables, build products, source export and caches excluded.
This answers the public transaction byte question only. It does not establish complete rule/log/audit equivalence, root cause, fix, old-before-to-after causality or broad compatibility. No after-fix claim. Follow-up requires a concrete exact-checkpoint request and same preserved input files.
