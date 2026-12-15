# Identifier and phase keyword spelling

For ordinary `SecRule` and `SecAction` statements, the built-in identification and phase action names (`id` and `phase`) are recognized without ASCII case sensitivity. This applies only to those keyword names; values are not rewritten. For example, `iD:93101,pHaSe:1,pass,log,msg:'Apple-ID-PHASE'` retains the message exactly as written. Unrecognized names such as `PHASEX` remain errors. This behavior does not imply case-insensitivity for other action names.

The compatibility fixture and measured v3.0.17 outcomes are documented in `verification/gaps/IDENTIFIER-PHASE-CASE-001.md`.
