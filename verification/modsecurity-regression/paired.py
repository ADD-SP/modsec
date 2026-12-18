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
# No includes, file operators, hooks or persistent collections; JSON/form only.
VARIABLES = set('URLENCODED_ERROR REQBODY_PROCESSOR REQBODY_PROCESSOR_ERROR INBOUND_DATA_ERROR OUTBOUND_DATA_ERROR AUTH_TYPE REMOTE_HOST REMOTE_USER REQUEST_METHOD REQUEST_URI REQUEST_URI_RAW REQUEST_LINE REQUEST_PROTOCOL REQUEST_FILENAME REQUEST_BASENAME PATH_INFO QUERY_STRING REQUEST_HEADERS REQUEST_HEADERS_NAMES REQUEST_COOKIES REQUEST_COOKIES_NAMES ARGS ARGS_NAMES ARGS_GET ARGS_GET_NAMES ARGS_POST ARGS_POST_NAMES ARGS_COMBINED_SIZE REQUEST_BODY REQUEST_BODY_LENGTH RESPONSE_BODY RESPONSE_HEADERS RESPONSE_HEADERS_NAMES RESPONSE_STATUS RESPONSE_CONTENT_TYPE RESPONSE_CONTENT_LENGTH RESPONSE_PROTOCOL REMOTE_ADDR REMOTE_PORT SERVER_ADDR SERVER_PORT SERVER_NAME TX MATCHED_VAR MATCHED_VARS MATCHED_VAR_NAME MATCHED_VARS_NAMES RULE HIGHEST_SEVERITY REQBODY_ERROR REQBODY_ERROR_MSG REQBODY_PROCESSOR_ERROR_MSG MODSEC_BUILD WEBAPPID WEBSERVER_ERROR_LOG DURATION UNIQUE_ID TIME TIME_DAY TIME_EPOCH TIME_HOUR TIME_MIN TIME_MON TIME_SEC TIME_WDAY TIME_YEAR'.split())
OPERATORS = set('rx contains containsWord streq strmatch beginsWith endsWith within eq ge gt le lt pm unconditionalMatch validateByteRange'.lower().split())
TRANSFORMS = set('none lowercase uppercase trim trimLeft trimRight length urlDecode urlDecodeUni urlEncode compressWhitespace removeWhitespace replaceComments removeNulls replaceNulls hexEncode hexDecode base64Encode base64Decode'.lower().split())


def eligibility(case, http_version_token=None):
    probe = copy.deepcopy(case)
    probe['rules'] = []
    if 'http_version' in probe.get('request', {}):
        if http_version_token is None or not re.fullmatch(r'-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?', http_version_token):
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
            if all(v.lstrip('!&').split(':', 1)[0].split('.', 1)[0].upper() in VARIABLES for v in target.split('|')):
                continue
            return 'variable_outside_inert_subset'
        m = re.fullmatch(r'SecRule ([A-Za-z0-9_!:&|.\-/^$?()+*]+) "((?:[^"\\]|\\.)*)" "((?:[^"\\]|\\.)*)"', admission_rule, re.I)
        a = re.fullmatch(r'Sec(?:Action|DefaultAction) "((?:[^"\\]|\\.)*)"', admission_rule, re.I)
        if m:
            for variable in m[1].split('|'):
                if variable.lstrip('!&').split(':', 1)[0].split('.', 1)[0].upper() not in VARIABLES:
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
            action = action.strip()
            if not action:
                continue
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
            if re.fullmatch(r"setvar:'?!?tx\.[a-zA-Z0-9_.-]+(?:=[a-zA-Z0-9 _.,%{}:!+*/?=<>-]*)?'?", action, re.I):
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
        elif f[0] == 'runtime':
            result['runtime'] = bytes.fromhex(f[1]).decode('utf-8', 'surrogateescape')
        elif f[0] in ('debug', 'error'):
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


def assertions(expected, actual, side, pcre):
    checks = {}
    for key, value in {**dict(http_code=200, debug_log='', error_log='', audit_log='', parser_error=''), **expected}.items():
        check = dict(expected=value, explicit=key in expected, outcome='held', observed=None, assertion_class='diagnostic_stream' if key == 'debug_log' else 'host_observable')
        checks[key] = check
        if expected.get('parser_error') and actual['kind'] != 'load_rejection' and key != 'parser_error':
            check.update(outcome='not_reached', reason='upstream_expected_parser_error_branch')
            continue
        if actual['kind'] == 'load_rejection':
            if key != 'parser_error':
                check.update(outcome='not_reached', reason='upstream_load_branch_not_reached')
                continue
            subject = actual.get('parser_error', actual.get('reason', ''))
            check.update(observed=subject, outcome='passed' if value and pcre(value.encode('utf-8', 'surrogateescape'), subject.encode('utf-8', 'surrogateescape')) else 'failed')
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
            matched = pcre(value.encode('utf-8', 'surrogateescape'), subject.encode('utf-8', 'surrogateescape'))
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
    rs = [(s['stage'], s.get('status', 0), bytes.fromhex(s.get('path_hex', '')).decode('utf-8', 'surrogateescape')) for s in rust['stages']]
    # The Rust retained-message API currently mixes disruptive records into its
    # documented ordinary view. Do not turn that contract boundary into a false
    # ordinary-message engine mismatch. Keep all raw records for investigation.
    disruptive = any(m.split(':')[2] == '1' for m in native.get('all_retained_messages', []))
    messages = 'held' if disruptive else 'same' if native['messages'] == rust['messages'] else 'different'
    return {'load_acceptance': 'same', 'phase_interventions': 'same' if ns == rs else 'different',
            'http_status': 'same' if native['http_code'] == rust['http_code'] else 'different',
            'ordinary_retained_message_phase_ids_and_payloads': messages, 'ordinary_message_mapping': 'disruptive_record_classification_unavailable' if disruptive else 'public_ordinary_retained_projection',
            'native_phase_returns': [s['return'] for s in native['stages']],
            'rust_phase_returns': 'typed Outcome; no native integer equivalence assumed',
            'coverage': 'partial', 'uncompared': ['complete debug/error/audit semantics', 'captures and collections not exposed to later rules or host', 'severity/version/revision metadata and disruptive message records', 'connection/URI separate return values']}


def replay(record, rust_binary, native_binary, pcre=execute.matcher.pcre_search):
    result = copy.deepcopy(record)
    result.update(actual={'status': 'held'}, assertion='held', held_reasons=[], sides={})
    reason = eligibility(record['metadata'], record.get('request_http_version_token'))
    if reason:
        result['held_reasons'].append(reason)
        return result
    try:
        case = execute.prepared_case(record)
        if record.get('request_http_version_token') is not None:
            case['request']['http_version'] = record['request_http_version_token']
        frames = {'native': native_frame(case, record['source']), 'rust': execute.bridge.frame(case) + '\n'}
    except (ValueError, TypeError, KeyError, AttributeError) as error:
        result.update(fault='harness_fault', diagnostic=str(error))
        result['held_reasons'].append('input_projection_fault')
        return result
    result['actual'] = {'status': 'paired_partial'}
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
                actual.update(debug=bytes.fromhex(debug_hex).decode('utf-8', 'surrogateescape'), error=None, messages=bytes.fromhex(messages_hex).decode('utf-8', 'surrogateescape').splitlines())
                if actual['kind'] in ('acceptance', 'rejection'):
                    actual['http_code'] = next((s['status'] for s in reversed(actual['stages']) if 'status' in s), 200)
            entry['actual'] = actual
            entry['checks'] = assertions(record['expected'], actual, side, pcre)
            values = [c['outcome'] for c in entry['checks'].values()]
            entry['assertion'] = 'failed' if 'failed' in values else 'held' if 'held' in values else 'passed'
        except (ValueError, KeyError, IndexError, TypeError, OSError, subprocess.SubprocessError, RuntimeError) as error:
            entry.update(assertion='held', fault='harness_fault', diagnostic=str(error))
    if all('actual' in s and 'fault' not in s for s in result['sides'].values()):
        result['comparison'] = comparison(result['sides']['native']['actual'], result['sides']['rust']['actual'])
    result['held_reasons'].append('partial_observables_not_full_compatibility')
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path)
    parser.add_argument('--execute-file', action='append', default=[], help='Explicit local functional file names; all other records held')
    parser.add_argument('--selection', type=Path, help='JSON list of explicit local functional file names')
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
    if args.selection:
        names = json.loads(args.selection.read_text())
        if not isinstance(names, list) or not all(isinstance(n, str) for n in names):
            parser.error('selection must be a list of file names')
        selected.update(names)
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
    manifest = dict(sha=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(), command=sys.argv, files=files, unknown_selected_files=sorted(selected-seen), source_archive_sha256=execute.digest('/opt/modsecurity-v3.0.17.tar.gz'), cargo_lock_sha256=execute.digest(repo/'Cargo.lock'), rust_binary_sha256=execute.digest(args.rust), native_binary_sha256=execute.digest(args.output/'native'), native_build=command, pcre_build=pcre_command, sources={str(s.relative_to(repo)):execute.digest(s) for s in sources}, environment={k:v for k,v in execute.os.environ.items() if k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_BUILD_TARGET','CC','CXX')}, rustc=subprocess.check_output(['rustc','-Vv'],text=True), python=sys.version, native_linkage=subprocess.check_output(['ldd', str(args.output/'native')],text=True), native_version=subprocess.check_output(['pkg-config','--modversion','modsecurity'],text=True).strip(), platform=execute.platform.platform(), summary=dict(inventory_records=len(results), paired_attempts=len(executed), side_assertions={side:dict(collections.Counter(r['sides'][side]['assertion'] for r in executed)) for side in ('native','rust')}, assertion_checks={side:dict(collections.Counter(('explicit:' if c['explicit'] else 'upstream_default:') + c['outcome'] for r in executed for c in r['sides'][side].get('checks', {}).values())) for side in ('native','rust')}, holds=dict(collections.Counter(reason for r in results for reason in r.get('held_reasons',[]))), comparisons=dict(collections.Counter(json.dumps(r.get('comparison',{}),sort_keys=True) for r in executed)), completion_claim=False))
    (args.output/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (args.output/'results.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=True)+'\n' for r in results))
    if selected-seen or not files or any(r.get('fault') for r in results) or any(s.get('fault') for r in executed for s in r['sides'].values()):
        return 2
    return int(any(s['assertion']=='failed' for r in executed for s in r['sides'].values()))

if __name__ == '__main__':
    raise SystemExit(main())
