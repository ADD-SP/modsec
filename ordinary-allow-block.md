# Ordinary allow and executable block

Rules can use allow, allow:request or allow:phase. These are flow actions,
not deny interventions: they skip subsequent rules in the current phase.
Bare allow also skips later phases except logging; request scope skips
request phases; phase scope resumes in the next phase. The decision is local
to one transaction. DetectionOnly ignores allow; Off does not evaluate rules.

Example:

    SecRuleEngine On
    SecRule REQUEST_METHOD "@streq GET" "id:71001,phase:1,allow:request,log,msg:'allowed'"
    SecRule REQUEST_METHOD "@streq GET" "id:71002,phase:3,deny,status:418"

Default block is a marker, not a complete disruptive default.
SecDefaultAction "phase:1,block,deny,status:400,log" is executable;
block without a real disruptive action rejects. Rules must explicitly use block
to execute that default. An ordinary matching rule without disruption does
not implicitly deny. SecAction supports ordinary allow, deny, block and status.

Invalid allow parameters return a typed Syntax LoadError.
This slice does not claim complete ModSecurity compatibility:
default allow, unimplemented action updates, multiple disruptive defaults, ctl On/Off,
complete log streams, and unmeasured phase/body/chain combinations are HELD.
See verification/gaps/evidence/T2785/REPORT.md for inputs, commands, measured
results and limits; Gap closure requires independent verification.

## Supplying request inputs to the evidence example

`action_flow_probe` reads local rule files, not native transaction frames. Its
backward-compatible defaults are `GET /path1?key=value`; a rule containing POST
does not make the request POST. Every run now prints the effective method and
URI. Supply both explicitly for a comparison, for example:

```sh
cargo run -p modsec --example action_flow_probe --locked -- \
  --method POST --uri /ordinary verification/gaps/evidence/T2821/original/hit.conf
```

The matching request denies with status 418; `--method GET` continues and emits
`after`. The public #1339 report accidentally compared different request inputs;
see `verification/gaps/evidence/T2821/REPORT.md` for preserved originals,
current paired results and limitations. This is not a general parity claim.

## Load-time action replacement

`SecRuleUpdateActionById` accepts `allow`, `allow:phase`, `allow:request`,
`pass`, and bounded `redirect` updates. Updates suppress the declared disruption
(including executable `block`) while preserving non-disruptive effects. Updates
are accumulated in source order: later allow replaces the scope; pass cancels a
pending redirect without clearing an earlier allow. Updates apply regardless of
their position relative to the declaration. Ordinary redirect admission is unchanged.

Flow updates combined with `ctl:ruleEngine` remain typed Unsupported load errors.
Other unimplemented update actions remain errors rather than silently ignored.
The redirect-then-pass message classification still differs from native. See
`verification/gaps/evidence/T2839/REPORT.md` for measured scope and open residuals.
