#!/usr/bin/env python3
"""Join benign phpArgsNames original runner receipts with public paired bytes."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import selection_crosswalk as selection

sys.path.insert(0, str(selection.ROOT / 'verification/unit-replay'))
import transformation_execution as transformations

SOURCE = 'transformations/phpArgsNames.json'


def harness_receipts(raw, process, target):
    """Validate complete, ordered automake results, never a headline count."""
    cases = json.loads(raw)
    lines = process['stdout'].splitlines()
    if process['stderr'] or len(lines) != len(cases):
        raise ValueError('incomplete or diagnostic original harness output')
    receipts = []
    failures = 0
    for ordinal, (case, line) in enumerate(zip(cases, lines)):
        # This bounded file contains printable ASCII, no binary conversion or
        # multiline presentation. Do not generalize this parser to other files.
        if case['name'] != 'phpArgsNames' or not all(32 <= ord(c) < 127 for c in case['input']):
            raise ValueError('outside bounded printable phpArgsNames receipt scope')
        suffix = ' phpArgsNames ' + case['input']
        matches = [state for state in ('PASS', 'FAIL') if line == ':test-result: ' + state + suffix]
        if len(matches) != 1:
            raise ValueError('harness occurrence correlation mismatch')
        state = matches[0].lower()
        failures += state == 'fail'
        receipts.append({'source': SOURCE, 'source_sha256': selection.digest(raw), 'ordinal': ordinal,
                         'original_assertion': state, 'target': target, 'automake_line': line})
    if process['returncode'] != failures:
        raise ValueError('original harness exit disagrees with assertion receipts')
    return receipts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tree', type=Path, required=True)
    parser.add_argument('--harness', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    files, audit = selection.sources(Path('/opt/modsecurity-v3.0.17.tar.gz'),
                                    json.loads((selection.ROOT / 'verification/unit-inventory/sources.json').read_bytes()))
    raw = files[SOURCE]
    path = args.tree / selection.FIXTURES / SOURCE
    if path.read_bytes() != raw:
        raise ValueError('original fixture bytes changed')
    args.output.mkdir(parents=True, exist_ok=True)
    processes = []
    receipts = []
    # :2 is intentionally used only on this fully screened ordinary file. It
    # demonstrates that the suffix does not select an occurrence: all 13 run.
    for suffix in ('', ':2'):
        target = str(path) + suffix
        command = [str(args.harness), 'automake', target]
        proc = subprocess.run(command, capture_output=True, timeout=30)
        process = {'argv': command, 'returncode': proc.returncode,
                   'stdout': proc.stdout.decode('ascii'), 'stderr': proc.stderr.decode('ascii')}
        receipts.append(harness_receipts(raw, process, target))
        processes.append(process)
    if [r['original_assertion'] for r in receipts[0]] != [r['original_assertion'] for r in receipts[1]]:
        raise ValueError('numeric suffix changed original assertions')
    pairs = []
    for ordinal, case in enumerate(json.loads(raw)):
        meta = {'source': SOURCE, 'ordinal': ordinal, 'case': case}
        pair = transformations.execute(meta, raw, [str(args.rust)], [str(args.native)])
        receipt = receipts[0][ordinal]
        if pair['compatible'] is not True or any(pair[side]['output_assertion'] != receipt['original_assertion'] for side in ('native', 'rust')):
            raise ValueError('paired actual/assertion disagrees with original runner receipt')
        pair['selection_identity'] = selection.select(files, SOURCE)[ordinal]
        pair['original_harness_receipt'] = receipt
        pairs.append(pair)
    command = [str(args.harness), str(path)]
    proc = subprocess.run(command, capture_output=True, timeout=30)
    diagnostic = {'argv': command, 'returncode': proc.returncode,
                  'stdout': proc.stdout.decode('ascii'), 'stderr': proc.stderr.decode('ascii')}
    expected_lines = []
    for pair in pairs:
        if pair['native']['output_assertion'] == 'fail':
            expected = bytes.fromhex(pair['expected_output_hex']).decode('ascii')
            actual = bytes.fromhex(pair['native']['actual_output_hex']).decode('ascii')
            expected_lines.append(f'Expecting: "{expected}" - returned: "{actual}"')
    observed_lines = [line for line in diagnostic['stdout'].splitlines() if line.startswith('Expecting: ')]
    if observed_lines != expected_lines or diagnostic['stderr'] or diagnostic['returncode'] != len(expected_lines):
        raise ValueError('original harness printed bytes disagree with paired native output')
    processes.append(diagnostic)
    (args.output / 'harness-processes.json').write_text(json.dumps(processes, indent=2) + '\n')
    (args.output / 'paired.jsonl').write_text(''.join(json.dumps(p, sort_keys=True) + '\n' for p in pairs))
    (args.output / 'source.json').write_bytes(raw)
    # Explicit assertion mapping: ret is printed diagnostically by upstream,
    # but TransformationTest::check only compares output, not ret.
    summary = {'source': SOURCE, 'source_sha256': selection.digest(raw), 'occurrences': len(pairs),
               'original_harness_unique_execution_receipts': len(receipts[0]),
               'original_assertion_pass': sum(r['original_assertion'] == 'pass' for r in receipts[0]),
               'original_assertion_fail': sum(r['original_assertion'] == 'fail' for r in receipts[0]),
               'paired_actual_agreement': sum(p['compatible'] is True for p in pairs),
               'numeric_suffix_selects_single_row': False, 'internal_ret_asserted': False,
               'remaining_original_occurrences_without_execution_receipts': sum(len(json.loads(v)) for v in files.values()) - len(pairs),
               'audit': audit, 'scope': 'component bytes and original output assertions only; not full transaction/log/state compatibility'}
    (args.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    main()
