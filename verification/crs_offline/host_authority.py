#!/usr/bin/env python3
"""Bind an offline CRS host selection to versioned declarations, never execute it.

Configured environment is not effective server configuration. Image references
and tool version declarations do not implement request or response semantics.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
from pathlib import Path
import re

VERSION = 'crs-host-authority/1'
FILES = ('.github/workflows/test.yml', 'tests/docker-compose.yml',
         'tests/regression/requirements.txt')
MAX_BYTES = 4 * 1024 * 1024
MISSING = {
    'request': 'go-ftw selected version Input defaults and HTTP serializer, including absent/null/empty data and automatic headers',
    'response': 'digest-pinned backend implementation and effective route configuration, including representation bytes and HEAD handling',
    'connector': 'digest-pinned server/connector implementation and rendered configuration: request parsing, phase calls, intervention feedback and log sinks',
    'association': 'selected harness marker, log interval and ordered stage/persistence contracts',
}


def snapshot(raw):
    """Retain exact evidence bytes; these are declarations, not engine outputs."""
    return {'sha256': hashlib.sha256(raw).hexdigest(), 'length': len(raw),
            'base64': base64.b64encode(raw).decode('ascii')}


def mapping(value, where):
    if not isinstance(value, dict):
        raise ValueError(where + ': mapping required')
    return value


def load(raw):
    """Load inert YAML with the existing hash-locked pure parser, no hooks."""
    from ruamel.yaml import YAML, __version__
    from ruamel.yaml.events import AliasEvent
    if __version__ != '0.18.6':
        raise ValueError('requires locked ruamel.yaml 0.18.6')
    if len(raw) > MAX_BYTES:
        raise ValueError('configuration byte limit exceeded')
    parser = YAML(typ='safe', pure=True)
    parser.allow_duplicate_keys = False
    # Compose anchors in the trusted versioned compose file, but bound graph
    # size before loading. No arbitrary tags or Python constructors are enabled.
    aliases = 0
    depth = 0
    for count, event in enumerate(parser.parse(raw)):
        if count > 100000:
            raise ValueError('configuration event limit exceeded')
        if getattr(event, 'tag', None) not in (None, 'tag:yaml.org,2002:str',
                                               'tag:yaml.org,2002:merge'):
            raise ValueError('explicit configuration tags unsupported')
        if isinstance(event, AliasEvent):
            aliases += 1
            if aliases > 100:
                raise ValueError('configuration alias limit exceeded')
        name = type(event).__name__
        if name in ('MappingStartEvent', 'SequenceStartEvent'):
            depth += 1
            if depth > 40:
                raise ValueError('configuration depth limit exceeded')
        elif name in ('MappingEndEvent', 'SequenceEndEvent'):
            depth -= 1
    document = parser.load(raw)
    remaining = 100000
    active = set()

    def bounded(value, depth=0):
        nonlocal remaining
        remaining -= 1
        if remaining < 0 or depth > 40:
            raise ValueError('expanded configuration limit exceeded')
        if isinstance(value, (dict, list)):
            identity = id(value)
            if identity in active:
                raise ValueError('recursive configuration alias rejected')
            active.add(identity)
            if isinstance(value, dict):
                if any(not isinstance(key, str) for key in value):
                    raise ValueError('configuration keys must be strings')
                children = value.values()
            else:
                children = value
            for child in children:
                bounded(child, depth + 1)
            active.remove(identity)
        elif value is not None and not isinstance(value, (str, int, bool)):
            raise ValueError('unsupported configuration scalar type')

    bounded(document)
    return mapping(document, 'configuration')


def pinned_image(value, where):
    if not isinstance(value, str) or not re.fullmatch(r'[^\s@]+@sha256:[0-9a-f]{64}', value):
        raise ValueError(where + ': digest-pinned image required')
    return value


def resolve(sources, target):
    """Resolve explicit regression target; never choose a harness by filename age.

    Only upstream-declared values are returned. Missing implementations always
    hold dispatch even when all configuration declarations can be read.
    """
    if target not in ('modsec3-nginx', 'modsec2-apache'):
        raise ValueError('explicit ModSecurity regression target required')
    workflow = load(sources[FILES[0]])
    compose = load(sources[FILES[1]])
    version = mapping(workflow.get('env'), 'workflow env').get('GO_FTW_VERSION')
    if not isinstance(version, str) or not re.fullmatch(r'\d+\.\d+\.\d+', version):
        raise ValueError('regression GO_FTW_VERSION must be explicit semantic version')
    job = mapping(mapping(workflow.get('jobs'), 'jobs').get('regression'), 'regression')
    matrix = mapping(mapping(job.get('strategy'), 'strategy').get('matrix'), 'matrix')
    entries = matrix.get('include')
    if not isinstance(entries, list):
        raise ValueError('explicit regression target matrix required')
    selected = [mapping(row, 'matrix entry') for row in entries if isinstance(row, dict) and row.get('target') == target]
    if len(selected) != 1:
        raise ValueError('target must occur exactly once in regression matrix')
    override = selected[0].get('overrides')
    if not isinstance(override, str) or Path(override).name != override or not override.endswith('.yaml'):
        raise ValueError('plain override YAML filename required')
    override_path = 'tests/regression/' + override
    override_doc = load(sources[override_path])
    services = mapping(compose.get('services'), 'services')
    service = mapping(services.get(target), target)
    backend = mapping(services.get('backend'), 'backend')
    environment = mapping(service.get('environment'), 'environment')
    if any(not isinstance(key, str) or not isinstance(value, (str, int, bool))
           for key, value in environment.items()):
        raise ValueError('only scalar declared environment supported')
    # Do not interpolate env vars, run entrypoints, apply expectation overrides,
    # infer defaults from markers, or treat configured log paths as log evidence.
    return {
        'selection': {'workflow': FILES[0], 'job': 'regression', 'target': target,
                      'go_ftw_version': version, 'override_path': override_path},
        'configured': {'server_image': pinned_image(service.get('image'), 'server'),
                       'backend_image': pinned_image(backend.get('image'), 'backend'),
                       'environment': environment, 'ports': service.get('ports'),
                       'volumes': service.get('volumes'), 'entrypoint': service.get('entrypoint'),
                       'backend_command': backend.get('command'),
                       'workflow_steps': job.get('steps'),
                       'override_metadata': override_doc.get('meta')},
        'declaration_authority': 'versioned configuration only; not rendered runtime or serializer behavior',
        'legacy_requirements': sources[FILES[2]].decode('utf-8'),
        'legacy_requirements_authority': 'legacy Python harness dependency; not regression CI go-ftw version',
        'request_defaults': 'held', 'response_HEAD': 'held', 'lifecycle': 'held',
        'missing_contracts': MISSING,
        'dispatch': 'held', 'official_assertions': 'held', 'compatibility': 'held',
    }


def collect(root, target):
    """Archive all selected files before resolving; errors cannot authorize replay."""
    report = {'adapter': VERSION, 'target': target, 'sources': {}, 'errors': [],
              'dispatch': 'held', 'official_assertions': 'held', 'compatibility': 'held'}
    sources = {}
    # Override selection is recovered from the workflow, not guessed from target.
    try:
        for relative in FILES:
            path = root / relative
            if path.is_symlink():
                raise ValueError('symlink configuration rejected: ' + relative)
            sources[relative] = path.read_bytes()
            report['sources'][relative] = snapshot(sources[relative])
        workflow = load(sources[FILES[0]])
        entries = workflow['jobs']['regression']['strategy']['matrix']['include']
        rows = [row for row in entries if isinstance(row, dict) and row.get('target') == target]
        if len(rows) != 1:
            raise ValueError('target must occur exactly once in regression matrix')
        name = rows[0].get('overrides')
        if not isinstance(name, str) or Path(name).name != name or not name.endswith('.yaml'):
            raise ValueError('plain override YAML filename required')
        relative = 'tests/regression/' + name
        path = root / relative
        if path.is_symlink():
            raise ValueError('symlink configuration rejected: ' + relative)
        sources[relative] = path.read_bytes()
        report['sources'][relative] = snapshot(sources[relative])
        report.update(resolve(sources, target))
    except Exception as error:
        # Per-config archival boundary: missing parser/files and malformed input
        # are verification faults, never evidence of official rejection.
        report['errors'].append(type(error).__name__ + ': ' + str(error))
    report['implementation_sha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--target', required=True, choices=('modsec3-nginx', 'modsec2-apache'))
    args = parser.parse_args()
    report = collect(args.root, args.target)
    with args.output.open('x') as output:
        json.dump(report, output, indent=2)
        output.write('\n')
    return 1 if report['errors'] else 0


if __name__ == '__main__':
    raise SystemExit(main())
