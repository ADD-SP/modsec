# Native audit-action retention probe

This probe uses only synthetic ordinary fruit messages; it does not load or
execute CRS fixtures. It runs against the locally installed ModSecurity
3.0.17 C++ API and records both the RuleMessage log callback and retained
`Transaction::m_rulesMessages` entries.

From the repository root in the supplied ModSecurity development environment:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/audit-seca-retention-probe/probe.cc -o /tmp/audit_probe $(pkg-config --cflags --libs modsecurity)
/tmp/audit_probe verification/gaps/audit-seca-retention-probe/rules.conf
```

Observed `pkg-config` version: `3.0.17`.

Raw output:

```text
CALL id=10001 message=red apple save=1 noaudit=0
CALL id=10003 message=yellow plum save=1 noaudit=0
CALL id=10004 message=purple grape save=1 noaudit=0
CALL id=10006 message=plain banana save=1 noaudit=0
stored=4
STORED id=10001 message=red apple save=1 noaudit=0
STORED id=10003 message=yellow plum save=1 noaudit=0
STORED id=10004 message=purple grape save=1 noaudit=0
STORED id=10006 message=plain banana save=1 noaudit=0
```

This controlled matrix shows `auditlog` is retained, `noauditlog` is not,
`auditlog,noauditlog,auditlog` and `nolog,auditlog` are retained, while
`auditlog,nolog` suppresses and an action with no audit directive is retained.
The shown four callback/stored entries agree. This probe invokes request
phases through logging; it does not establish phase-5 rule behavior or
inherited `SecDefaultAction` behavior. Those are covered only by the Rust
public Engine regression, not claimed as native comparison here.
