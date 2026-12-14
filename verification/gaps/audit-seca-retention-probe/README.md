# Native audit-action retention probe

This uses synthetic ordinary fruit messages only; no CRS fixture is modified
or executed. It records both the v3.0.17 RuleMessage callback and retained
`Transaction::m_rulesMessages` entries.

Reproduce in the supplied ModSecurity development environment:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/audit-seca-retention-probe/probe.cc -o /tmp/audit_probe $(pkg-config --cflags --libs modsecurity)
/tmp/audit_probe verification/gaps/audit-seca-retention-probe/rules.conf
/tmp/audit_probe verification/gaps/audit-seca-retention-probe/default-auditlog.conf
/tmp/audit_probe verification/gaps/audit-seca-retention-probe/default-noauditlog.conf
```

Version output: `3.0.17`. Base matrix raw output:

```text
CALL id=811 message=plain apple save=1 noaudit=0
CALL id=804 message=red apple save=1 noaudit=0
CALL id=806 message=yellow plum save=1 noaudit=0
CALL id=807 message=hidden fruit save=1 noaudit=0
CALL id=809 message=phase five fruit save=1 noaudit=0
stored=5
STORED id=811 message=plain apple save=1 noaudit=0
STORED id=804 message=red apple save=1 noaudit=0
STORED id=806 message=yellow plum save=1 noaudit=0
STORED id=807 message=hidden fruit save=1 noaudit=0
STORED id=809 message=phase five fruit save=1 noaudit=0
```

Therefore explicit `auditlog` (804), repeated
`auditlog,noauditlog,auditlog` (806), `nolog,auditlog` (807), and phase-5
`auditlog` (809) are observed. The no-audit-action baseline (811) is also
retained. Explicit `noauditlog` (805), phase-5
`noauditlog` (808), and `auditlog,nolog` (810) do not reach callback or
stored list; the trailing `nolog` suppression (810) is also absent.

Default-action output:

```text
CALL id=812 message=default cherry save=1 noaudit=0
stored=1
STORED id=812 message=default cherry save=1 noaudit=0
stored=0
```

These observations show default `auditlog` inherits retention and default
`noauditlog` suppresses the inherited SecRule message. Action order and
retention observed here are aligned with the Rust public Engine regression.
The C++ probe executes one synthetic GET request through request and logging
phases; its fixed output contains only the fruit-bearing rules above.

## Intact CRS first-load measurements (load only)

These use the intact checkout and load only; no CRS regression fixture is
modified or executed. Rust public-loader command:

```sh
cargo test -p modsec --test crs_startup_syntax public_loader_smoke_for_intact_setup_and_lexically_included_rules -- --ignored --nocapture 2>&1 | grep -E 'public Engine|scope:|RESPONSE-980|first actual|individual intact|test result|panicked|error:'
```

Observed selected output:

```text
scope: intact setup plus lexical rules/*.conf expansion
intact RESPONSE-980-CORRELATION.conf: loaded
first actual load error: /opt/owasp-crs-4.31.0/rules/REQUEST-999-COMMON-EXCEPTIONS-AFTER.conf: line 26: SecRuleUpdateTargetById syntax is recognized but target updates are not implemented
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.41s
```

The complete test also reports two individual intact-file outcomes: the
REQUEST-901 file fails at line 440 on unsupported `chain`; REQUEST-911 fails
at line 28 on unsupported `chain`. Intact RESPONSE-980 loads successfully
on the Rust public loader. Setup plus lexically included `rules/*.conf`
stops at the REQUEST-999 target-update error above. This corrects earlier
unverified claims of RESPONSE-980 rejection or a different first combined
failure.

Native load-only command (the probe exits directly after successful load):

```sh
printf 'Include /opt/owasp-crs-4.31.0/rules/RESPONSE-980-CORRELATION.conf\n' >/tmp/response-native.conf
/tmp/audit_probe /tmp/response-native.conf load-only
cat >/tmp/crs-native.conf <<'CONF'
Include /opt/owasp-crs-4.31.0/crs-setup.conf.example
Include /opt/owasp-crs-4.31.0/rules/*.conf
CONF
/tmp/audit_probe /tmp/crs-native.conf load-only
```

Raw output in command order:

```text
loaded=1
loaded=1
```

The native loader accepted intact RESPONSE-980 and setup plus all 27 rule
files. These commands do not create transactions or execute rules.
