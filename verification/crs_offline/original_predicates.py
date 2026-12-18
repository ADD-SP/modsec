#!/usr/bin/env python3
"""Score original tagged CRS predicates on explicitly named stored channels only.

No runner, socket, hook, regular-expression engine or target tooling is invoked.
Local callback scores are not official error-log/HTTP assertion passes.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

PREFIX = 'tag:yaml.org,2002:'
PHASES = ['CONNECTION', 'REQUEST_HEADERS', 'REQUEST_BODY',
          'RESPONSE_HEADERS', 'RESPONSE_BODY', 'LOGGING']


def mapping(node):
    """Decode only a unique string-keyed tagged mapping; never coerce scalars."""
    if not isinstance(node, dict) or node.get('kind') != 'mapping' or node.get('tag') != PREFIX + 'map':
        raise ValueError('expected tagged mapping')
    result = {}
    for key, value in node['entries']:
        if key.get('tag') != PREFIX + 'str' or key.get('kind') != 'scalar' or key['value'] in result:
            raise ValueError('invalid/duplicate mapping key')
        result[key['value']] = value
    return result


def integer(node):
    """Accept canonical nonnegative YAML integers only; ambiguous forms stay held."""
    if (not isinstance(node, dict) or node.get('kind') != 'scalar' or
            node.get('tag') != PREFIX + 'int' or
            not re.fullmatch(r'0|[1-9][0-9]*', node.get('value', ''))):
        raise ValueError('noncanonical integer semantics unresolved')
    return int(node['value'])


def evaluate(present, original, *, log_ids=None, host_status=None):
    """Return every predicate, preserving unavailable versus observed-empty channels.

    `log_ids` is a complete transaction-local named channel supplied by a caller,
    not inferred from a status or expectation. `host_status` must be an observed
    host HTTP result, never an intervention or an input response status. This
    module's stored-execution bridge supplies None for that unavailable channel.
    Plural positive IDs with more than one item remain held: no local upstream
    harness establishes whether their combination is AND or OR.
    """
    assertions = []
    def add(path, state, reason, **values):
        assertions.append(dict(predicate=path, result=state, reason=reason, **values))
    if not present:
        add('$output', 'held', 'output absent; no assertion')
        return assertions
    try:
        fields = mapping(original)
    except (ValueError, KeyError, TypeError):
        add('$output', 'held', 'output null, malformed or non-mapping')
        return assertions
    for family, node in fields.items():
        if family == 'log':
            try:
                logs = mapping(node)
            except (ValueError, KeyError, TypeError):
                add('log', 'held', 'log is not a unique mapping')
                continue
            if not logs:
                add('log', 'held', 'empty log expectation')
            for name, value in logs.items():
                path = 'log.' + name
                if name not in {'expect_id', 'expect_ids', 'no_expect_id', 'no_expect_ids'}:
                    add(path, 'held', 'upstream matcher semantics unavailable; no regex/text guesses')
                    continue
                try:
                    if name.endswith('_ids'):
                        if value.get('kind') != 'sequence' or value.get('tag') != PREFIX + 'seq':
                            raise ValueError('plural predicate requires a sequence')
                        ids = [integer(v) for v in value['items']]
                    else:
                        ids = [integer(value)]
                    if not ids:
                        raise ValueError('empty ID list semantics unresolved')
                    if name == 'expect_ids' and len(ids) > 1:
                        raise ValueError('multi-positive AND/OR semantics not established by local harness')
                    if log_ids is None:
                        raise ValueError('complete associated log channel unobserved')
                    if not isinstance(log_ids, list) or any(type(v) is not int or v < 0 for v in log_ids):
                        raise ValueError('malformed log channel')
                    positive = name.startswith('expect')
                    checks = [((v in log_ids) == positive) for v in ids]
                    add(path, 'pass' if all(checks) else 'fail',
                        'ID presence' if positive else 'ID absence', expected=ids,
                        observed=list(log_ids), per_id=checks)
                except (ValueError, KeyError, TypeError) as error:
                    add(path, 'held', str(error))
        elif family == 'status':
            try:
                expected = integer(node)
                if not 100 <= expected <= 599:
                    raise ValueError('HTTP expectation outside 100..599')
                if host_status is None:
                    raise ValueError('host HTTP result unobserved; input/intervention is not a host result')
                if type(host_status) is not int or not 100 <= host_status <= 599:
                    raise ValueError('malformed observed host HTTP status')
                add('status', 'pass' if expected == host_status else 'fail', 'HTTP status equality',
                    expected=expected, observed=host_status)
            except (ValueError, KeyError, TypeError) as error:
                add('status', 'held', str(error))
        else:
            add(family, 'held', 'upstream predicate semantics unavailable')
    if not fields:
        add('$output', 'held', 'empty output; no assertion')
    return assertions


def verdict(assertions):
    """A held condition cannot be hidden by a passing or failing sibling."""
    states = [a['result'] for a in assertions]
    if not states or 'held' in states:
        return 'held'
    return 'fail' if 'fail' in states else 'pass'
