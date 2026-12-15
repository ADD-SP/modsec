# T-553 author-side design evidence (not independent verification)

Read public PR #320 comments 7721712636 and correction 7721723555. No repository changes, instrumentation, logs, external traffic or GitHub writes. C++17 uses installed public headers and pkg-config modsecurity. Server callback discards all payloads; SecAuditEngine Off; processLogging never called. Only public Transaction::m_rulesMessages observations printed. GET /synthetic, synthetic loopback connection metadata; no network I/O. Runtime ModSecurity v3.0.17 (Linux), pkg-config 3.0.17; archive checksum matches mission. See environment.txt for compiler, linking and archive evidence.

Run bash run.sh then bash supplement.sh (sources currently located at /tmp/severity-precedence-1300; adapt cd if restoring elsewhere). Every exact rule string and actual load/phase/message result is in *results.txt.

## Actual results

Primary matrix: 32 cases, 2 original message states x 2 severity states x BEFORE/AFTER placement x 4 update modes. All accepted (load=2,error empty); connection/URI/request-headers returned 1; two ordered messages in every case. Adjacent pear/severity6/tag lemon remained unchanged. Missing-ID 42399 updates accepted without changing either message.

No observed BEFORE/AFTER distinction. Original explicit severity4 remained 4 after single CRITICAL, repeated WARNING/NOTICE/CRITICAL, or reversed CRITICAL/NOTICE/WARNING. Omitted original severity: baseline0; single CRITICAL2; repeated final CRITICAL2; reversed final WARNING4. Thus these observations support explicit original severity precedence, and last severity update when original severity omitted; NOT blanket post-declaration suppression.

Original explicit apple message remained apple in all cases. When omitted originally: baseline empty; single plum; repeated final grape; reversed final plum. Message precedence therefore matches explicit-original versus missing-original distinction in this matrix.

Original orchard tag preserved throughout. Added update tags appended in directive order: single peach; repeated peach,cherry; reversed cherry,peach. This supplies observable evidence updates were processed even when original explicit severity/message stayed unchanged. Tag-update support is an adjacent observation, not a request to broaden the assigned fix.

Boundary matrix: 64 cases, original severity omitted (-1 in case header), explicit0, explicit4, explicit7. Same message/placement/update dimensions. All load/phase results successful. Explicit0 remained0, explicit4 remained4, explicit7 remained7 for all modes; omitted-original results match primary matrix. Explicit0 MUST NOT be treated as missing solely because native no-severity record also prints0. 32 cases overlap primary matrix; these are directed experiments, not random-case counts.

correction.cpp reproduces original corrected sequence and original action order, with only SecAuditEngine Off added to prevent audit output. Target apple severity4/tag orchard; adjacent pear severity4; updates WARNING, msg plum+numeric4, CRITICAL, missing-ID CRITICAL. Actual target apple/severity4/tag orchard, adjacent pear/severity4/no tags. load2/error empty, all phase returns1, two messages. Confirms public correction with discriminating 4 vs final2.

## Design implication / limits

For ordinary tested rules, retain original explicit severity (including0); use last update severity only when original severity absent. Treat message similarly per these tests; updates cannot be globally ignored based on declaration position. These are native author-side design observations, not a Rust paired comparison, independent verification, safety finding, approval or parity proof. No chain/default-severity/phase/log behavior claim. No source inspection used to infer outcomes.
