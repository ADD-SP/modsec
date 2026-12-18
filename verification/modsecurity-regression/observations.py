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
        elif key == 'redirect_url' and isinstance(value, str):
            # v3.0.17 parses this field but never asserts it in regression.cc.
            # actions() appends intervention URLs; preserve that actual location
            # and a supplemental comparison without inventing an original check.
            urls = [stage.get('url', '') if side == 'native' else bytes.fromhex(stage.get('path_utf8_hex', stage.get('path_hex', ''))).decode('utf-8', 'surrogateescape') for stage in actual.get('stages', [])]
            subject = ''.join(urls)
            check.update(outcome='not_asserted', observed=subject,
                         assertion_class='upstream_unasserted_metadata',
                         reason='upstream_parsed_metadata_without_assertion',
                         supplemental_exact_outcome='passed' if subject == value else 'failed')
        elif key == 'parser_error':
            check.update(observed='', outcome='failed' if value else 'passed')
        elif key in ('debug_log', 'error_log', 'audit_log') and isinstance(value, str):
            if key == 'audit_log' and not value:
                check.update(outcome='passed', reason='upstream_empty_audit_noop')
                continue
            subject = actual.get({'debug_log': 'debug', 'error_log': 'error', 'audit_log': 'audit'}[key])
            if subject is None:
                check.update(outcome='passed' if not value else 'held', reason='empty_predicate' if not value else 'audit_stream_unavailable' if key == 'audit_log' else 'server_log_rendering_unavailable')
                continue
            matched = pcre(value.encode('utf-8', 'surrogateescape'), subject.encode('utf-8', 'surrogateescape'))
            check.update(observed=subject, predicate_matched=matched, predicate_outcome='passed' if matched else 'failed', outcome='passed' if matched else 'failed')
            if side == 'rust' and key == 'debug_log':
                check.update(subject_contract='public_bounded_debug', compatibility_claim=False)
                if value and not matched:
                    check['reason'] = 'original_predicate_absent_from_public_debug_stream'
            else:
                check['subject_contract'] = 'upstream_CustomDebugLog' if key == 'debug_log' else 'upstream_server_callback_and_interventions' if key == 'error_log' else 'upstream_no_audit_destination'
        elif key == 'audit_log' and not value:
            check.update(outcome='passed', reason='upstream_empty_audit_noop')
        else:
            check['reason'] = 'assertion_mapping_unavailable'
    return checks



def decode_classifications(encoded, count):
    """Validate one actual effective decision per transported retained record."""
    classes = bytes.fromhex(encoded).decode('ascii').splitlines()
    if len(classes) != count or any(c not in ('0', '1', '?') for c in classes):
        raise ValueError('rust_message_classification_frame')
    return classes


def compare_messages(native, rust):
    """Compare only classified records; never infer a decision from rule syntax.

    Class '?' is a genuine public-association limitation, not an ordinary record.
    Keep the legacy projection fallback for old archived observations.
    """
    classes = rust.get('message_classifications')
    if classes is None:
        disruptive = any(m.split(':')[2] == '1' for m in native.get('all_retained_messages', []))
        return ('held' if disruptive else 'same' if native['messages'] == rust['messages'] else 'different',
                'legacy_unclassified_projection', 'held')
    if len(classes) != len(rust['messages']) or '?' in classes:
        return 'held', 'ambiguous_or_unavailable_public_association', 'held'
    ordinary = [m for m, c in zip(rust['messages'], classes) if c == '0']
    classified = []
    for message, classification in zip(rust['messages'], classes):
        parts = message.split(':')
        if len(parts) != 5:
            raise ValueError('rust_retained_message_frame')
        classified.append(':'.join(parts[:2] + [classification] + parts[2:]))
    return ('same' if native['messages'] == ordinary else 'different',
            'public_effective_decision_and_full_record_phase_association',
            'same' if native.get('all_retained_messages', []) == classified else 'different')
