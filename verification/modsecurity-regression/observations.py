"""Score unchanged REG predicates against actual, explicitly identified subjects.

A predicate verdict is not a claim that a bounded Rust stream implements the
entire original logging contract. Missing production diagnostics are reported
separately; no subject is completed from expected text or rule syntax.
"""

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
            if side == 'rust' and key == 'debug_log':
                check.update(subject_contract='public_bounded_debug', compatibility_claim=False)
                if value and not matched:
                    check['reason'] = 'original_predicate_absent_from_public_debug_stream'
            else:
                check['subject_contract'] = 'upstream_CustomDebugLog' if key == 'debug_log' else 'upstream_server_callback_and_interventions'
        elif key == 'audit_log' and not value:
            check.update(outcome='passed', reason='upstream_empty_audit_noop')
        else:
            check['reason'] = 'assertion_mapping_unavailable'
    return checks

