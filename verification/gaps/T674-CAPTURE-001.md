# T674-CAPTURE-001: ordinary capture ownership in chained rules

- Category: semantic difference (capture visibility / ownership).
- Status: confirmed native behavior; Rust implementation pending this PR.
- Affected scope: `capture` action on the final matching member of a chained rule; this record does not assert behavior for other chain-member capture placements.
- Reference: unmodified local libmodsecurity v3.0.17, queried through its C++ API. Probe source, rules, and raw paired output are in `evidence/T674/`.
- Conditions: synthetic fruit labels only; phase 1; starter X-Starter is `apple`, intermediate TX:1 must equal `apple`, child X-Child is `plum`; child stores TX.1 and independently checks TX.child in a later ordinary rule. Child capture is the sole paired change.
- Native observation: without capture on child id 9902 does not fire (no intervention); with child capture it fires with intervention status 451. Probe output includes controls (plum/plum, apple/apple, apple/pear); only apple/plum with explicit child capture intervenes. Native load reports 2.
- Interpretation: the matched child's capture is published to TX:1 so its subsequent ordinary TX:1 match succeeds. The starter's capture does not provide the child's distinct `plum` value. This does not establish whether an earlier capture remains available after a later failed chain link; that case remains untested.
- Reproduction: compile `native-probe.cpp` using C++17 against the installed ModSecurity headers/library and run it with the local v3.0.17 runtime. It writes the paired rules to `/tmp/capture-probe.conf`; run from a writable directory. No external traffic.
- Evidence limitations: these outputs were produced by the saved probe in the prior native run. They do not include a separately recorded compiler command/version or full native package metadata. They are a bounded synthetic observation, not a general compatibility claim.
