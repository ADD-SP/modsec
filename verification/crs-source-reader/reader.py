#!/usr/bin/env python3
"""Inert YAML provenance reader. No construction, execution, or request synthesis."""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import sys
from pathlib import Path

from ruamel.yaml import YAML, __version__
from ruamel.yaml.events import AliasEvent, ScalarEvent
from ruamel.yaml.nodes import MappingNode, ScalarNode, SequenceNode

VERSION = 'crs-source-reader/1'
PREFIX = 'tag:yaml.org,2002:'
TAGS = {PREFIX + name for name in ('str', 'int', 'float', 'bool', 'null',
                                    'binary', 'timestamp', 'map', 'seq')}
MAX_BYTES = 4 * 1024 * 1024
MAX_NODES = 100000
MAX_DEPTH = 80


class Held(ValueError):
    """Source cannot be ingested without an unsupported interpretation."""


def parser():
    """Create the pinned pure-Python YAML 1.2 composer (no constructors)."""
    if sys.version_info < (3, 13):
        raise Held('Python 3.13+ required for the locked pure-Python dependency set')
    if __version__ != '0.18.6':
        raise Held(f'parser version mismatch: {__version__}')
    return YAML(typ='safe', pure=True)


def location(node, offsets):
    """Return half-open UTF-8 byte offsets and one-based line/column marks."""
    return {'start_byte': offsets[node.start_mark.index],
            'end_byte': offsets[node.end_mark.index],
            'line': node.start_mark.line + 1, 'column': node.start_mark.column + 1,
            'end_line': node.end_mark.line + 1, 'end_column': node.end_mark.column + 1}


def tree(node, offsets, depth=0):
    """Preserve scalar tags/text and mapping/sequence order without construction."""
    if depth > MAX_DEPTH:
        raise Held('node depth limit exceeded')
    if node.tag not in TAGS:
        raise Held(f'unsupported YAML tag: {node.tag}')
    result = {'tag': node.tag, 'span': location(node, offsets)}
    if isinstance(node, ScalarNode):
        result.update(kind='scalar', value=node.value, style=node.style)
    elif isinstance(node, SequenceNode):
        result.update(kind='sequence', items=[tree(n, offsets, depth + 1) for n in node.value])
    elif isinstance(node, MappingNode):
        keys = set()
        entries = []
        for key, value in node.value:
            # String-only keys make duplicate detection exact, without numeric coercion.
            if not isinstance(key, ScalarNode) or key.tag != PREFIX + 'str':
                raise Held('mapping keys must be strings (merge keys unsupported)')
            if key.value in keys:
                raise Held(f'duplicate mapping key at line {key.start_mark.line + 1}: {key.value}')
            keys.add(key.value)
            entries.append([tree(key, offsets, depth + 1), tree(value, offsets, depth + 1)])
        result.update(kind='mapping', entries=entries)
    else:
        raise Held('unsupported YAML node')
    return result


def mapping(node, where):
    """Check shape without coercing values or filling absent fields."""
    if node['kind'] != 'mapping':
        raise Held(f'{where}: expected mapping')
    return {k['value']: v for k, v in node['entries']}


def sequence(node, where):
    if node is None or node['kind'] != 'sequence':
        raise Held(f'{where}: expected sequence')
    return node['items']


def identifier(node, where):
    if node is None or node['kind'] != 'scalar' or node['tag'] not in {PREFIX + 'str', PREFIX + 'int'}:
        raise Held(f'{where}: expected string or integer identifier')
    return node


def identities(document, source):
    """Index actual test/stage ordinals; declarations are never identity keys alone."""
    root = mapping(document, 'document')
    rule_id = identifier(root.get('rule_id'), 'rule_id')
    tests = []
    seen = set()
    for ordinal, test in enumerate(sequence(root.get('tests'), 'tests')):
        fields = mapping(test, f'tests[{ordinal}]')
        test_id = identifier(fields.get('test_id'), 'test_id')
        key = (test_id['tag'], test_id['value'])
        if key in seen:
            raise Held('duplicate test_id declaration')
        seen.add(key)
        identity = {**source, 'test_ordinal': ordinal}
        stages = []
        for index, stage in enumerate(sequence(fields.get('stages'), 'stages')):
            values = mapping(stage, 'stage')
            if 'input' not in values:
                raise Held('stage input absent')
            mapping(values['input'], 'stage input')
            # Null, empty, absent and mapping expectations remain distinct.
            stages.append({'identity': {**identity, 'stage_ordinal': index},
                           'span': stage['span'], 'input': values['input'],
                           'expectation_present': 'output' in values,
                           **({'expectation': values['output']} if 'output' in values else {}),
                           'execution': 'held', 'reason': 'ingestion only; no transaction execution'})
        tests.append({'identity': identity, 'rule_id': rule_id, 'test_id': test_id,
                      'span': test['span'], 'stages': stages})
    return tests


def ingest(raw: bytes, source: str):
    """Retain every source byte, including on rejection; return JSON-safe provenance.

    Parsed scalar text is YAML-decoded Unicode, not a claim about wire bytes.
    Original encoded bytes and half-open node spans are separately retained.
    """
    digest = hashlib.sha256(raw).hexdigest()
    identity = {'path': source, 'sha256': digest}
    result = {'reader': VERSION, 'parser': f'ruamel.yaml/{__version__}/pure/YAML-1.2',
              'identity': identity, 'raw_base64': base64.b64encode(raw).decode('ascii'),
              'execution': 'held', 'tests': []}
    try:
        if len(raw) > MAX_BYTES:
            raise Held('source byte limit exceeded')
        text = raw.decode('utf-8')
        offsets = [0]
        for char in text:
            offsets.append(offsets[-1] + len(char.encode('utf-8')))
        count = 0
        depth = 0
        # Reject alias semantics before composition; never call a constructor.
        for event in parser().parse(text):
            count += 1
            if count > MAX_NODES:
                raise Held('event limit exceeded')
            if isinstance(event, AliasEvent) or getattr(event, 'anchor', None) is not None:
                raise Held('anchors and aliases unsupported')
            name = type(event).__name__
            if name in {'MappingStartEvent', 'SequenceStartEvent'}:
                depth += 1
                if depth > MAX_DEPTH:
                    raise Held('node depth limit exceeded')
            elif name in {'MappingEndEvent', 'SequenceEndEvent'}:
                depth -= 1
            if isinstance(event, ScalarEvent) and event.tag and event.tag not in TAGS:
                raise Held(f'unsupported YAML tag: {event.tag}')
            if name == 'DocumentStartEvent' and event.version not in (None, (1, 2)):
                raise Held('only YAML 1.2 semantics supported')
        documents = list(parser().compose_all(text))
        if len(documents) != 1 or documents[0] is None:
            raise Held('expected exactly one nonempty YAML document')
        document = tree(documents[0], offsets)
        result['document'] = document
        result['tests'] = identities(document, identity)
        result['status'] = 'ingested'
        result['reason'] = 'source indexed; execution and compatibility remain held'
    except Exception as error:  # Fail closed at the per-source boundary; retain raw data.
        result.update(status='held', reason=f'{type(error).__name__}: {error}', tests=[])
    return result


def inventory(root: Path):
    """Enumerate each YAML source deterministically, preserving read failures too."""
    if not root.is_dir():
        raise ValueError(f'not a fixture directory: {root}')
    records = []
    for path in sorted(root.rglob('*')):
        if path.suffix.lower() not in {'.yaml', '.yml'} or path.is_dir():
            continue
        relative = path.relative_to(root).as_posix()
        try:
            if path.is_symlink():
                raise ValueError('symlink source not followed')
            record = ingest(path.read_bytes(), relative)
        except (OSError, ValueError) as error:
            record = {'identity': {'path': relative}, 'status': 'held', 'execution': 'held',
                      'reason': f'{type(error).__name__}: {error}', 'tests': []}
        records.append(record)
    return {'reader': VERSION, 'root': str(root), 'files': records,
            'file_count': len(records),
            'test_count': sum(len(r['tests']) for r in records),
            'stage_count': sum(len(t['stages']) for r in records for t in r['tests']),
            'executed_count': 0}


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('root', type=Path)
    options = args.parse_args()
    print(json.dumps(inventory(options.root), ensure_ascii=True, indent=2))


if __name__ == '__main__':
    main()
