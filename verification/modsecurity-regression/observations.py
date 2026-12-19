"""Score unchanged REG predicates against actual, explicitly identified subjects.

A predicate verdict is not a claim that a bounded Rust stream implements the
entire original logging contract. Missing production diagnostics are reported
separately; no subject is completed from expected text or rule syntax.
"""


def configured_audit_observation(actual, effects):
    """Use captured filesystem effects, never the synthetic serializer candidate.

    The unchanged upstream ifstream predicate subject is empty for an absent
    file. Record absence separately so it cannot masquerade as successful output.
    Destination and diagnostics are public engine outputs, not expected text.
    """
    frames = actual.get('public_host_observations', [])
    destinations = [f for f in frames if f[:1] == ['audit_destination']]
    if any(f[:1] == ['audit_candidate'] for f in frames):
        actual['audit_serializer_candidate'] = actual.get('audit')
    else:
        actual['audit_prior_subject'] = actual.get('audit')
    actual['audit'] = None
    if len(destinations) != 1 or len(destinations[0]) != 2:
        raise ValueError('configured_audit_destination_frame')
    path = bytes.fromhex(destinations[0][1]).decode('utf-8')
    matches = [e for e in effects if e['path'] == path]
    if len(matches) > 1:
        raise ValueError('duplicate_audit_file_effect')
    subject = bytes.fromhex(matches[0]['bytes_hex']) if matches else b''
    actual['audit'] = subject.decode('utf-8', 'surrogateescape')
    actual['audit_capture'] = dict(source='isolated_configured_file', path=path,
                                 file_present=bool(matches), bytes_hex=subject.hex(),
                                 diagnostics=[f for f in frames if f[0] in
                                              ('audit_init_diagnostic', 'audit_runtime_diagnostic')])

def ordinary_log_predicate(value, actual, pcre):
    """Evaluate an original log regex against structured public ordinary fields.

    None means the channel was not captured; an empty record list means it was
    captured and had no occurrences. This tests field values, not rendered logs.
    """
    records = actual.get('ordinary_log_records')
    if records is None:
        return None, None
    fields = [field for row in records
              for field in (row.get('message'), row.get('data'))
              if field is not None]
    # The original REG predicates commonly select a rendered ordinary record
    # token (e.g. [msg "pear"]). Evaluate its equivalent against the actual
    # structured message field, without manufacturing or claiming a log line.
    pattern = value.encode('utf-8', 'surrogateescape')
    matched = any(pcre(pattern, field.encode('utf-8', 'surrogateescape')) for field in fields)
    matched = matched or any(
        pcre(pattern, ('[msg "' + row['message'] + '"]').encode('utf-8', 'surrogateescape'))
        for row in records if row.get('message') is not None)
    return matched, fields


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
        # A failed engine phase does not erase a reliably captured file. Score
        # its original predicate separately; never claim completed execution.
        if (actual['kind'] not in ('execution', 'acceptance', 'rejection')
                and not (key == 'audit_log' and 'audit_capture' in actual)):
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
            check['available'] = subject is not None
            if key in ('debug_log', 'error_log'):
                # Run the same predicate contract for both endpoints. Structured
                # public fields take precedence; otherwise score only an actual
                # captured endpoint channel, preserving None (unavailable) and
                # '' (captured empty) as distinct outcomes.
                records = actual.get('ordinary_log_records')
                structured_records = records is not None
                if records is None and subject is not None:
                    records = [dict(message=subject, data=None)]
                matched, fields = ordinary_log_predicate(
                    value, {**actual, 'ordinary_log_records': records}, pcre)
                check['ordinary_record_predicate'] = dict(
                    matched=matched, fields=fields,
                    subject_contract='actual_public_ordinary_record_fields',
                    compatibility_claim=False)
                if matched is not None and structured_records:
                    check.update(observed=fields, predicate_matched=matched,
                                 predicate_outcome='passed' if matched else 'failed',
                                 outcome='passed' if matched else 'failed',
                                 subject_contract='actual_public_ordinary_record_fields',
                                 compatibility_claim=False)
                    continue
            if key == 'audit_log' and 'audit_capture' in actual:
                check['capture'] = actual['audit_capture']
                check['execution_kind'] = actual['kind']
            if subject is None:
                check.update(outcome='passed' if not value else 'held', reason='empty_predicate' if not value else 'audit_stream_unavailable' if key == 'audit_log' else 'server_log_rendering_unavailable')
                continue
            matched = pcre(value.encode('utf-8', 'surrogateescape'), subject.encode('utf-8', 'surrogateescape'))
            check.update(observed=subject, predicate_matched=matched, predicate_outcome='passed' if matched else 'failed', outcome='passed' if matched else 'failed')
            if side == 'rust' and key == 'debug_log':
                check.update(subject_contract='public_bounded_debug', compatibility_claim=False)
                if value and not matched:
                    check['reason'] = 'original_predicate_absent_from_public_debug_stream'
            elif side == 'rust' and key == 'error_log':
                check.update(subject_contract='public_complete_ordinary_server_text', compatibility_claim=False)
            else:
                check['subject_contract'] = 'upstream_CustomDebugLog' if key == 'debug_log' else 'upstream_server_callback_and_interventions' if key == 'error_log' else 'isolated_configured_file' if 'audit_capture' in actual else 'actual_audit_file_or_public_serializer'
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


def compare_host_channels(native, rust):
    """Compare byte-preserving public bodies/headers, never log wording or IDs.

    Header ordering is unspecified by native AnchoredSetVariable; sort pairs,
    retaining duplicate multiplicity and case. A missing Rust body is not empty.
    Audit bytes remain raw: Rust serializer context is synthetic and therefore
    cannot establish native audit equivalence. Predicate scores are separate.
    """
    if 'public_host_observations' not in native or 'public_host_observations' not in rust:
        return {'coverage': 'unavailable'}
    phases = ('request_headers', 'request_body', 'response_headers', 'response_body', 'logging')
    result = {'body_headers': {}}
    for phase in phases:
        result['body_headers'][phase] = {}
        for side in ('request', 'response'):
            observations = []
            for actual in (native, rust):
                frames = actual['public_host_observations']
                body = [f[3] for f in frames if f[:3] == ['host_body', phase, side]]
                headers = sorted(f[3:] for f in frames if f[:3] == ['host_header', phase, side])
                observations.append((body, headers))
            n, r = observations
            result['body_headers'][phase][side] = {
                'body': 'held' if not n[0] or not r[0] else 'same' if n[0] == r[0] else 'different',
                'headers': 'held' if not n[0] or not r[0] else 'same' if n[1] == r[1] else 'different',
            }
    result['audit'] = {'outcome': 'held', 'reason': 'actual configured files; semantic normalization not implemented' if native.get('audit_capture') and rust.get('audit_capture') else 'native actual file versus Rust public serializer with synthetic context; no semantic normalization implemented', 'raw_equal': None if native.get('audit') is None or rust.get('audit') is None else native['audit'] == rust['audit']}
    result['server_error'] = {'outcome': 'held', 'reason': 'native callbacks/intervention logs versus bounded ordinary Rust renderer; complete runtime/intervention log semantics not compared'}
    # Presence is distinct from an empty stream. Preserve real serializer errors
    # and host deliveries without manufacturing reference-rendered log bytes.
    result['audit']['available'] = {side: actual.get('audit') is not None
                                    for side, actual in (('native', native), ('rust', rust))}
    result['audit']['captures'] = {side: actual.get('audit_capture') for side, actual in (('native', native), ('rust', rust))}
    result['audit']['rust_serializer_errors'] = [f[1:] for f in rust['public_host_observations'] if f[:1] == ['audit_error']]
    result['server_error']['available'] = {side: actual.get('error') is not None
                                           for side, actual in (('native', native), ('rust', rust))}
    result['server_error']['rust_unavailable'] = rust.get('error_unavailable')
    result['server_error']['rust_structured_deliveries'] = [f[1:] for f in rust['public_host_observations'] if f[:1] == ['log_delivery']]

    result['message_metadata'] = {}
    for phase in phases:
        sides = []
        for actual in (native, rust):
            frames = actual['public_host_observations']
            present = ['metadata_snapshot', phase] in frames
            rows = [f[2:] for f in frames if f[:2] == ['message_metadata', phase]]
            if any(len(row) != 6 for row in rows):
                raise ValueError('message_metadata_frame')
            sides.append((present, rows))
        (np, nr), (rp, rr) = sides
        result['message_metadata'][phase] = 'held' if not np or not rp else 'same' if nr == rr else 'different'
    result['metadata_and_collections'] = {'outcome': 'held', 'reason': 'bounded retained message fields compared separately; TX assignment events retained on Rust only; persistent stores, capture provenance and expiration timing are not equivalent projections'}
    return result


def execution_evidence(actual):
    """Separate an observed API error return from unobserved later phases.

    This describes evidence coverage, not the original assertions or behavior
    compatibility. Old Display-only records cannot establish typed rejection.
    """
    if actual.get('kind') == 'load_rejection':
        return dict(termination='load_rejection_observed', continuation='not_applicable')
    if actual.get('kind') in ('execution', 'acceptance', 'rejection'):
        return dict(termination='all_phases_observed', continuation='observed')
    if actual.get('kind') == 'stage_execution_error':
        error = actual.get('error_observation', {})
        typed = error.get('origin') == 'engine_phase' and bool(error.get('type'))
        host = error.get('origin') == 'host_attachment'
        return dict(termination='typed_engine_error_observed' if typed else
                    'host_attachment_error_observed' if host else 'untyped_error_recorded',
                    attempted=actual.get('attempted'),
                    completed=actual.get('completed', []),
                    continuation='unobserved', skipped=actual.get('skipped', []),
                    error=error or None)
    return dict(termination='unobserved', continuation='unobserved')
