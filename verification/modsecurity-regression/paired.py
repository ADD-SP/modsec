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

# This is a bounded admission grammar, not a sandbox for arbitrary SecLang.
# No includes, file operators, hooks, persistent collections or body processors.
VARIABLES = set('REQUEST_METHOD REQUEST_URI REQUEST_URI_RAW REQUEST_LINE REQUEST_PROTOCOL REQUEST_FILENAME REQUEST_BASENAME PATH_INFO QUERY_STRING REQUEST_HEADERS REQUEST_HEADERS_NAMES REQUEST_COOKIES REQUEST_COOKIES_NAMES ARGS ARGS_NAMES ARGS_GET ARGS_GET_NAMES ARGS_POST ARGS_POST_NAMES ARGS_COMBINED_SIZE REQUEST_BODY REQUEST_BODY_LENGTH RESPONSE_BODY RESPONSE_HEADERS RESPONSE_HEADERS_NAMES RESPONSE_STATUS RESPONSE_CONTENT_TYPE RESPONSE_CONTENT_LENGTH RESPONSE_PROTOCOL REMOTE_ADDR REMOTE_PORT SERVER_ADDR SERVER_PORT SERVER_NAME TX MATCHED_VAR MATCHED_VARS MATCHED_VAR_NAME MATCHED_VARS_NAMES RULE HIGHEST_SEVERITY'.split())
OPERATORS = set('rx contains containsWord streq strmatch beginsWith endsWith within eq ge gt le lt pm unconditionalMatch'.lower().split())
TRANSFORMS = set('none lowercase uppercase trim trimLeft trimRight length urlDecode urlDecodeUni urlEncode compressWhitespace removeWhitespace replaceComments removeNulls replaceNulls hexEncode hexDecode base64Encode base64Decode'.lower().split())


def eligibility(case):
    probe = copy.deepcopy(case)
    probe['rules'] = []
    reason = execute.eligibility(probe)
    if reason:
        return reason
    if not isinstance(case.get('rules'), list) or not all(isinstance(r, str) for r in case['rules']):
        return 'invalid_rules'
    for rule in case['rules']:
        if '\0' in rule or '\n' in rule or '\r' in rule:
            return 'multiline_or_cstring_rule_unmapped'
        if re.fullmatch(r'SecRuleEngine (?:On|Off|DetectionOnly)', rule, re.I):
            continue
        if re.fullmatch(r'Sec(?:Request|Response)BodyAccess (?:On|Off)', rule, re.I):
            continue
        if re.fullmatch(r'SecResponseBodyMimeType [a-zA-Z0-9 /*.+-]+', rule, re.I):
            continue
        m = re.fullmatch(r'SecRule ([A-Za-z0-9_!:&|.\-/]+) "([^"\\]*)" "([^"\\]*)"', rule, re.I)
        a = re.fullmatch(r'Sec(?:Action|DefaultAction) "([^"\\]*)"', rule, re.I)
        if m:
            for variable in m[1].split('|'):
                if variable.lstrip('!&').split(':', 1)[0] not in VARIABLES:
                    return 'variable_outside_inert_subset'
            op = m[2].lstrip('!')
            if op.startswith('@') and op.split(' ', 1)[0][1:].lower() not in OPERATORS:
                return 'operator_outside_inert_subset'
            actions = m[3]
        elif a:
            actions = a[1]
        else:
            return 'rule_outside_paired_inert_subset'
        for action in re.split(r",(?=(?:[^']*'[^']*')*[^']*$)", actions):
            if re.fullmatch(r'(?:id:[0-9]+|phase:(?:[1-5]|request|response|logging)|status:[1-5][0-9]{2}|pass|deny|block|allow(?::(?:phase|request))?|log|nolog|auditlog|noauditlog|capture|chain|multiMatch|skip:[0-9]+)', action, re.I):
                continue
            if action.lower().startswith('t:') and action[2:].lower() in TRANSFORMS:
                continue
            if re.fullmatch(r"(?:msg|logdata|tag|ver|rev|severity|accuracy|maturity):'?[a-zA-Z0-9 _.,%{}:!+*/?=<>-]*'?", action, re.I):
                continue
            if re.fullmatch(r"setvar:'?!?tx\.[a-zA-Z0-9_.-]+(?:=[a-zA-Z0-9 _.,%{}:!+*/?=<>-]*)?'?", action, re.I):
                continue
            return 'action_outside_paired_inert_subset'
    return None


def native_frame(case):
    hx = execute.bridge.hx
    req, res = case['request'], case['response']
    fields = [str(len(case['rules']) - 1), *[hx(r) for r in case['rules'][1:]], hx(req['method']), hx(req['uri']), hx(req['http_version']), hx(case['client']['ip']), str(case['client']['port']), hx(case['server']['ip']), str(case['server']['port'])]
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
            result.update(kind='load_rejection' if int(f[1]) < 0 else 'execution', load_return=int(f[1]), parser_error=bytes.fromhex(f[2]).decode())
        elif f[0] == 'stage':
            result['stages'].append({'stage': f[1], 'return': int(f[2]), 'status': int(f[3]), 'url': bytes.fromhex(f[4]).decode()})
        elif f[0] == 'status':
            result['http_code'] = int(f[1])
        elif f[0] == 'message':
            result['messages'].append(f[1])
        elif f[0] in ('debug', 'error'):
            result[f[0]] = bytes.fromhex(f[1]).decode()
        else:
            raise ValueError('native_unknown_frame')
    if result.get('kind') not in ('load_rejection', 'execution') or 'debug' not in result or 'error' not in result:
        raise ValueError('native_incomplete_frame')
    if result['kind'] == 'execution' and [s['stage'] for s in result['stages']] != ['connection', 'uri', *execute.PHASES]:
        raise ValueError('native_incomplete_stage_sequence')
    return result


def assertions(expected, actual, side, pcre):
    checks = {}
    for key, value in {**dict(http_code=200, debug_log='', error_log='', audit_log='', parser_error=''), **expected}.items():
        check = dict(expected=value, explicit=key in expected, outcome='held', observed=None)
        checks[key] = check
        if actual['kind'] == 'load_rejection':
            if key != 'parser_error':
                check['reason'] = 'upstream_load_branch_not_reached'
                continue
            subject = actual.get('parser_error', actual.get('reason', ''))
            check.update(observed=subject, outcome='passed' if value and pcre(value.encode(), subject.encode()) else 'failed')
            continue
        if actual['kind'] not in ('execution', 'acceptance', 'rejection'):
            check['reason'] = 'execution_incomplete'
        elif key == 'http_code' and type(value) is int:
            check.update(observed=actual['http_code'], outcome='passed' if actual['http_code'] == value else 'failed')
        elif key == 'parser_error':
            check.update(observed='', outcome='failed' if value else 'passed')
        elif key in ('debug_log', 'error_log') and isinstance(value, str):
            subject = actual['debug' if key == 'debug_log' else 'error']
            if subject is None:
                check.update(outcome='passed' if not value else 'held', reason='empty_predicate' if not value else 'server_log_rendering_unavailable')
                continue
            matched = pcre(value.encode(), subject.encode())
            check.update(observed=subject, predicate_matched=matched, predicate_outcome='passed' if matched else 'failed', outcome='passed' if matched else 'failed')
            if side == 'rust' and key == 'debug_log' and value:
                check.update(outcome='held', reason='bounded_debug_not_complete_native_contract')
        elif key == 'audit_log' and not value:
            check.update(outcome='passed', reason='upstream_empty_audit_noop')
        else:
            check['reason'] = 'assertion_mapping_unavailable'
    return checks


def comparison(native, rust):
    if native['kind'] == 'load_rejection' or rust['kind'] == 'load_rejection':
        return {'load_acceptance': 'same' if native['kind'] == rust['kind'] else 'different', 'coverage': 'load_only'}
    if rust['kind'] not in ('acceptance', 'rejection'):
        return {'coverage': 'incomplete_execution', 'outcome': 'held'}
    ns = [(s['stage'], s.get('status', 0), s.get('url', '')) for s in native['stages'][2:]]
    rs = [(s['stage'], s.get('status', 0), bytes.fromhex(s.get('path_hex', '')).decode()) for s in rust['stages']]
    return {'load_acceptance': 'same', 'phase_interventions': 'same' if ns == rs else 'different',
            'http_status': 'same' if native['http_code'] == rust['http_code'] else 'different',
            'retained_message_phase_ids': 'same' if native['messages'] == rust['messages'] else 'different',
            'native_phase_returns': [s['return'] for s in native['stages']],
            'rust_phase_returns': 'typed Outcome; no native integer equivalence assumed',
            'coverage': 'partial', 'uncompared': ['complete debug/error/audit semantics', 'captures and collections not exposed to later rules or host', 'message payload metadata', 'connection/URI separate return values']}


def replay(record, rust_binary, native_binary, pcre=execute.matcher.pcre_search):
    result = copy.deepcopy(record)
    result.update(assertion='held', held_reasons=[], sides={})
    reason = eligibility(record['metadata'])
    if reason:
        result['held_reasons'].append(reason)
        return result
    case = execute.prepared_case(record)
    frames = {'native': native_frame(case), 'rust': execute.bridge.frame(case) + '\n'}
    result['execution'] = dict(frames=frames, rules_source=execute.bridge.engine_rule_source(case['rules']), prelude=execute.PRELUDE)
    for side, command in [('native', [str(native_binary)]), ('rust', [str(rust_binary), '--regression-host-feedback'])]:
        entry = {'command': command}
        result['sides'][side] = entry
        try:
            child = subprocess.run(command, input=frames[side], text=True, capture_output=True, timeout=30, check=False)
            entry['raw'] = dict(stdout=child.stdout, stderr=child.stderr, returncode=child.returncode)
            if child.returncode:
                raise ValueError('process_fault')
            if side == 'native':
                actual = native_observation(child.stdout)
            else:
                lines = child.stdout.splitlines()
                if len(lines) != 1:
                    raise ValueError('rust_response_cardinality')
                status, observation, debug_hex, messages_hex = lines[0].split('\t')
                parsers = dict(observed=execute.bridge.parse_observation, load_error=execute.bridge.parse_load_error, execution_error=execute.bridge.parse_stage_error)
                if status not in parsers:
                    raise ValueError('rust_frame_error')
                actual = parsers[status](observation)
                actual.update(debug=bytes.fromhex(debug_hex).decode(), error=None, messages=bytes.fromhex(messages_hex).decode().splitlines())
                if actual['kind'] in ('acceptance', 'rejection'):
                    actual['http_code'] = next((s['status'] for s in reversed(actual['stages']) if 'status' in s), 200)
            entry['actual'] = actual
            entry['checks'] = assertions(record['expected'], actual, side, pcre)
            values = [c['outcome'] for c in entry['checks'].values()]
            entry['assertion'] = 'failed' if 'failed' in values else 'held' if 'held' in values else 'passed'
        except (ValueError, KeyError, TypeError, OSError, subprocess.SubprocessError, RuntimeError) as error:
            entry.update(assertion='held', fault='harness_fault', diagnostic=str(error))
    if all('actual' in s and 'fault' not in s for s in result['sides'].values()):
        result['comparison'] = comparison(result['sides']['native']['actual'], result['sides']['rust']['actual'])
    result['held_reasons'].append('partial_observables_not_full_compatibility')
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path)
    parser.add_argument('--execute-file', action='append', default=[], help='Explicit local functional file names; all other records held')
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if args.output.resolve().is_relative_to(args.root.resolve()):
        parser.error('output must be outside original root')
    args.output.mkdir(parents=True, exist_ok=False)
    repo = Path(__file__).resolve().parents[2]
    flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
    command = ['g++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(Path(__file__).with_name('native.cpp')), *flags, '-o', str(args.output / 'native')]
    subprocess.run(command, check=True)
    pcre_command = ['g++', '-std=c++17', str(execute.matcher.PCRE_HELPER), *subprocess.check_output(['pkg-config', '--cflags', '--libs', 'libpcre2-8'], text=True).split(), '-o', str(args.output / 'pcre-match')]
    subprocess.run(pcre_command, check=True)
    execute.matcher._pcre_binary = (args.output / 'pcre-match').resolve()
    files, results = [], []
    selected, seen = set(args.execute_file), set()
    for path in sorted(args.root.rglob('*.json')):
        entry, records = adapt.stage(path, args.root)
        files.append(entry)
        if entry['source'] in selected:
            seen.add(entry['source'])
            destination = args.output / 'inputs' / entry['source']
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(path.read_bytes())
        for failure in entry.get('case_failures', []):
            results.append(dict(case_id=f"{entry['source']}#{failure['ordinal']}", source=entry['source'], source_sha256=entry['sha256'], assertion='held', held_reasons=['staging_failure: '+failure['error']]))
        for record in records:
            if entry['source'] in selected:
                results.append(replay(record, args.rust.resolve(), (args.output / 'native').resolve()))
            else:
                record.update(assertion='held', held_reasons=['not_selected_offline_scope'])
                results.append(record)
    sources = [Path(__file__), Path(__file__).with_name('native.cpp'), Path(execute.__file__), Path(adapt.__file__), execute.SHARED / 'run_rust_batch.py', execute.SHARED / 'run_batch.py', execute.SHARED / 'rust-replay/src/main.rs', execute.matcher.PCRE_HELPER]
    for source in sources:
        dest = args.output / 'sources' / source.relative_to(repo)
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(source.read_bytes())
    executed = [r for r in results if r.get('sides')]
    manifest = dict(sha=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(), command=sys.argv, files=files, unknown_selected_files=sorted(selected-seen), source_archive_sha256=execute.digest('/opt/modsecurity-v3.0.17.tar.gz'), cargo_lock_sha256=execute.digest(repo/'Cargo.lock'), rust_binary_sha256=execute.digest(args.rust), native_binary_sha256=execute.digest(args.output/'native'), native_build=command, pcre_build=pcre_command, sources={str(s.relative_to(repo)):execute.digest(s) for s in sources}, environment={k:v for k,v in execute.os.environ.items() if k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_BUILD_TARGET','CC','CXX')}, rustc=subprocess.check_output(['rustc','-Vv'],text=True), python=sys.version, native_version=subprocess.check_output(['pkg-config','--modversion','modsecurity'],text=True).strip(), platform=execute.platform.platform(), summary=dict(inventory_records=len(results), paired_attempts=len(executed), side_assertions={side:dict(collections.Counter(r['sides'][side]['assertion'] for r in executed)) for side in ('native','rust')}, holds=dict(collections.Counter(reason for r in results for reason in r.get('held_reasons',[]))), comparisons=dict(collections.Counter(json.dumps(r.get('comparison',{}),sort_keys=True) for r in executed)), completion_claim=False))
    (args.output/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (args.output/'results.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=True)+'\n' for r in results))
    if selected-seen or not files or any(s.get('fault') for r in executed for s in r['sides'].values()):
        return 2
    return int(any(s['assertion']=='failed' for r in executed for s in r['sides'].values()))

if __name__ == '__main__':
    raise SystemExit(main())
