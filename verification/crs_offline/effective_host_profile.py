#!/usr/bin/env python3
"""Verify pinned CRS host artifacts and derive the statically recoverable profile.

This intentionally does not execute the captured entrypoint. Dynamic runtime
materialization is reported as unresolved when its inputs are not in the bundle.
"""
import hashlib
import json
import re
from pathlib import Path

REF = Path('/opt/crs-reference')


def verify_sums(root=REF):
    checked, missing, bad = [], [], []
    for line in (root / 'SHA256SUMS').read_text().splitlines():
        digest, name = line.split(None, 1)
        name = name.lstrip('* ')
        path = root / name
        if not path.is_file():
            missing.append(name)
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            bad.append(name)
        else:
            checked.append(name)
    if missing or bad:
        raise ValueError(f'SHA256SUMS mismatch: missing={missing}, bad={bad}')
    return checked


def includes(path, root=REF, seen=None):
    """Return ordered include graph, preserving unresolved wildcard evidence."""
    seen = set() if seen is None else seen
    key = str(path)
    if key in seen:
        return [], [f'include cycle at {key}']
    seen.add(key)
    text = path.read_text()
    expanded, unresolved = [], []
    for line_no, line in enumerate(text.splitlines(), 1):
        match = re.match(r'^\s*Include\s+(\S+)\s*$', line, re.I)
        if not match:
            continue
        spec = match.group(1)
        # The container's /etc paths map to the captured host directory only
        # for files present in the artifact bundle; CRS runtime trees are absent.
        prefix = '/etc/modsecurity.d/'
        if spec.startswith(prefix):
            local = root / 'host' / 'modsecurity' / spec[len(prefix):]
        else:
            local = Path(spec)
        candidates = sorted(local.parent.glob(local.name)) if any(c in spec for c in '*?[') else [local]
        candidates = [p for p in candidates if p.is_file()]
        if not candidates:
            unresolved.append(f'{path.relative_to(root)}:{line_no}: {spec} has no captured target')
        for candidate in candidates:
            expanded.append(str(candidate.relative_to(root)))
            children, missing = includes(candidate, root, seen)
            expanded.extend(children)
            unresolved.extend(missing)
    seen.remove(key)
    return expanded, unresolved


def derive(root=REF, profile=None):
    profile = json.loads((root / 'profile.json').read_text()) if profile is None else profile
    env = profile['environment']
    required = ('MODSEC_RULE_ENGINE', 'BLOCKING_PARANOIA')
    absent = [k for k in required if k not in env]
    if absent:
        raise ValueError('missing pinned environment fields: ' + ', '.join(absent))
    engine = env['MODSEC_RULE_ENGINE']
    if engine not in ('On', 'Off', 'DetectionOnly'):
        raise ValueError(f'invalid MODSEC_RULE_ENGINE={engine!r}')
    blocking = int(env['BLOCKING_PARANOIA'])
    if blocking not in range(1, 5):
        raise ValueError(f'invalid BLOCKING_PARANOIA={blocking}')
    files = verify_sums(root)
    setup = root / 'host/modsecurity/setup.conf'
    graph, missing = includes(setup, root)
    modsec = (root / 'host/modsecurity/modsecurity.conf').read_text()
    directives = {}
    for line in modsec.splitlines():
        match = re.match(r'^\s*(Sec\w+)\s+(.+?)\s*$', line)
        if match:
            directives[match.group(1)] = match.group(2)
    v4 = (root / 'host/entrypoint.d/configure-rules.v4.conf').read_text()
    config = {}
    for line in v4.splitlines():
        if not line or line.startswith('#'):
            continue
        enabled, name, rule_id, tx, value = line.split('|', 4)
        if enabled == 'false' and name in env:
            config[tx] = {'value': str(env[name]), 'source': f'profile.json:environment.{name}', 'rule_id': rule_id}
        else:
            config[tx] = {'value': None, 'source': 'not supplied in pinned profile environment',
                          'suggested_test_value': value, 'rule_id': rule_id}
    host_nginx = (root / 'host/oracle-nginx.txt').read_text()
    load_record = (root / 'host/oracle-load.txt').read_text().strip()
    runtime_record = (root / 'host/oracle-version.txt').read_text()
    return {
        'provenance': {'profile': 'profile.json', 'files_sha256_verified': len(files),
                       'engine_runtime_record': runtime_record.strip(),
                       'connector_load_record': load_record,
                       'nginx_rules_file': re.findall(r'^\s*modsecurity_rules_file\s+([^;]+);', host_nginx, re.M)},
        'effective_profile_maximum': {
            'SecRuleEngine': directives.get('SecRuleEngine'),
            'MODSEC_RULE_ENGINE_environment': engine,
            'BLOCKING_PARANOIA': blocking,
            'crs_setup_values': config,
            'static_include_order': graph,
        },
        'unresolved': missing + [
            'TX settings with value=null in crs_setup_values are not derived: configure-rules.v4.conf values are test values, and profile.json does not supply the corresponding environment variable; the source crs-setup.conf is not captured',
            'host/entrypoint.d/95-configure-rules.sh is captured as code but was not executed; generated CRS setup contents after rule uncomment/value edits are not captured',
            'host/modsecurity/setup.conf references CRS plugins and rules globs whose resolved runtime files are absent from host/modsecurity; only the oracle aggregate reports 872 local rules',
            'profile.json provides environment metadata, not proof every variable was present in the running container; generated nginx templates and final runtime files are absent',
            'oracle-version.txt identifies v3.0.17, while profile.json.upstream_configuration_only identifies the upstream image as v3.0.16; no runtime transaction is represented in these host artifacts',
        ],
        'interpretation': 'SecRuleEngine DetectionOnly suppresses enforcement. BLOCKING_PARANOIA=4 sets CRS blocking_paranoia_level through rule 900000; it does not enable the ModSecurity engine.',
    }


def self_test():
    result = derive()
    assert result['effective_profile_maximum']['SecRuleEngine'] == 'DetectionOnly'
    assert result['effective_profile_maximum']['BLOCKING_PARANOIA'] == 4
    assert result['effective_profile_maximum']['crs_setup_values']['blocking_paranoia_level']['value'] == '4'
    assert result['effective_profile_maximum']['crs_setup_values']['arg_length']['value'] == '400'
    assert any('rules/*.conf' in item for item in result['unresolved'])
    assert len(result['effective_profile_maximum']['static_include_order']) == 2
    bad = dict(json.loads((REF / 'profile.json').read_text()), environment={'MODSEC_RULE_ENGINE':'On'})
    try:
        derive(profile=bad)
    except ValueError as error:
        assert 'BLOCKING_PARANOIA' in str(error)
    else:
        raise AssertionError('missing field accepted')


if __name__ == '__main__':
    self_test()
    print(json.dumps(derive(), indent=2, sort_keys=True))
