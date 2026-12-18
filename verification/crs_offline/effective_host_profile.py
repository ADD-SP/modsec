#!/usr/bin/env python3
"""Offline, conservative extraction of effective CRS host profile facts.

This is a verifier, not a host configuration evaluator: missing runtime inputs
remain explicitly unresolved rather than being guessed.
"""
import hashlib
import json
from pathlib import Path

REF = Path('/opt/crs-reference')


def derive(profile):
    env = profile['environment']
    mode = env.get('MODSEC_RULE_ENGINE')
    blocking = env.get('BLOCKING_PARANOIA')
    assert mode in ('On', 'DetectionOnly', 'Off')
    assert str(blocking) in ('1', '2', '3', '4')
    return {
        'source': 'pinned /opt/crs-reference/profile.json',
        'crs': profile['crs'], 'crs_commit': profile['crs_commit'],
        'modsecurity_behavior_reference': profile['behavior_reference'],
        'rule_engine_mode': mode,
        'blocking_paranoia': int(blocking),
        'semantics': 'DetectionOnly suppresses enforcement; BLOCKING_PARANOIA selects CRS blocking threshold and does not turn enforcement on.',
        'confirmed': ['profile metadata fields above', 'oracle nginx dump records connector configuration provenance'],
        'unresolved': [
            'effective environment interpolation/startup values are not fully recoverable from the captured host dump',
            'the oracle runtime is not the pinned v3.0.17 behavior engine; its configuration provenance is v3.0.16',
            'effective included-file expansion/runtime overrides are not proven by static dump alone',
            'container entrypoint execution and actual request-time policy effect are not inferred'
        ]
    }


def self_test():
    fixture = {'crs':'4.31.0','crs_commit':'af4996c059bb1bdfc269f685b5c816d33027f242','behavior_reference':'ModSecurity v3.0.17','environment':{'MODSEC_RULE_ENGINE':'DetectionOnly','BLOCKING_PARANOIA':4}}
    got = derive(fixture)
    assert got['rule_engine_mode'] == 'DetectionOnly' and got['blocking_paranoia'] == 4
    bad = dict(fixture); bad['environment'] = dict(fixture['environment'], MODSEC_RULE_ENGINE='On')
    assert derive(bad)['blocking_paranoia'] == 4 and derive(bad)['rule_engine_mode'] == 'On'
    try:
        derive(dict(fixture, environment={'MODSEC_RULE_ENGINE':'On'}))
    except (AssertionError, KeyError):
        pass
    else:
        raise AssertionError('missing host input must not be silently defaulted')


if __name__ == '__main__':
    self_test()
    sums = (REF/'SHA256SUMS').read_text()
    for line in sums.splitlines():
        digest, name = line.split(None, 1)
        path = REF/name.strip().lstrip('*')
        if path.is_file():
            assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, name
    result = derive(json.loads((REF/'profile.json').read_text()))
    print(json.dumps(result, indent=2, sort_keys=True))
