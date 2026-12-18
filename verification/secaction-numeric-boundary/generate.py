"""Bounded ordinary source-framing controls; no security inputs."""
import pathlib
import sys
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
# Preserve the exact original numbered source inputs.
import subprocess
subprocess.run([sys.executable, 'verification/mixed-numeric-projection/generate.py', str(out)], check=True)
for p in out.glob('mixed-*.conf'):
    if not 150 <= int(p.stem.split('-')[1]) <= 155:
        p.unlink()
for kind, directive in [('action', 'SecAction'), ('rule', 'SecRule REQUEST_METHOD "@streq HEAD"')]:
    for field, operand in [('accuracy', '9'), ('maturity', '-2')]:
        for suffix, tail in [
            ('same-quoted', ",msg:'pear'\"\n"),
            ('later-quoted', '\"\nSecAction "id:252102,phase:1,pass,msg:\'pear\'"\n'),
            ('comment', '\"\n# pear\n'),
            ('bare', '\"\nSecAction "id:252102,phase:1,deny,status:418,setvar:tx.fruit=pear,msg:pear"\n'),
        ]:
            source = 'SecRuleEngine On\nSecAuditEngine Off\n' + directive + ' "id:252101,phase:1,pass,log,msg:\'apple\',setvar:tx.fruit=apple,' + field + ':' + operand + tail
            (out / f'{kind}-{field}-{suffix}.conf').write_text(source)
