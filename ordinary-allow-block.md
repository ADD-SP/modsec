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
default allow, action updates, multiple disruptive defaults, ctl On/Off,
complete log streams, and unmeasured phase/body/chain combinations are HELD.
See verification/gaps/evidence/T2785/REPORT.md for inputs, commands, measured
results and limits; Gap closure requires independent verification.
