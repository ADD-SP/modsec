# Empty RESOURCE clear: combined participating-author evidence

AFTER exact production checkpoint: bb93cd01d9596675a1622a947f1cffac68c2848f.
BEFORE exact production checkpoint: 9830a4007c859edbdbbc566675d508d08604147f.
This is participating designer/author evidence, NOT independent review or acceptance.

The prior turn's /tmp filesystem was unavailable in this workspace. Restored the source-only BEFORE artifact f8ace849-2eb9-43ea-a4aa-ddf66d1ffd34 (SHA256 3ef938eef57a96df24964bfa9a6c59737aab909d942038086d51e3752c6acca4). Thus physical file identity across turns cannot be claimed; exact input BYTES were restored and verified against all seven original input hashes before and after execution. No regeneration or fixture edits. Within each paired measurement both clients read the same physical files, not similar copies. Native BEFORE records were preserved before rerun; newly rebuilt native output is byte-for-byte identical (cmp exit 0). This correction supersedes any assumption that /tmp files persisted across turns.

Reproduction (in a disposable evidence directory at the original /tmp/t2104-clear-evidence path if checking its absolute hash manifest):

    bash reproduce.sh /workspace bb93cd01d9596675a1622a947f1cffac68c2848f clear-after > build-after.txt 2>&1
    python3 compare-after.py
    cmp native-before.raw.tsv native.raw.tsv
    sha256sum -c input-before.sha256

reproduce.sh creates a clean detached local disposable source clone, asserts exact HEAD, adds only the public client example in that disposable clone, builds with Cargo.lock and an isolated target directory, and compiles the public C++ client against pkg-config modsecurity. Production checkout untouched. build-after.txt records successful locked dev build; versions-after.txt records only allowlisted tool/library versions, compiler flags, machine type and official source archive digest. No full test suite, Clippy, formatting or safety verification claimed.

Actual AFTER: all five configs load. Each has 14 transactions; 70/70 ordered (rule ID,message,logdata) arrays agree and 70/70 connection/headers/body phase-result pairs are successful. For absent, explicitly empty and repeated pear/empty-last bare/mixed selectors, clear now returns Ok(Continue) and subsequent read emits label-absent, agreeing with native return 1 and its messages. Previously these clear operations returned InvalidCollectionKey, then PreviousExecutionFailed, and retained plum in the next transaction. Nonempty pear, prefix, static literal and TX controls still agree. BEFORE: 58/70 matching ordered arrays, 64/70 successful phase pairs. compare.py asserts that observed BEFORE pattern; compare-after.py asserts AFTER parity. These assertions are distinct from raw observed records.

Original REPORT.md documents fixture provenance, public methods, normalization and interface limitations. Raw processURI(uri,method,version), header-add and load results remain recorded; only the comparable phase-success class is mapped. Rust KEY output is not compared with native. No intervention calls, network traffic, instrumentation, real data or security work. Finite ordinary synthetic fruit-label write/read/clear pass/log only. No general compatibility proof or claims about unrelated operations. Original fork evidence is separate; the BEFORE here is the immediately preceding clear-failure checkpoint, not workspace.base.
