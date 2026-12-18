# Current main 8dc3adb composition

Exact tested merge a4a1800f64b48ea75d7495aa4ef5559bc57337ee integrates main
8dc3adb58cf80f21294495814787e83016c6e4a9. The actual textual conflict was
the message_logging module registration: both server_text and terminal_revision
modules are retained. lib.rs merged automatically; terminal revision semantics,
server rendering and all earlier originals/evidence remain, without choosing
one side over the other.

Job job-0000000000005101, locked/offline inherited configuration:
message_logging314 PASS; default_action_groups81 PASS (2 existing ignored,
not credited); replay12 PASS; Python69 known-answer/negative/fault controls PASS;
workspace including section2.1 and doctests PASS; workspace all-targets Clippy
-D warnings PASS; nightly fmt PASS. Commands, versions and individual outcomes
are in checks.tar.gz, artifact cc2a1624-4812-4688-872c-2dae7ed7d7bb,
SHA256 560c92dc86172c061b55ff4261b413c3e4d7d8a2ef8df3aa1d6c6a62ee476bb8.
Original server native6/Rust5+1 existing debug failure (exit1); audit native8/Rust8
(exit0). Both full inventories preserve780 records, raw original pairs and
unchanged assertions. Holds are not passes; comparisons remain partial.

Clean=true container f8d0dc2c at the exact merge: target initially absent,
no preheat/shared sccache. Locked offline affected build PASS17.32s using only
existing local public registry cache/index supply. Both affected crates also
pass cargo rustc --locked -- -D warnings (no replacement of RUSTFLAGS).
Recipe: ../main1411/clean-build.md and public comment7839630950. Build log:
artifact dc654bbc-7048-47f6-add3-0d55b7128459, SHA256
2d37a82952c4074745101ab70c35dfc6965ad6f593a0909aef1d19cf0c2bb3a6.

No own dependency/lockfile or unsafe addition. Current-main direct/indirect
safety scope still requires independent assessment. Runtime/body-parser,
intervention and arbitrary operator/chain records remain excluded. No gap
closure; section2.2 NOT met. This evidence-only follow-up reuses identical
tested code; independent review/safety/merge gates requested, not self-approved.
