"""Local synthetic public-API comparison; preserve complete ordered streams."""
import argparse
import json
from pathlib import Path
import subprocess


def equivalent(native, rust, exits):
    return (all(code == 0 for code in exits.values()) and native == rust
            and native.startswith(b'LOAD\tOK\n')
            and [line for line in native.splitlines() if line.startswith(b'STAGE\t')]
            == [f'STAGE\t{i}\t{p}\t1\t0\t0\t200'.encode()
                for i in range(2) for p in range(1, 6)])


def cases():
    for selector in ('ARGS', 'ARGS:fern', 'ARGS_GET:fern', 'ARGS_POST:fern', 'ARGS_NAMES'):
        for shape, uri, body in (
            ('query', '/meadow?fern=clover', ''),
            ('body', '/meadow', 'fern=clover'),
            ('duplicate', '/meadow?fern=clover&fern=clover', 'fern=clover'),
            ('mixed', '/meadow?fern=Clover', 'fern=CLOVER'),
            ('empty', '/meadow?fern=', 'fern='),
            ('missing', '/meadow', ''),
        ):
            for transform in ('lowercase', 'uppercase', 'lowercase,t:uppercase,t:lowercase',
                              'trim,t:lowercase,t:trim', 'lowercase,t:none,t:uppercase'):
                yield selector, shape, uri, body, transform
    # Native reports application independently of byte equality. These distinguish
    # an application-aware repair from unconditional adjacent-byte deduplication.
    for transform, value in (('length', '1'), ('parityZero7bit', 'clover'),
                             ('cmdLine', 'CLOVER'), ('compressWhitespace', 'clover%09leaf'),
                             ('cmdLine,t:uppercase', 'CLOVER')):
        yield 'ARGS:fern', 'reported', '/meadow?fern=' + value, '', transform


def main():
    p = argparse.ArgumentParser()
    for arg in ('native', 'rust', 'out'):
        p.add_argument('--' + arg, required=True)
    a = p.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=False)
    rows = []
    for i, (selector, shape, uri, body, transform) in enumerate(cases()):
        case = f'case-{i:03}'
        conf = out / (case + '.conf')
        # A later witness verifies TX effects/capture; host readback is separately
        # retained on stderr, not treated as a native public collection API.
        conf.write_text('SecRuleEngine On\nSecRequestBodyAccess On\n' +
            f'SecRule {selector} "@rx ^(.*)$" "id:291701,phase:2,pass,log,capture,multiMatch,t:none,t:{transform},msg:round,setvar:tx.hits=+1,logdata:\'%{{tx.hits}}|%{{MATCHED_VAR}}|%{{TX.1}}\'"\n' +
            'SecAction "id:291702,phase:2,pass,log,msg:later,logdata:\'%{tx.hits}|%{TX.0}|%{TX.1}\'"\n')
        streams, exits = {}, {}
        for side in ('native', 'rust'):
            result = subprocess.run([getattr(a, side), str(conf), uri, body], capture_output=True, check=False)
            for stream in ('stdout', 'stderr'):
                (out / f'{case}.{side}.{stream}').write_bytes(getattr(result, stream))
            streams[side], exits[side] = result.stdout, result.returncode
        rows.append(dict(case=case, selector=selector, shape=shape, uri=uri, body=body,
                         transform=transform, exits=exits,
                         equal=equivalent(streams['native'], streams['rust'], exits)))
    # Exact reduced public discrepancy, independently executed at this revision.
    case = 'minimal'
    conf = out / (case + '.conf')
    conf.write_text('SecRuleEngine On\nSecRule ARGS:cedar "@rx .+" "id:290631,phase:1,pass,log,multiMatch,t:lowercase,setvar:tx.hits=+1,msg:\'round\',logdata:\'%{TX.hits}|%{MATCHED_VAR}\'"\n')
    streams, exits = {}, {}
    for side in ('native', 'rust'):
        r = subprocess.run([getattr(a, side), str(conf), '/grove?cedar=maple', ''], capture_output=True, check=False)
        for stream in ('stdout', 'stderr'):
            (out / f'{case}.{side}.{stream}').write_bytes(getattr(r, stream))
        streams[side], exits[side] = r.stdout, r.returncode
    rows.append(dict(case=case, uri='/grove?cedar=maple', body='', exits=exits,
                     equal=equivalent(streams['native'], streams['rust'], exits)))
    (out / 'results.json').write_text(json.dumps(rows, indent=2) + '\n')
    print('equal', sum(row['equal'] for row in rows), '/', len(rows))
    print('different:', ','.join(row['case'] for row in rows if not row['equal']))


if __name__ == '__main__':
    main()
