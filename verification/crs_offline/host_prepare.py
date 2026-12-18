#!/usr/bin/env python3
"""Read-only, evidence-bound preparation report for the pinned CRS host profile.

This deliberately does not run entrypoint scripts or claim that a partial profile
is an effective ModSecurity configuration.
"""
import argparse
import hashlib
import json
from pathlib import Path

FILES = [
    'profile.json', 'host/entrypoint.d/95-configure-rules.sh',
    'host/entrypoint.d/configure-rules.v4.conf', 'host/modsecurity/setup.conf',
    'host/modsecurity/modsecurity.conf', 'host/modsecurity/modsecurity-override.conf',
    'host/modsecurity/crs-setup.conf', 'host/oracle-load.txt',
    'host/entrypoint.d/20-envsubst-on-templates.sh',
    'host/entrypoint.d/90-copy-modsecurity-config.sh',
]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def prepare(root):
    root = Path(root)
    sums = {}
    for line in (root / 'SHA256SUMS').read_text().splitlines():
        if line.strip():
            sha, name = line.split(None, 1); sums[name.lstrip('* ')] = sha
    sources = {}
    unresolved = []
    for rel in FILES:
        p = root / rel
        if not p.is_file():
            unresolved.append({'field': rel, 'reason': 'required pinned source file is absent'})
            continue
        actual = digest(p); expected = sums.get('/opt/crs-reference/' + rel)
        sources[rel] = {'sha256': actual, 'manifest_sha256': expected,
                        'manifest_match': expected == actual}
        if expected != actual:
            unresolved.append({'field': rel, 'reason': 'source hash absent from or differs from SHA256SUMS'})
    profile_path = root / 'profile.json'
    profile = json.loads(profile_path.read_text()) if profile_path.is_file() else {}
    env = profile.get('environment', {})
    start = (root / 'host/entrypoint.d/95-configure-rules.sh').read_text() if (root / 'host/entrypoint.d/95-configure-rules.sh').exists() else ''
    setup = root / 'host/modsecurity/setup.conf'
    setup_text = setup.read_text() if setup.exists() else ''
    # This is the literal, hash-bound template topology. Keep it distinct from
    # a runtime expansion: the pinned reference has no generated container tree.
    topology = []
    for line in setup_text.splitlines():
        stripped = line.strip()
        if stripped.startswith('Include '):
            topology.append(stripped.removeprefix('Include ').strip())
    config_facts = {}
    for rel in ('host/modsecurity/modsecurity.conf',
                'host/modsecurity/modsecurity-override.conf',
                'host/modsecurity/crs-setup.conf'):
        p = root / rel
        if p.is_file():
            directives = []
            for line in p.read_text().splitlines():
                stripped = line.strip()
                if stripped and not stripped.startswith('#') and stripped.split(None, 1)[0].startswith('Sec'):
                    directives.append(stripped)
            config_facts[rel] = directives
    # Preserve facts separately from claims about the transformed runtime tree.
    values = {'environment.MODSEC_RULE_ENGINE': env.get('MODSEC_RULE_ENGINE'),
              'environment.BLOCKING_PARANOIA': env.get('BLOCKING_PARANOIA'),
              'startup.rule_engine_is_transformed_by_95_configure_rules': 'MODSEC_RULE_ENGINE' in start,
              'setup.template_include_order': topology,
              'source_configuration_directives': config_facts,
              'engine_mode_is_not_derived_from_blocking_paranoia': True}
    unresolved += [
        {'field': 'generated setup_conf_path contents', 'reason': 'startup 90-copy/20-envsubst/95-configure-rules transformations are not materialized; template substitution inputs and generated tree are not pinned here'},
        {'field': 'complete effective include expansion', 'reason': 'include targets, wildcard expansion, plugins and runtime filesystem ordering are not captured by the host setup template'},
        {'field': 'effective engine mode and CRS transaction settings', 'reason': 'source environment is evidence, not proof of final parsed directives or loaded rules'},
    ]
    return {'schema': 'crs-offline-host-preparation/v1', 'status': 'partial_not_effective',
            'reference': str(root), 'source_files': sources, 'provable_values': values,
            'unresolved': unresolved, 'execution_performed': False}

def main():
    ap=argparse.ArgumentParser(description=__doc__); ap.add_argument('reference', type=Path)
    ap.add_argument('-o','--output',type=Path); a=ap.parse_args()
    result=prepare(a.reference); rendered=json.dumps(result,indent=2,sort_keys=True)+'\n'
    if a.output: a.output.write_text(rendered)
    else: print(rendered,end='')
if __name__ == '__main__': main()
