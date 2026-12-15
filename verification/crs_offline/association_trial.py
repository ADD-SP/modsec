#!/usr/bin/env python3
"""Explicit named fruit-only scratch design trial. No default/suite invocation."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
from file_profile_pair_kat import native_sequence, validate_startup_pair
from paired_report import paired_report


def require(condition, description):
    if not condition:
        raise ValueError(description)


def consume(native, rust, uris, expected_stages=None, profile_bytes=None, logical_profile="original"):
    validate_startup_pair(native, rust, {str(i+1): ('1', 'Enabled') for i in range(2)},
                          {s: ('Explicit(On)', 'On') for s in ('pear', 'plum')})
    report = {}
    for producer, text, stages, source in (
        ('native', native, ['1', '2'], 'native.m_id'),
        ('rust', rust, ['pear', 'plum'], 'rust.observer_transaction_id'),
    ):
        lines = [line.split('\t') for line in text.splitlines()]
        constructions = [f for f in lines if f[0] == 'TX']
        require(len(constructions) == 2, 'missing/duplicate construction')
        records = {}
        tokens = set()
        for stage, uri in zip(stages, uris):
            rows = [f for f in constructions if len(f) == 5 and f[1] == stage]
            require(len(rows) == 1, 'missing/duplicate constructed stage')
            _, _, observed_source, token, observed_uri = rows[0]
            require(observed_source == source and observed_uri == uri.hex(), 'wrong construction source/input')
            require(token and token not in tokens, 'collapsed constructed transactions')
            if producer == 'native':
                require(token == 'fruit-' + uri.hex(), 'wrong public constructor label readback')
            tokens.add(token)
            records[stage] = dict(source=source, transaction=token, uri_hex=observed_uri,
                                  startup=[], phases={}, retained=[], callbacks=[])
        # Every additive observation contains its own token, source and stage.
        for f in lines:
            if f[0] not in {'BIND', 'BOUND', 'RETAIN'}:
                continue
            require(len(f) >= 6 and f[1] in records, 'unexpected association stage')
            rec = records[f[1]]
            require(f[4] == rec['transaction'], 'conflicting transaction association')
            if f[0] == 'BIND':
                require(f[2] == 'initial', 'wrong startup timing')
                rec['startup'].append(f)
            elif f[0] == 'BOUND':
                require(f[3] == source and f[2] in {'HEADERS', 'LOGGING'}, 'wrong phase/source')
                require(f[2] not in rec['phases'], 'duplicate phase association')
                rec['phases'][f[2]] = f
            else:
                expected = 'native.RuleMessage.m_transaction.m_id' if producer == 'native' else 'rust.message_contexts.transaction_id'
                require(len(f) == 8 and f[2] == 'LOGGING' and f[3] == expected, 'wrong retained context source')
                rec['retained'].append(f)
        if producer == 'native':
            by_token = {rec['transaction']: rec for rec in records.values()}
            for f in lines:
                if f[0] != 'log':
                    continue
                require(len(f) == 5 and f[3].startswith('tx='), 'malformed callback')
                token = f[3][3:]
                require(token in by_token, 'unknown callback transaction')
                rec = by_token[token]
                raw = bytes.fromhex(f[4].removeprefix('bytes='))
                for field in (b'[unique_id "' + token.encode() + b'"]',
                              b'[uri "' + bytes.fromhex(rec['uri_hex']) + b'"]',
                              b'[id "' + f[1].encode() + b'"]'):
                    require(field in raw, 'callback token/input conflicts with raw message')
                rec['callbacks'].append(f)
        legacy_groups = {}
        if producer == 'native':
            group = []
            for f in lines:
                group.append(f)
                if f[0] == 'stage':
                    require(f[1] not in legacy_groups, 'duplicate legacy stage')
                    legacy_groups[f[1]] = group
                    group = []
            require(not group, 'unterminated native stage')
        if producer == 'native':
            require(set(legacy_groups) == set(stages), 'unexpected native stage')
        else:
            require(len([f for f in lines if f[0] == 'STAGE']) == 4, 'unexpected Rust stage/phase')
        for stage, rec in records.items():
            startup = rec['startup']
            require(set(rec['phases']) == {'HEADERS', 'LOGGING'}, 'missing phase association')
            old_startup = [f for f in lines if f[:2] == ['ENGINE_STATE', stage]]
            require([f[1:4] + f[5:] for f in startup] == [f[1:] for f in old_startup], 'unbound/wrong startup fact')
            if producer == 'native':
                require(len(startup) == 1 and startup[0][3] == 'native.getRuleEngineState', 'wrong native startup source')
                group = legacy_groups[stage]
                for tag, phase in [('request', 'HEADERS'), ('logging', 'LOGGING')]:
                    old = [f for f in group if f[0] == tag]
                    require(len(old) == 1, 'missing/duplicate native outcome')
                    expected = old[0][1:] if tag == 'request' else [old[0][2]]
                    require(rec['phases'][phase][5:] == expected, 'wrong bound native outcome')
                require([(f[1], f[2][6:]) for f in rec['callbacks']] == [(f[5], f[6]) for f in rec['retained']], 'missing/duplicate/wrong callback facts')
                for callback, retained in zip(rec['callbacks'], rec['retained']):
                    require(b'[msg "' + bytes.fromhex(retained[7]) + b'"]' in bytes.fromhex(callback[4][6:]), 'callback/stored message conflict')
                old_rules = [f for f in group if f[0] == 'rule']
                require([(f[5], f[6]) for f in rec['retained']] == [(f[1], f[2][6:]) for f in old_rules], 'wrong retained native projection')
            else:
                require(len(startup) == 2, 'missing/duplicate Rust startup')
                for phase in ('HEADERS', 'LOGGING'):
                    old = [f for f in lines if f[:3] == ['STAGE', stage, phase]]
                    require(len(old) == 1, 'missing/duplicate Rust outcome')
                    require(rec['phases'][phase][5:] == ['Ok(' + old[0][3] + ')', *old[0][4:]], 'wrong bound Rust outcome')
                require(','.join(f[5] for f in rec['retained']) == rec['phases']['LOGGING'][-1], 'wrong retained Rust projection')
            # Message facts are retained separately, not merely inferred from IDs.
            require(all(f[6] == '1' and bytes.fromhex(f[7]).decode() in {'apple-label', 'banana-label'} for f in rec['retained']), 'wrong retained message facts')
        report[producer] = records
    report['comparison'] = {rs: {'retained_messages': 'equal' if [f[5:] for f in report['native'][ns]['retained']] == [f[5:] for f in report['rust'][rs]['retained']] else 'different'} for ns, rs in zip(['1', '2'], ['pear', 'plum'])}
    # Feed the validated producer receipts into the ordinary report consumer.
    # Client transaction IDs remain producer-specific; stage association is the
    # shared key, never equality of those IDs.
    identity = {'path': 'named-fruit.yaml', 'sha256': hashlib.sha256(b'named-fruit').hexdigest(), 'ordinal': 0}
    require(isinstance(profile_bytes, bytes), 'missing synthetic declaration bytes')
    profile_id = hashlib.sha256(profile_bytes).hexdigest()
    load_identity = {producer: {'load_instance': f'{producer}:{logical_profile}:{profile_id}',
                    'profile_identity': {'logical_profile': logical_profile, 'sha256': profile_id}}
                     for producer in ('native', 'rust')}
    expected_stages = expected_stages or [[74001, 74002], []]
    stages = [{'ordinal': i, 'identity': {**identity, 'stage_ordinal': i},
               'load_identity': load_identity,
               'expectation': {'log': ({'expect_ids': ids} if ids else
                                       {'no_expect_ids': [74001, 74002]})}}
              for i, ids in enumerate(expected_stages)]
    inventory = {'files': [{'tests': [{'identity': identity, 'stages': stages}]}]}
    # The two invocations use different logical profiles even when their
    # declarations happen to have the same bytes. Keep that identity explicit;
    # transaction IDs are local to each producer and never serve as a join key.
    # Hash only the bytes supplied by this synthetic declaration producer.
    # This is not evidence of what either engine read from disk.
    def observations(producer, names):
        rows = []
        for index, name in enumerate(names):
            rec = report[producer][name]
            retained = rec['retained']
            startup = rec['startup']
            rows.append({'path': identity['path'], 'sha256': identity['sha256'], 'ordinal': 0,
                         'stage_ordinal': index, 'producer': producer,
                         'logging_completed': True,
                         'native_stage_boundary': True, 'stored_channel_observed': True,
                         'actual_ordered_ids': [int(item[5]) for item in retained],
                         'transaction_association': {'client_source': rec['source'],
                             'client_transaction_id': rec['transaction'], 'stage': name,
                             'phase_records': rec['phases'], 'retained_records': retained,
                             # Validated getter rows, tied to this exact load/profile
                             # invocation and transaction, not inferred from declarations.
                             'load_instance': f'{producer}:{logical_profile}:{profile_id}',
                             'profile_identity': {'logical_profile': logical_profile,
                                                  'sha256': profile_id},
                             'startup_observations': startup,
                             'effective_settings': {'rule_engine': {'status': 'measured',
                                 'value': startup[0][-1]}},
                             'declared_settings': {'rule_engine': {'status': 'explicit',
                                 'value': 'On'}}}})
        return rows
    report['paired_report'] = paired_report(inventory,
        observations('native', ['1', '2']), observations('rust', ['pear', 'plum']))
    return report


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--named-fruit-kat', action='store_true', required=True)
    parser.add_argument('--native', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    profile = args.out / 'main.conf'
    results = []
    for name, operand in [('pear-hit-plum-empty', 'pear'), ('equal-ids-distinct-fruit', '/')]:
        (args.out / 'a.conf').write_text(f'SecRule REQUEST_URI "@contains {operand}" "id:74001,phase:1,pass,msg:\'apple-label\'"\n')
        (args.out / 'b.conf').write_text(f'SecRule REQUEST_URI "@contains {operand}" "id:74002,phase:1,pass,msg:\'banana-label\'"\n')
        profile.write_text('SecRuleEngine On\nSecAuditEngine Off\nInclude a.conf\nInclude b.conf\n')
        uris = [b'/pear', b'/plum']
        n = subprocess.run([str(args.native), '--file-profile', str(profile)], input=native_sequence(*uris), capture_output=True, check=True)
        frame = ''.join(f'STAGE\t{s}\t474554\t{u.hex()}\t485454502f312e31\n' for s, u in zip(['pear', 'plum'], uris))
        r = subprocess.run([str(args.rust), '--stage', '--file-profile', str(profile)], input=frame.encode(), capture_output=True, check=True)
        (args.out / f'{name}.native.stdin.bin').write_bytes(native_sequence(*uris))
        (args.out / f'{name}.rust.stdin').write_text(frame)
        native, rust = n.stdout.decode(), r.stdout.decode()
        for source, run in [('native', n), ('rust', r)]:
            (args.out / f'{name}.{source}.stdout').write_bytes(run.stdout)
            (args.out / f'{name}.{source}.stderr').write_bytes(run.stderr)
        (args.out / f'{name}.input.json').write_text(json.dumps(dict(uris=[u.hex() for u in uris], rust_frame=frame, profile=profile.read_text(), a=(args.out/'a.conf').read_text(), b=(args.out/'b.conf').read_text()), indent=2))
        declaration = profile.read_bytes()
        report = consume(native, rust, uris,
                         [[74001, 74002], [] if operand == 'pear' else [74001, 74002]],
                         declaration, 'original' if operand == 'pear' else 'alternate')
        for producer, stages in [('native', ['1', '2']), ('rust', ['pear', 'plum'])]:
            expected = [['74001', '74002'], [] if operand == 'pear' else ['74001', '74002']]
            require([[f[5] for f in report[producer][stage]['retained']] for stage in stages] == expected, 'known fruit outcome mismatch')
        case_source = hashlib.sha256((args.out / f'{name}.input.json').read_bytes()).hexdigest()
        for producer in ('native', 'rust'):
            for stage, rec in report[producer].items():
                rec.update(case_id=name, case_source_sha256=case_source, stage=stage, producer=producer)
        report['declared_configuration'] = profile.read_text()
        report['unavailable_or_unmeasured'] = ['native raw configuration presence getter: not available through this producer', 'native body/response/phase-5 rule behavior: not exercised', 'Rust response/body associations: not implemented in this trial', 'Native audit decision: not observed; declared Off is not readback']
        require(all(x['retained_messages'] == 'equal' for x in report['comparison'].values()), 'known fruit semantic difference')
        (args.out / f'{name}.report.json').write_text(json.dumps(report, indent=2))
        controls = []
        # Missing/duplicate/swapped observation channels, even equal retained IDs.
        for producer, original in [('native', native), ('rust', rust)]:
            for tag in ('TX', 'BIND', 'BOUND', 'RETAIN'):
                selected = [line for line in original.splitlines() if line.startswith(tag + '\t')]
                require(selected, 'negative-control channel unavailable')
                first = selected[0]
                fields = first.split('\t')
                wrong = fields.copy()
                if tag == 'TX':
                    wrong[4] = '2f62616e616e61'
                else:
                    other = report[producer]['2' if producer == 'native' else 'plum']['transaction']
                    wrong[4] = other
                variants = [('missing', original.replace(first + '\n', '', 1)),
                            ('duplicate', original + first + '\n'),
                            ('wrong-association', original.replace(first, '\t'.join(wrong), 1))]
                # Swap all stage tags in just this channel while retaining tokens.
                a, b = ('1', '2') if producer == 'native' else ('pear', 'plum')
                swapped = '\n'.join('\t'.join([f[0], b if f[1] == a else a, *f[2:]]) if f[0] == tag else '\t'.join(f) for f in map(lambda x:x.split('\t'), original.splitlines())) + '\n'
                variants.append(('swapped-stages', swapped))
                for kind, bad in variants:
                    try:
                        consume(bad if producer == 'native' else native, bad if producer == 'rust' else rust, uris, profile_bytes=profile.read_bytes(), logical_profile='original' if operand == 'pear' else 'alternate')
                    except (ValueError, AssertionError) as exc:
                        controls.append(dict(producer=producer, channel=tag, mutation=kind, rejected=str(exc)))
                    else:
                        raise AssertionError(f'accepted {producer}/{tag}/{kind}')
        # Existing callback is an independent public native channel: bind its raw
        # transaction and URI fields, not its position relative to stage markers.
        callback = next(line for line in native.splitlines() if line.startswith('log\t'))
        token1, token2 = report['native']['1']['transaction'], report['native']['2']['transaction']
        extra = [
            ('callback-missing', native.replace(callback + '\n', '', 1), rust),
            ('callback-duplicate', native + callback + '\n', rust),
            ('callback-wrong-association', native.replace(callback, callback.replace('tx=' + token1, 'tx=' + token2), 1), rust),
        ]
        for producer, text in [('native', native), ('rust', rust)]:
            bound = next(line for line in text.splitlines() if line.startswith('BOUND\t') and '\tHEADERS\t' in line)
            bad = text.replace(bound, bound.replace('intervention=0', 'intervention=1') if producer == 'native' else bound.replace('Ok(Continue)', 'Ok(Other)'), 1)
            extra.append((producer + '-conflicting-outcome-same-ids', bad if producer == 'native' else native, bad if producer == 'rust' else rust))
        for kind, bad_n, bad_r in extra:
            try:
                consume(bad_n, bad_r, uris, profile_bytes=profile.read_bytes(), logical_profile='original' if operand == 'pear' else 'alternate')
            except (ValueError, AssertionError) as exc:
                controls.append(dict(mutation=kind, rejected=str(exc)))
            else:
                raise AssertionError('accepted ' + kind)
        results.append(dict(case=name, transactions_per_producer=2, paired_records=2, rejected_controls=controls))
    (args.out / 'summary.json').write_text(json.dumps(results, indent=2))
    print(json.dumps(dict(named_cases=2, constructed_transactions=8, rejected_controls=sum(len(x['rejected_controls']) for x in results))))


if __name__ == '__main__':
    main()
