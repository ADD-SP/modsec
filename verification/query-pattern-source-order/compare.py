"""Replay only ordinary local inert labels through two supplied API clients."""
import argparse
import difflib
from pathlib import Path
import subprocess

p = argparse.ArgumentParser()
p.add_argument('native')
p.add_argument('rust')
p.add_argument('output', type=Path)
a = p.parse_args()
root = Path(__file__).resolve().parent
a.output.mkdir(parents=True, exist_ok=True)
minimal = ['/f?parcel=amber&reed_a=copper&reed_b=silver',
           '/f?reed_a=copper&reed_b=silver',
           '/f?parcel=&reed_a=copper&reed_b=silver',
           '/f?x=&reed_a=copper&reed_b=silver',
           '/f?reed_b=skip&reed_a=silver&reed_b=copper',
           '/f?reed_a=silver&reed_b=copper',
           '/f?reed_b=&reed_a=silver&reed_b=copper']
cases = {name: (root / 'inputs/uris.txt').read_text().splitlines()
         for name in ['none', 'literal', 'pattern']}
cases['recorded'] = ['/field?crate_37=PAPAYA', '/field?crate_37=PAPAYA&crate_84=PAPAYA', '/field']
cases['residual'] = ['/grove?fern_a=pear&fern_b=plum&fern_a=pear', '/grove']
cases['minimal'] = minimal
cases['minimal-t2689'] = cases['residual'][:1]
failed = False
for config, uris in cases.items():
    rows = []
    for side, exe in [('native', a.native), ('rust', a.rust)]:
        cmd = [exe, str(root / f'inputs/{config}.conf'), *uris]
        result = subprocess.run(cmd, capture_output=True, text=True, check=True)
        (a.output / f'{config}.{side}.out').write_text(result.stdout)
        (a.output / f'{config}.{side}.err').write_text(result.stderr)
        selected = [line for line in result.stdout.splitlines()
                    if line.startswith(('LOAD|', 'TX|', 'CALL|', 'KEEP|', 'TXREAD|', 'IDENTITY|'))]
        # Each client serializes metadata in a separate placement, so compare
        # that ordered, phase/rule-associated stream separately, without sorting.
        selected += [line for line in result.stdout.splitlines() if line.startswith('META|')]
        rows.append(selected)
        if side == 'native':
            assert result.stdout.count('P1RET|1') == len(uris)
            assert result.stdout.count('P2RET|1') == len(uris)
            assert result.stdout.count('INTERVENTION|0|0|0') == len(uris)
        else:
            assert result.stdout.count('P1|Ok(Continue)') == len(uris)
            assert result.stdout.count('P2|Ok(Continue)') == len(uris)
    diff = '\n'.join(difflib.unified_diff(*rows, fromfile='native', tofile='rust'))
    (a.output / f'{config}.diff').write_text(diff)
    print(f'{config}: {len(uris)} transactions; equal={not bool(diff)}')
    failed |= bool(diff)
raise SystemExit(int(failed))
