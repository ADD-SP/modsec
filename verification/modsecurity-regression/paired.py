#!/usr/bin/env python3
"""Offline public API pairs for explicitly selected, inert original REG cases."""
from __future__ import annotations
import argparse
import collections
import copy
import json
from pathlib import Path
import re
import subprocess
import sys
import execute
import adapt
import full_inventory

# This is a bounded admission grammar, not a sandbox for arbitrary SecLang.
# No includes, file operators, hooks or persistent collections; JSON/form only.
VARIABLES = set('URLENCODED_ERROR REQBODY_PROCESSOR REQBODY_PROCESSOR_ERROR INBOUND_DATA_ERROR OUTBOUND_DATA_ERROR AUTH_TYPE REMOTE_HOST REMOTE_USER REQUEST_METHOD REQUEST_URI REQUEST_URI_RAW REQUEST_LINE REQUEST_PROTOCOL REQUEST_FILENAME REQUEST_BASENAME PATH_INFO QUERY_STRING REQUEST_HEADERS REQUEST_HEADERS_NAMES REQUEST_COOKIES REQUEST_COOKIES_NAMES ARGS ARGS_NAMES ARGS_GET ARGS_GET_NAMES ARGS_POST ARGS_POST_NAMES ARGS_COMBINED_SIZE REQUEST_BODY REQUEST_BODY_LENGTH RESPONSE_BODY RESPONSE_HEADERS RESPONSE_HEADERS_NAMES RESPONSE_STATUS RESPONSE_CONTENT_TYPE RESPONSE_CONTENT_LENGTH RESPONSE_PROTOCOL REMOTE_ADDR REMOTE_PORT SERVER_ADDR SERVER_PORT SERVER_NAME TX IP MATCHED_VAR MATCHED_VARS MATCHED_VAR_NAME MATCHED_VARS_NAMES RULE HIGHEST_SEVERITY REQBODY_ERROR REQBODY_ERROR_MSG REQBODY_PROCESSOR_ERROR_MSG MODSEC_BUILD WEBAPPID WEBSERVER_ERROR_LOG DURATION UNIQUE_ID TIME TIME_DAY TIME_EPOCH TIME_HOUR TIME_MIN TIME_MON TIME_SEC TIME_WDAY TIME_YEAR'.split())
OPERATORS = set('rx contains containsWord streq strmatch beginsWith endsWith within eq ge gt le lt pm unconditionalMatch validateByteRange'.lower().split())
TRANSFORMS = set('none lowercase uppercase trim trimLeft trimRight length urlDecode urlDecodeUni urlEncode compressWhitespace removeWhitespace replaceComments removeNulls replaceNulls hexEncode hexDecode base64Encode base64Decode'.lower().split())


def eligibility(case, http_version_token=None):
    probe = copy.deepcopy(case)
    probe['rules'] = []
    if 'http_version' in probe.get('request', {}):
        # Only versions represented by the checked-in REG corpus' lexical
        # sidecars are admitted. Never reconstruct a token from its JSON float.
        if http_version_token not in ('1.0', '1.1'):
            return 'http_version_lexical_token_not_staged'
        del probe['request']['http_version']
    reason = execute.eligibility(probe)
    if reason:
        return reason
    if not isinstance(case.get('rules'), list) or not all(isinstance(r, str) for r in case['rules']):
        return 'invalid_rules'
    for name, port in ((name, case.get(name, {}).get('port', 0)) for name in ('client', 'server')):
        if not 0 <= port <= 65535:
            return 'connection_port_unmapped'
    for name, value in execute.bridge.ordered_header_pairs(case.get('request', {}).get('headers', [])):
        if name.lower() == 'content-type' and value.lower().startswith('multipart/'):
            return 'multipart_processor_file_effects_not_admitted'
    for rule in case['rules']:
        for macro in re.findall(r'%\{([^}]+)\}', rule):
            if macro.split(':', 1)[0].split('.', 1)[0].upper() not in VARIABLES:
                return 'macro_variable_outside_inert_subset'
        if '\0' in rule or '\n' in rule or '\r' in rule:
            return 'multiline_or_cstring_rule_unmapped'
        if re.fullmatch(r'SecRuleEngine (?:On|Off|DetectionOnly)', rule, re.I):
            continue
        if re.fullmatch(r'Sec(?:Request|Response)BodyAccess (?:On|Off)', rule, re.I):
            continue
        if re.fullmatch(r'SecResponseBodyMimeType [a-zA-Z0-9 /*.+-]+', rule, re.I):
            continue
        if re.fullmatch(r'Sec(?:Request|Response)BodyLimit(?:Action)? (?:[0-9]+|Reject|ProcessPartial)', rule, re.I):
            continue
        if re.fullmatch(r'Sec(?:RequestBodyNoFilesLimit|RequestBodyJsonDepthLimit|ArgumentsLimit) [0-9]+', rule, re.I):
            continue
        if re.fullmatch(r'Sec(?:WebAppId|ComponentSignature) (?:[a-zA-Z0-9_./-]+|"[a-zA-Z0-9_./ -]+")', rule, re.I):
            continue
        if re.fullmatch(r'SecMarker [A-Za-z0-9_-]+', rule, re.I):
            continue
        if re.fullmatch(r'SecRuleRemoveById [0-9 -]+', rule, re.I):
            continue
        if re.fullmatch(r'SecRuleRemoveBy(?:Msg|Tag) [A-Za-z0-9_-]+', rule, re.I):
            continue
        update = re.fullmatch(r'SecRuleUpdateActionById [0-9]+ (\"(?:[^\"\\]|\\.)*\")', rule, re.I)
        admission_rule = 'SecAction ' + update[1] if update else rule
        target_update = re.fullmatch(r'SecRuleUpdateTargetBy(?:Id|Msg|Tag) [a-zA-Z0-9_-]+ ([\"a-zA-Z0-9_!:&|.\-/^$?()+*]+)', rule, re.I)
        if target_update:
            target = target_update[1].strip('\"')
            if all(v.lstrip('!&').split(':', 1)[0].split('.', 1)[0].upper() in VARIABLES
                   and v.lstrip('!&').split(':', 1)[0].split('.', 1)[0].upper() not in
                   {'IP', 'GLOBAL', 'RESOURCE', 'SESSION', 'USER'}
                   for v in target.split('|')):
                continue
            return 'variable_outside_inert_subset'
        m = re.fullmatch(r'SecRule ([A-Za-z0-9_!:&|.\-/^$?()+*]+) "((?:[^"\\]|\\.)*)" "((?:[^"\\]|\\.)*)"', admission_rule, re.I)
        a = re.fullmatch(r'Sec(?:Action|DefaultAction) "((?:[^"\\]|\\.)*)"', admission_rule, re.I)
        if m:
            for variable in m[1].split('|'):
                base = variable.lstrip('!&').split(':', 1)[0].split('.', 1)[0].upper()
                if base not in VARIABLES:
                    return 'variable_outside_inert_subset'
                if variable.lstrip('!&').split(':', 1)[-1].startswith('/') and not re.fullmatch(r'/[A-Za-z0-9_^$.*+?-]+/', variable.lstrip('!&').split(':', 1)[-1]):
                    return 'variable_selector_outside_inert_subset'
            op = m[2].lstrip('!')
            if op.startswith('@') and op.split(' ', 1)[0][1:].lower() not in OPERATORS:
                return 'operator_outside_inert_subset'
            if op.lower().startswith('@within '):
                parameter = op.split(' ', 1)[1]
                if not re.fullmatch(r'%\{(?:TX\.)?[A-Za-z0-9_./-]+\}|%\{TX:/[A-Za-z0-9_^$.*+?-]+/\}|/[A-Za-z0-9_./-]+/', parameter, re.I):
                    return 'within_parameter_outside_inert_subset'
            actions = m[3]
        elif a:
            actions = a[1]
        else:
            return 'rule_outside_paired_inert_subset'
        for action in re.split(r",(?=(?:[^']*'[^']*')*[^']*$)", actions):
            action = action.strip()
            if not action:
                continue
            # Updates must not acquire collection initialization or
            # persistent-namespace powers allowed on standalone SecAction.
            if update and (action.lower().startswith('initcol:') or
                           re.match(r"setvar:['\"]?!?(?:ip|global|resource|session|user)\.", action, re.I)):
                return 'update_action_outside_inert_subset'
            if re.fullmatch(r"(?:id:[0-9'\-]+|phase:(?:[1-5]|request|response|logging)|status:[1-5][0-9]{2}|pass|deny|block|drop|allow(?::(?:phase|request))?|log|nolog|auditlog|noauditlog|capture|chain|multiMatch|skip:[0-9]+|skipAfter:[A-Za-z0-9_-]+)", action, re.I):
                continue
            if re.fullmatch(r'ctl:(?:ruleEngine=(?:On|Off|DetectionOnly)|requestBodyAccess=(?:On|Off)|requestBodyProcessor=(?:JSON|URLENCODED)|ruleRemoveById=[0-9-]+|ruleRemoveByTag=[A-Za-z0-9_-]+|ruleRemoveTargetById=[0-9-]+;[A-Za-z0-9_:.-]+|ruleRemoveTargetByTag=[A-Za-z0-9_-]+;[A-Za-z0-9_:.-]+)', action, re.I):
                continue
            if re.fullmatch(r"redirect:'?(?:https?://|/)[a-zA-Z0-9 _./%{}:!?=+&-]*'?", action, re.I):
                continue
            if action.lower().startswith('t:') and action[2:].lower() in TRANSFORMS:
                continue
            if re.fullmatch(r"(?:msg|logdata|tag|ver|rev|severity|accuracy|maturity):'?[a-zA-Z0-9 _.,%{}:!+*/?=<>-]*'?", action, re.I):
                continue
            if re.fullmatch(r"setvar:'?!?tx\.[a-zA-Z0-9_.-]+(?:%\{tx\.[A-Za-z0-9_.-]+\})?(?:=[a-zA-Z0-9 _.,%{}:!+*/?=<>-]*)?'?", action, re.I):
                continue
            # Only an in-memory IP namespace with literal keys and bounded
            # integer lifetimes is safe for this single-transaction runner.
            # GLOBAL/RESOURCE and SESSION persistence remain held.
            if re.fullmatch(r"initcol:ip=(?:'[0-9A-Fa-f:.]+'|[0-9A-Fa-f:.]+)", action, re.I):
                continue
            if re.fullmatch(r"setvar:'?!?ip\.[a-zA-Z0-9_.-]+(?:=[a-zA-Z0-9_-]*)?'?", action, re.I):
                continue
            if re.fullmatch(r"expirevar:'?ip\.[a-zA-Z0-9_.-]+=[0-9]{1,9}'?", action, re.I):
                continue
            return 'action_outside_paired_inert_subset'
    return None


def native_frame(case, source_name="synthetic.json"):
    hx = execute.bridge.hx
    req, res = case['request'], case['response']
    fields = [hx(Path(source_name).name), str(len(case['rules']) - 1), *[hx(r) for r in case['rules'][1:]], hx(req['method']), hx(req['uri']), hx(req['http_version']), hx(case['client']['ip']), str(case['client']['port']), hx(case['server']['ip']), str(case['server']['port'])]
    def headers(obj):
        pairs = execute.bridge.ordered_header_pairs(obj['headers'])
        return [str(len(pairs)), *[hx(v) for p in pairs for v in p]]
    fields += headers(req) + [execute.bridge.upstream_body_bytes(req['body']).hex()] + headers(res) + [execute.bridge.upstream_body_bytes(res['body']).hex(), hx(res['protocol'])]
    return '\n'.join(fields) + '\n'


def native_observation(stdout):
    result = {'stages': [], 'messages': []}
    for line in stdout.splitlines():
        f = line.split('\t')
        if f[0] == 'load':
            result.update(kind='load_rejection' if int(f[1]) < 0 else 'execution', load_return=int(f[1]), parser_error=bytes.fromhex(f[2]).decode('utf-8', 'surrogateescape'))
        elif f[0] == 'stage':
            result['stages'].append({'stage': f[1], 'return': int(f[2]), 'status': int(f[3]), 'url': bytes.fromhex(f[4]).decode('utf-8', 'surrogateescape')})
        elif f[0] == 'status':
            result['http_code'] = int(f[1])
        elif f[0] == 'message':
            parts = f[1].split(':')
            if len(parts) != 6 or parts[2] not in ('0', '1'):
                raise ValueError('native_message_frame')
            result.setdefault('all_retained_messages', []).append(f[1])
            if parts[2] == '0':
                result['messages'].append(':'.join(parts[:2] + parts[3:]))
        elif f[0] in ('host_body', 'host_header', 'intervention', 'metadata_snapshot', 'message_metadata', 'audit_destination'):
            result.setdefault('public_host_observations', []).append(f)
        elif f[0] == 'runtime':
            result['runtime'] = bytes.fromhex(f[1]).decode('utf-8', 'surrogateescape')
        elif f[0] in ('debug', 'error', 'audit'):
            result[f[0]] = bytes.fromhex(f[1]).decode('utf-8', 'surrogateescape')
        else:
            raise ValueError('native_unknown_frame')
    if result.get('kind') not in ('load_rejection', 'execution') or 'debug' not in result or 'error' not in result:
        raise ValueError('native_incomplete_frame')
    if 'v3.0.17' not in result.get('runtime', ''):
        raise ValueError('native_runtime_not_v3_0_17')
    if result['kind'] == 'execution' and [s['stage'] for s in result['stages']] != ['connection', 'uri', *execute.PHASES]:
        raise ValueError('native_incomplete_stage_sequence')
    return result


# Keep the existing public test/import entry point.
from observations import configured_audit_observation, assertions, compare_messages, decode_classifications, compare_host_channels, execution_evidence


def expand_include_source_map(rules, source_map):
    """Expand exact Include directives using only caller-supplied logical sources.

    The map has ``allowed`` names and ``sources`` content members. Successful
    reads are returned in encounter order. No path is opened or normalized.
    """
    if not isinstance(source_map, dict) or set(source_map) != {'allowed', 'sources'}:
        raise ValueError('include_source_map_shape')
    allowed, sources = source_map['allowed'], source_map['sources']
    if not isinstance(allowed, list) or not isinstance(sources, dict):
        raise ValueError('include_source_map_shape')
    receipts, expanded = [], []

    def visit(lines, active):
        for line in lines:
            match = re.fullmatch(r'Include ([A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*)', line)
            if not match:
                # A directive-shaped line must never fall through to the
                # ordinary rule admission path. In particular, malformed
                # paths must fail before either engine can open them.
                if re.match(r'(?i)^Include(?:\s|$)', line):
                    raise ValueError('include_invalid_directive:' + line)
                expanded.append(line)
                continue
            name = match[1]
            if name.startswith('/') or any(part in ('', '.', '..') for part in name.split('/')):
                raise ValueError('include_invalid_name:' + name)
            if name not in allowed:
                raise ValueError('include_outside_map:' + name)
            if name not in sources:
                raise ValueError('include_missing:' + name)
            if name in active:
                raise ValueError('include_cycle:' + name)
            receipts.append(name)
            content = sources[name]
            if not isinstance(content, str):
                raise ValueError('include_source_not_text:' + name)
            visit(content.splitlines(), active | {name})

    visit(rules, set())
    return expanded, receipts


def comparison(native, rust):
    if native['kind'] == 'load_rejection' or rust['kind'] == 'load_rejection':
        return {'load_acceptance': 'same' if native['kind'] == rust['kind'] else 'different', 'coverage': 'load_only'}
    if rust['kind'] not in ('acceptance', 'rejection'):
        return {'coverage': 'incomplete_execution', 'outcome': 'held',
                'load_acceptance': 'same', 'rust_execution_evidence': execution_evidence(rust)}
    ns = [(s['stage'], s.get('status', 0), s.get('url', '')) for s in native['stages'][2:]]
    rs = [(s['stage'], s.get('status', 0), bytes.fromhex(s.get('path_utf8_hex', s.get('path_hex', ''))).decode('utf-8', 'surrogateescape')) for s in rust['stages']]
    messages, mapping, classified = compare_messages(native, rust)
    return {'load_acceptance': 'same', 'phase_interventions': 'same' if ns == rs else 'different',
            'http_status': 'same' if native['http_code'] == rust['http_code'] else 'different',
            'ordinary_retained_message_phase_ids_and_payloads': messages, 'ordinary_message_mapping': mapping,
            'classified_retained_messages': classified,
            'native_phase_returns': [s['return'] for s in native['stages']],
            'rust_phase_returns': 'typed Outcome; no native integer equivalence assumed',
            'coverage': 'partial', 'uncompared': ['complete debug/error/audit semantics', 'captures and collections not exposed to later rules or host', 'severity/version/revision metadata and disruptive message records', 'connection/URI separate return values']}


def replay(record, rust_binary, native_binary, pcre=execute.matcher.pcre_search, *, full=None,
           ordinary_observations=False):
    # Pin relative executable arguments before changing child cwd.
    rust_binary = Path(rust_binary).resolve()
    native_binary = Path(native_binary).resolve()
    result = copy.deepcopy(record)
    result.update(actual={'status': 'held'}, assertion='held', held_reasons=[], sides={})
    replay_record = copy.deepcopy(record)
    receipts = []
    if 'include_source_map' in replay_record:
        try:
            metadata = replay_record['metadata']
            metadata['rules'], receipts = expand_include_source_map(
                metadata['rules'], replay_record.pop('include_source_map'))
            result['include_source_map'] = {'receipts': receipts}
        except (ValueError, TypeError, KeyError, AttributeError) as error:
            result.update(fault='include_source_map_rejected', diagnostic=str(error))
            result['held_reasons'].append('include_source_map_rejected')
            return result
    reason = (eligibility if full is None else full_inventory.eligibility)(replay_record['metadata'], replay_record.get('request_http_version_token'))
    if reason:
        result['held_reasons'].append(reason)
        return result
    try:
        case = execute.prepared_case(replay_record)
        if replay_record.get('request_http_version_token') is not None:
            case['request']['http_version'] = replay_record['request_http_version_token']
        frames = {'native': native_frame(case, replay_record['source']), 'rust': execute.bridge.frame(case) + '\n'}
    except (ValueError, TypeError, KeyError, AttributeError) as error:
        result.update(fault='harness_fault', diagnostic=str(error))
        result['held_reasons'].append('input_projection_fault')
        return result
    result['actual'] = {'status': 'paired_partial'}
    result['execution'] = dict(frames=frames, rules_source=execute.bridge.engine_rule_source(case['rules']), prelude=execute.PRELUDE)
    for side, command in [('native', [str(native_binary)]), ('rust', [str(rust_binary), '--regression-observation-contract'])]:
        if full is not None or ordinary_observations:
            command.append('--full-observations' if side == 'native' else '--regression-full-observations')
            if side == 'rust':
                command.extend(['--regression-source-name', Path(record['source']).name])
            if side == 'rust' and getattr(full, 'configured_audit', False):
                command.append('--regression-configured-audit')
        entry = {'command': command}
        result['sides'][side] = entry
        try:
            runner = subprocess.run if full is None else lambda command, **kwargs: full.run(record['case_id'], side, command, **kwargs)
            # REG's harness executes from the upstream test directory. Keep
            # that effective cwd scoped to each child (never chdir this process).
            # The isolated runner recreates that directory as /test itself.
            cwd = None if full is not None else full_inventory.SOURCE / 'test'
            child = runner(command, input=frames[side], text=True, capture_output=True,
                           timeout=30, check=False, **({'cwd': cwd} if cwd is not None else {}))
            entry['raw'] = dict(stdout=child.stdout, stderr=child.stderr, returncode=child.returncode)
            if child.returncode:
                raise ValueError('process_fault')
            if side == 'native':
                actual = native_observation(child.stdout)
            else:
                lines = child.stdout.splitlines()
                if len(lines) != 1:
                    raise ValueError('rust_response_cardinality')
                fields = lines[0].split('\t')
                if full is not None or ordinary_observations:
                    if len(fields) != 6:
                        raise ValueError('rust_full_observation_frame')
                    host_observation = bytes.fromhex(fields.pop()).decode('utf-8', 'surrogateescape')
                status, observation, debug_hex, messages_hex, classes_hex = fields
                parsers = dict(observed=execute.bridge.parse_observation, load_error=execute.bridge.parse_load_error, execution_error=execute.bridge.parse_stage_error)
                if status not in parsers:
                    raise ValueError('rust_frame_error')
                actual = parsers[status](observation)
                actual.update(debug=bytes.fromhex(debug_hex).decode('utf-8', 'surrogateescape'), error=None, messages=bytes.fromhex(messages_hex).decode('utf-8', 'surrogateescape').splitlines())
                if full is not None or ordinary_observations:
                    actual['public_host_observations'] = [line.split('\t') for line in host_observation.splitlines()]
                    # Keep each actual occurrence and its optional byte fields;
                    # do not flatten missing fields into empty strings.
                    ordinary = [f for f in actual['public_host_observations'] if f[0] == 'ordinary_log_record']
                    actual['ordinary_log_records'] = parse_ordinary_log_records(ordinary)
                    server = [f for f in actual['public_host_observations'] if f[0] == 'server_error']
                    if len(server) > 1 or any(len(f) != 2 for f in server):
                        raise ValueError('rust_server_error_frame')
                    unavailable = [f for f in actual['public_host_observations'] if f[0] == 'server_error_unavailable']
                    if len(unavailable) > 1 or server and unavailable or any(len(f) != 2 for f in unavailable):
                        raise ValueError('rust_server_error_availability_frame')
                    actual['error'] = bytes.fromhex(server[0][1]).decode('utf-8', 'surrogateescape') if server else None
                    actual['error_unavailable'] = unavailable[0][1] if unavailable else None
                    audit = [f for f in actual['public_host_observations'] if f[0] == 'audit']
                    actual['audit'] = bytes.fromhex(audit[0][1]).decode('utf-8', 'surrogateescape') if audit else None
                actual['message_classifications'] = decode_classifications(classes_hex, len(actual['messages']))
                if actual['kind'] in ('acceptance', 'rejection'):
                    actual['http_code'] = next((s['status'] for s in reversed(actual['stages']) if 'status' in s), 200)
            if full is not None and getattr(full, 'configured_audit', False):
                effects = json.loads((full.output / 'effects' / record['case_id'] / (side + '.json')).read_text())
                configured_audit_observation(actual, effects)
            entry['actual'] = actual
            entry['execution_evidence'] = execution_evidence(actual)
            if full is not None:
                entry['resource_available'] = full.capabilities.get(record['metadata'].get('resource'), True)
                entry['environment_contract'] = 'disposable identical image fixtures; sockets denied; no original edits'
            entry['checks'] = assertions(record['expected'], actual, side, pcre)
            values = [c['outcome'] for c in entry['checks'].values()]
            entry['assertion'] = 'failed' if 'failed' in values else 'held' if 'held' in values else 'passed'
        except (ValueError, KeyError, IndexError, TypeError, OSError, subprocess.SubprocessError, RuntimeError) as error:
            entry.update(assertion='held', fault='harness_fault', diagnostic=str(error))
    if all('actual' in s and 'fault' not in s for s in result['sides'].values()):
        result['comparison'] = comparison(result['sides']['native']['actual'], result['sides']['rust']['actual'])
        if full is not None:
            result['comparison']['public_host_channels'] = compare_host_channels(result['sides']['native']['actual'], result['sides']['rust']['actual'])
    result['held_reasons'].append('partial_observables_not_full_compatibility')
    return result


def parse_ordinary_log_records(frames):
    """Decode actual framed public occurrences, retaining absent vs empty bytes."""
    records = []
    for frame in frames:
        if len(frame) != 7 or frame[0] != 'ordinary_log_record':
            raise ValueError('rust_ordinary_log_record_frame')
        try:
            message = None if frame[5] == '-' else bytes.fromhex(frame[5][1:]).decode('utf-8', 'surrogateescape')
            data = None if frame[6] == '-' else bytes.fromhex(frame[6][1:]).decode('utf-8', 'surrogateescape')
            if frame[5] != '-' and not frame[5].startswith('+'):
                raise ValueError('message_presence_tag')
            if frame[6] != '-' and not frame[6].startswith('+'):
                raise ValueError('data_presence_tag')
            records.append(dict(transaction_id=int(frame[1]), phase=int(frame[2]),
                                rule_id=int(frame[3]),
                                origin=bytes.fromhex(frame[4]).decode('utf-8', 'surrogateescape'),
                                message=message, data=data))
        except (ValueError, IndexError) as error:
            raise ValueError('rust_ordinary_log_record_frame') from error
    return records


# Manually inspected ordinary local fixtures only. No regex-limit, malformed body,
# XML, CRS attack/protocol or external-resource originals are admitted here.
ORDINARY_AUDIT_CASES = frozenset({
    *('auditlog.json#' + str(n) for n in range(5, 10)),
    'issue-2000.json#1', 'issue-2196.json#1', 'action-ctl_audit_engine.json#1',
})

BENIGN_INCOMPLETE_CASES = frozenset({
    'action-setrsc.json#1', 'action-skip.json#1', 'action-skip.json#3',
    'collection-resource.json#1', 'collection-resource.json#2',
    'collection-tx-with-macro.json#2', 'issue-1831.json#3', 'variable-RULE.json#7',
    *('variable-' + name + '.json#1' for name in
      ('TIME', 'TIME_DAY', 'TIME_HOUR', 'TIME_MIN', 'TIME_MON', 'TIME_SEC', 'TIME_WDAY', 'TIME_YEAR')),
})

# Original issue-2296 cases are local and use only bounded TX metadata,
# capture, regex selectors and @within; keep their scope explicit.
ISSUE_2296_TX_CASES = frozenset({'issue-2296.json#6', 'issue-2296.json#7'})

# Manually screened originals: only local method comparisons and message macros;
# no uploads, credentials, hooks, persistence, resource files, or remote traffic.
ORDINARY_SERVER_CASES = frozenset({
    *(f'misc-escaped-quote-after-macro-expansion.json#{i}' for i in range(1, 6)),
    'variable-REQUEST_METHOD.json#1',
})

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path)
    parser.add_argument('--execute-file', action='append', default=[], help='Explicit local functional file names; all other records held')
    parser.add_argument('--complete-inventory', action='store_true', help='Exact pinned inventory; isolated local resources, no external fetches')
    parser.add_argument('--ordinary-server-logs', action='store_true', help='Pinned screened ordinary original server-log subset; all others held')
    parser.add_argument('--ordinary-audit', action='store_true', help='Screened unchanged ordinary audit originals; actual configured files in disposable roots')
    parser.add_argument('--benign-incomplete', action='store_true', help='Pinned, manually inspected local subset of T2843 incomplete originals; all other cases held')
    parser.add_argument('--issue-2296-tx', action='store_true', help='Execute only the two screened issue-2296 TX selector cases')
    parser.add_argument('--selection', type=Path, help='JSON list of explicit local functional file names')
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    bounded = (args.ordinary_server_logs, args.ordinary_audit, args.benign_incomplete, args.issue_2296_tx)
    if sum(bounded) > 1 or any(bounded) and (args.complete_inventory or args.selection or args.execute_file):
        parser.error('bounded selections are exclusive with other selections')
    if args.output.resolve().is_relative_to(args.root.resolve()):
        parser.error('output must be outside original root')
    args.output.mkdir(parents=True, exist_ok=False)
    repo = Path(__file__).resolve().parents[2]
    flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
    command = ['g++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(Path(__file__).with_name('native.cpp')), *flags, '-o', str(args.output / 'native')]
    subprocess.run(command, check=True)
    pcre_command = ['g++', '-std=c++17', '-DMODSECURITY_REG_PREDICATES', str(execute.matcher.PCRE_HELPER), *subprocess.check_output(['pkg-config', '--cflags', '--libs', 'libpcre2-8'], text=True).split(), '-o', str(args.output / 'pcre-match')]
    subprocess.run(pcre_command, check=True)
    execute.matcher._pcre_binary = (args.output / 'pcre-match').resolve()
    files, results = [], []
    resources = full_inventory.verify_originals(args.root) if args.complete_inventory or args.benign_incomplete or args.ordinary_audit or args.ordinary_server_logs or args.issue_2296_tx else None
    full = full_inventory.IsolatedRunner(args.output, [args.rust.resolve(), (args.output / 'native').resolve()]) if args.complete_inventory or args.benign_incomplete or args.ordinary_audit or args.ordinary_server_logs or args.issue_2296_tx else None
    if full is not None:
        full.configured_audit = args.ordinary_audit
    selected, seen = set(args.execute_file), set()
    if args.selection:
        names = json.loads(args.selection.read_text())
        if not isinstance(names, list) or not all(isinstance(n, str) for n in names):
            parser.error('selection must be a list of file names')
        selected.update(names)
    for path in sorted(args.root.rglob('*.json')):
        entry, records = adapt.stage(path, args.root)
        files.append(entry)
        if args.complete_inventory or args.benign_incomplete or args.ordinary_server_logs or args.ordinary_audit or args.issue_2296_tx or entry['source'] in selected:
            seen.add(entry['source'])
            destination = args.output / 'inputs' / entry['source']
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(path.read_bytes())
        for failure in entry.get('case_failures', []):
            results.append(dict(case_id=f"{entry['source']}#{failure['ordinal']}", source=entry['source'], source_sha256=entry['sha256'], assertion='held', held_reasons=['staging_failure: '+failure['error']]))
        for record in records:
            if args.complete_inventory or record['case_id'] in ORDINARY_SERVER_CASES and args.ordinary_server_logs or record['case_id'] in BENIGN_INCOMPLETE_CASES and args.benign_incomplete or record['case_id'] in ORDINARY_AUDIT_CASES and args.ordinary_audit or record['case_id'] in ISSUE_2296_TX_CASES and args.issue_2296_tx or entry['source'] in selected:
                results.append(replay(record, args.rust.resolve(), (args.output / 'native').resolve(), full=full))
            else:
                record.update(assertion='held', held_reasons=[
                    full_inventory.eligibility(record['metadata'], record.get('request_http_version_token'))
                    or ('not_selected_ordinary_audit' if args.ordinary_audit else 'not_selected_benign_followup' if args.benign_incomplete else 'not_selected_offline_scope')])
                results.append(record)
    if full is not None:
        (args.output/'isolation.json').write_text(json.dumps(dict(commands=full.commands, capabilities=full.capabilities, resources=resources, environment_files=full.environment_files), indent=2)+'\n')
        full.close()
    sources = [Path(full_inventory.__file__), Path(__file__), Path(__file__).with_name('native.cpp'), Path(execute.__file__), Path(adapt.__file__), Path(__file__).with_name('observations.py'), execute.SHARED / 'run_rust_batch.py', execute.SHARED / 'run_batch.py', execute.SHARED / 'rust-replay/src/main.rs', execute.matcher.PCRE_HELPER]
    for source in sources:
        dest = args.output / 'sources' / source.relative_to(repo)
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(source.read_bytes())
    executed = [r for r in results if r.get('sides')]
    manifest = dict(sha=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(), command=sys.argv, files=files, unknown_selected_files=sorted(selected-seen), source_archive_sha256=execute.digest('/opt/modsecurity-v3.0.17.tar.gz'), cargo_lock_sha256=execute.digest(repo/'Cargo.lock'), rust_binary_sha256=execute.digest(args.rust), native_binary_sha256=execute.digest(args.output/'native'), native_build=command, pcre_build=pcre_command, sources={str(s.relative_to(repo)):execute.digest(s) for s in sources}, environment={k:v for k,v in execute.os.environ.items() if k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_BUILD_TARGET','CC','CXX')}, rustc=subprocess.check_output(['rustc','-Vv'],text=True), python=sys.version, native_linkage=subprocess.check_output(['ldd', str(args.output/'native')],text=True), native_version=subprocess.check_output(['pkg-config','--modversion','modsecurity'],text=True).strip(), platform=execute.platform.platform(), summary=dict(inventory_records=len(results), paired_attempts=len(executed), side_assertions={side:dict(collections.Counter(r['sides'][side]['assertion'] for r in executed)) for side in ('native','rust')}, assertion_checks={side:dict(collections.Counter(('explicit:' if c['explicit'] else 'upstream_default:') + c['outcome'] for r in executed for c in r['sides'][side].get('checks', {}).values())) for side in ('native','rust')}, holds=dict(collections.Counter(reason for r in results for reason in r.get('held_reasons',[]))), comparisons=dict(collections.Counter(json.dumps(r.get('comparison',{}),sort_keys=True) for r in executed)), completion_claim=False))
    (args.output/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (args.output/'results.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=True)+'\n' for r in results))
    if selected-seen or not files or any(r.get('fault') for r in results) or any(s.get('fault') for r in executed for s in r['sides'].values()):
        return 2
    return int(any(s['assertion'] != 'passed' for r in executed for s in r['sides'].values())
               or any(r.get('comparison', {}).get('coverage') == 'incomplete_execution' for r in executed))

if __name__ == '__main__':
    raise SystemExit(main())
