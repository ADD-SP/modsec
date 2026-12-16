# T1915 native characterization evidence

`T1915-native.tar.gz` preserves the participating native source, synthetic fixtures, exact commands, raw outputs, and normalized observations. Archive SHA-256: `252a48a91f6cf86c530d710a52e55e52bc49184c31e88d0644a21c7fe131d7b7`.

The native client was built against unmodified ModSecurity v3.0.17 (`g++ -std=c++17 -Wall -Wextra -pedantic native.cpp $(pkg-config --cflags --libs modsecurity) -o native`); run `python3 run.py > summary.txt` and `python3 validate.py` from the extracted `t1915` directory. The archive records 62 executions (61 accepted), 297 fresh transactions and 1,485 phase snapshots. These are local benign synthetic fruit labels only; no live traffic or instrumentation.

For exact public late-p2-minimal fixture, the joined configuration load reports 2 rules; split files load 1 rule each. Native observations show the omitted-action rule executes with implicit phase 1 behavior (lowercase `pomelo` matches in phase 1); phase-two lowercase is not applied there. The archived Rust test/source is in `tests/default_action_crs.rs`; PR #955 documents the Rust targeted test/build/test/clippy/format outcomes on head `ab1ddecea8dd91a1f2f722c40baccb38f271d730`.

The archive states its provenance and distinguishes the public exact four-line minimized case from newly constructed variations. It does not contain a Rust-versus-native paired executable run. It does not claim closure of `T1906-NO-DEFAULT-LOAD-001`, `T1906-SPLIT-DUPLICATE-LOAD-001`, or `T1906-COMPOSED-SCOPE-001`, nor the separate #942/#949 scopes. Original public archive `b66cff2a-5ac2-4dbc-b1a9-5804947f14e9` was inaccessible to this assignment; unprovided §5.5 original cases therefore cannot be claimed reproduced.
