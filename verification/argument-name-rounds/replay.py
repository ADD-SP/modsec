"""Deterministic isolated public-API name-round comparison; retain every stream."""
import argparse
import json
import pathlib
import subprocess
def equivalent(native, rust, exits):
    """Compare only complete successful executions, never equal missing output."""
    return (all(x == 0 for x in exits.values())
            and native == rust and native.startswith(b'LOAD\tOK\n')
            and sum(line.startswith(b'STAGE\t') for line in native.splitlines()) == 10)

p = argparse.ArgumentParser()
for arg in ('native', 'rust', 'out'):
    p.add_argument('--' + arg, required=True)
a = p.parse_args()
out = pathlib.Path(a.out)
out.mkdir(parents=True, exist_ok=False)
rows = []
for family in ('ARGS_GET_NAMES', 'ARGS_POST_NAMES', 'ARGS_NAMES'):
    for name, uri, body, transforms, operator in (
        ('unchanged', '/grove?aster=pear', 'birch=plum', 'lowercase', '@rx ^(aster|birch)$'),
        ('changed', '/grove?ASTER=pear', 'BIRCH=plum', 'lowercase', '@rx ^(aster|birch)$'),
        ('return', '/grove?aster=pear', 'birch=plum', 'lowercase,t:uppercase,t:lowercase', '@rx .'),
        ('duplicates', '/grove?aster=pear&aster=pear', 'birch=plum&birch=plum', 'lowercase', '@rx .'),
        ('empty', '/grove', '', 'lowercase', '@rx .'),
        ('nonmatch', '/grove?cedar=pear', 'cedar=plum', 'lowercase', '@rx ^(aster|birch)$'),
        ('negative', '/grove?aster=pear', 'birch=plum', 'lowercase', '!@rx ^cedar$'),
    ):
        case = family + '-' + name
        conf = out / (case + '.conf')
        conf.write_text('SecRuleEngine On\n' + f'SecRule {family} "{operator}" "id:288201,phase:2,pass,log,multiMatch,t:none,t:{transforms},msg:round,setvar:tx.hits=+1,logdata:\'%{{tx.hits}}|%{{MATCHED_VAR}}|%{{MATCHED_VAR_NAME}}\'"\n' + 'SecAction "id:288202,phase:2,pass,log,msg:later,logdata:\'%{tx.hits}|%{MATCHED_VAR}|%{MATCHED_VAR_NAME}\'"\n')
        streams = {}
        exits = {}
        for side in ('native', 'rust'):
            cmd = [getattr(a, side), str(conf), uri, body]
            r = subprocess.run(cmd, capture_output=True, check=False)
            for stream in ('stdout', 'stderr'):
                (out / (case + '.' + side + '.' + stream)).write_bytes(getattr(r, stream))
            streams[side] = r.stdout
            exits[side] = r.returncode
        rows.append(dict(case=case, uri=uri, body=body, exits=exits, equal=equivalent(streams['native'], streams['rust'], exits)))
(out / 'results.json').write_text(json.dumps(rows, indent=2) + '\n')
print('equal', sum(r['equal'] for r in rows), '/', len(rows))
for row in rows:
    if not row['equal']:
        print('DIFFERENT', row['case'])
