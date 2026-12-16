# UPDATE-MSG-001: Keep `RULE:msg` declaration readback separate from updated event message

## Original and minimized counterexample

The inherited mismatch was reported by the post-merge conformance probe on public comment #7759042268, tested Rust main `5500bfd96500299f674d00ca514cbc9d8c4005fe`. The same physical input was used by Rust Engine and unmodified ModSecurity v3.0.17. The minimized fixture is `UPDATE-MSG-001.conf`:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq HEAD" "id:86700,phase:1,pass,log,setvar:tx.note=%{RULE:msg}"
SecRuleUpdateActionById 86700 "msg:'guava-message=%{REQUEST_METHOD}'"
SecRule &TX:note "@eq 1" "id:86701,phase:1,pass,log,msg:'note-present',logdata:'note=[%{TX:note}]'"
SecRule TX:note "@rx ^$" "id:86702,phase:1,pass,log,msg:'note-empty'"
SecRule TX:note "@streq guava-message=HEAD" "id:86703,phase:1,pass,log,msg:'note-guava'"
```

Input transaction: method HEAD, URI `/orchard/quince`, HTTP/1.1, Host `orchard.invalid`; no body or response; process connection, URI, Host, and request headers. The rule update follows its rule declaration.

## Cause and correction

Before correction, compilation applied `SecRuleUpdateActionById msg` by overwriting `Rule.message`. That same field supplied `RULE:msg`, so an update intended for the runtime event message leaked into declaration-time variable lookup. The correction adds a separate `action_update_message` runtime overlay. `RULE:msg` continues to read only `message`; emitted event message uses the last matching update when the rule omitted a declared message. Explicit declaration precedence, textual update order, and ordinary event message macro expansion remain intact. This is a general metadata/runtime-state separation, not fixture-specific handling.

## Before and after observations

Before (Rust main `5500bfd96500299f674d00ca514cbc9d8c4005fe`, public comment #7759042268; same fixture): event 86700 message was `guava-message=HEAD`; TX note was the nonempty string `guava-message=HEAD`; downstream 86701 had `note=[guava-message=HEAD]` and 86703 fired. Native v3.0.17 instead had 86700 message `guava-message=HEAD`, empty event data; TX note was present-empty; 86701 had `note=[]`, 86702 fired, and 86703 did not.

After (Rust current implementation and native control): TX note is present-empty; ordered events are 86700 message `guava-message=HEAD`, 86701 message `note-present` data `note=[]`, 86702 message `note-empty`; 86703 does not fire. The native public-API output was `load=4 error=` and exactly those three `message=... data=...` records. Rust permanent regression `updated_runtime_message_does_not_become_rule_msg_metadata` asserts the actual TX value, exact ordered event IDs/messages/data, including the omitted fourth event. The same existing target also retains declared-message precedence and repeated update ordering tests.

This mismatch existed on main before PR #803; it is not attributed to #803. #803's `logdata` and tag corrections remain separate and covered by their existing regressions.

## Executable sources, versions and commands

- Shared physical rules: `verification/gaps/UPDATE-MSG-001.conf` (used by Rust include_str! test and C++ client).
- Complete native client: `verification/gaps/UPDATE-MSG-001-native.cpp`; it reads the supplied file and uses public ModSecurity C++ API, no product instrumentation.
- Rust test: `crates/modsec/tests/action_update.rs`, `updated_runtime_message_does_not_become_rule_msg_metadata`.
- Official reference source/runtime: ModSecurity 3.0.17 (`pkg-config --modversion modsecurity` reported `3.0.17`; installed `/opt/modsecurity-3.0.17`, unmodified). Native archive checksum is recorded in the project mission.

Reproduce from repository root:

```sh
cargo test -p modsec --test action_update --locked updated_runtime_message_does_not_become_rule_msg_metadata
c++ -std=c++17 verification/gaps/UPDATE-MSG-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-msg-native
/tmp/update-msg-native verification/gaps/UPDATE-MSG-001.conf
```

Observed Rust focused test: 1 passed, 0 failed (26 filtered). Native compilation succeeded; native emitted three ordered records as listed above. Native stderr includes its ordinary no-log-callback diagnostic/warning with nondeterministic unique ID; event projection above omits that ID.

## No-log control and review boundary

Review #6364856750 asked whether an updated message remains observable without `log`. The paired control is `UPDATE-MSG-001-nolog.conf`, identical physical rule text except rule 86700 uses `nolog`. Unmodified native 3.0.17, with the same native client, reports only `message=note-present data=note=[]` and `message=note-empty data=`; it does not expose an event for 86700, and downstream confirms TX note is present-empty. Rust regression `nolog_updated_message_is_not_an_event_but_rule_readback_is_still_empty` asserts the same projection. Reproduction commands:

```sh
c++ -std=c++17 verification/gaps/UPDATE-MSG-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-msg-native
/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-nolog.conf
cargo test -p modsec --test action_update --locked nolog_updated_message_is_not_an_event_but_rule_readback_is_still_empty
```

Observed native stdout: `load=4 error=`, followed by the two records above. The warning callback reports 86701 and 86702; 86700 is not logged under `nolog`. Thus message updates do not create events when `nolog` suppresses them; the previous claim applies to logged events, not an event irrespective of logging controls. The `GLOBAL` changes mentioned by review are pre-existing work: the actual task fork base is `31ea36d47fb93e34157cec3e4884525aa57e32cd`; `git diff 31ea36d..HEAD` is limited to the message implementation and evidence files and contains no GLOBAL files/changes. The broader `5500bfd..HEAD` range includes unrelated GLOBAL commits already integrated before this task fork; those are not authored or modified here and were not reverted.


The no-explicit-log and default-action controls were also measured with the same native executable. For `UPDATE-MSG-001-default.conf` (rule 86700 has no `log`/`nolog` action), native stdout was exactly:

```text
load=4 error=
message=guava-message=HEAD data=
message=note-present data=note=[]
message=note-empty data=
```

This matches the explicit-`log` fixture. For `UPDATE-MSG-001-default-nolog.conf` (leading `SecDefaultAction "phase:1,pass,nolog"`, target has no explicit log action), native stdout was:

```text
load=4 error=
message=note-present data=note=[]
message=note-empty data=
```

Commands for both: `/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-default.conf` and `/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-default-nolog.conf`, with stderr retained separately; engine runtime was pkg-config ModSecurity 3.0.17. Rust test `omitted_log_uses_default_logging_and_default_nolog_suppresses_update_event` asserts both event lists and the TX value. The evidence confirms ordinary omitted-log default is observable/logged, whereas `nolog` (explicit or inherited) suppresses the updated rule event.


Repeated/split update order was independently measured on a single shared physical file `UPDATE-MSG-001-repeat-split.conf`: two updates precede rule 86710 and two follow it. Native v3.0.17 exact stdout:

```text
load=4 error=
message=post-last=HEAD data=
message=present data=note=[]
message=empty data=
```

The C++ warning record for 86710 also carried `msg "post-last=HEAD"` and empty data; 86713 did not match, since `RULE:msg` stayed present-empty rather than the pre-update text. Rust regression `repeated_split_message_updates_are_last_write_wins_but_rule_msg_stays_declared` asserts same ordered event tuples and TX value. Reproduction: `/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-repeat-split.conf`. This supplements the pre/post ordering controls already in `action_update.rs`; it establishes the stated scenario, not exhaustive permutations.

## Scope and residuals

This record covers a benign synthetic pass/log label and ordinary quoted startup update only. It does not claim exhaustive parity for all update placements, phases, audit sinks, or message transformations. No intervention, filtering, new pattern development, adversarial/vulnerability work, instrumentation, or network traffic was used. The broader #803 matrix and its limitations are recorded in public comment #7759042268 and `verification/gaps/UPDATE-LOGDATA-001/`; its logdata and tags scope remains independently distinct. No FFI, unsafe code or dependency was added.
