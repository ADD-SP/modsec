#!/usr/bin/env python3
"""Run only the existing screened OPTIONS/HEAD original local bindings.

No target traffic, hooks or new engine profile. Full original source is retained,
with all unbound stages withheld. Local sink markers are not official markers.
"""
import argparse
import json
from pathlib import Path
import sys

from explicit_execution import HERE, blob, execute
from log_sink_binding import bind_report, callback_payloads
from original_predicates import score

sys.path.insert(0, str(HERE.parent / 'crs-source-reader'))
from reader import ingest
from wire_adapter import bind
from explicit_execution import encode


def run(output, rust, native):
    """Execute the checked-in ordinary bindings and retain complete paired inputs."""
    output = Path(output)
    output.mkdir(parents=True, exist_ok=False)
    source_path = 'REQUEST-911-METHOD-ENFORCEMENT/911100.yaml'
    source = (Path('/opt/owasp-crs-4.31.0/tests/regression/tests') / source_path).read_bytes()
    bindings_raw = (HERE.parent / 'crs-source-reader/fixtures/local-method-provenance-bindings.json').read_bytes()
    bindings = json.loads(bindings_raw)
    original = ingest(source, source_path)
    mapping, records = bind(original, bindings, encode)
    (output / 'source.yaml').write_bytes(source)
    (output / 'bindings.json').write_bytes(bindings_raw)
    (output / 'mapping.json').write_text(json.dumps(mapping, indent=2) + '\n')
    execution = execute(json.dumps(records).encode(), output / 'execution', rust, native)
    scored = score(source, source_path, bindings, execution)
    if scored['association_fault']:
        raise ValueError(scored['association_fault'])
    sinks = []
    for row in scored['rows']:
        if row['association'] != 'bound_local_execution':
            continue
        for producer, measured in row['producers'].items():
            obs = measured['observation']
            token = obs['transaction_id']
            start = f'X-CRS-Test local-start:{producer}:{token}\n'.encode()
            end = f'X-CRS-Test local-end:{producer}:{token}\n'.encode()
            # This is the explicit local connector's real sink write. Neither
            # marker requests nor upstream HTTP/error-log plumbing are simulated.
            path = output / f'{producer}-{obs["ordinal"]}.sink'
            with path.open('wb') as stream:
                stream.write(start)
                for payload in callback_payloads(obs, producer):
                    stream.write(payload)
                stream.write(end)
                stream.flush()
            sinks.append({'producer': producer, 'identity': row['identity'],
                          'transaction_id': token, 'start': blob(start), 'end': blob(end),
                          'raw': blob(path.read_bytes())})
    if len(sinks) != len(records) * 2 or not sinks:
        raise ValueError('paired execution incomplete; no success claim')
    (output / 'sinks.json').write_text(json.dumps(sinks, indent=2) + '\n')
    result = bind_report(scored, sinks)
    (output / 'scores.json').write_text(json.dumps(result, indent=2) + '\n')
    return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ordinary-local-only', action='store_true', required=True)
    parser.add_argument('--rust', required=True, type=Path)
    parser.add_argument('--native', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    result = run(args.output, args.rust, args.native)
    print(json.dumps({'scored_local_sinks': sum(v['local_sink']['binding'] is not None
          for r in result['rows'] for v in r['producers'].values()),
          'official_assertions': result['official_assertions'], 'compatibility': result['compatibility']}))
