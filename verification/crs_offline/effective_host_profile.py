#!/usr/bin/env python3
"""Verify pinned CRS host artifacts and derive the statically recoverable profile.

This intentionally does not execute the captured entrypoint. Dynamic runtime
materialization is reported as unresolved when its inputs are not in the bundle.
"""
import hashlib
import json
import re
from pathlib import Path

REF = Path('/opt/crs-reference')


class MaterializationError(ValueError):
    """A virtual include cannot be mapped safely to captured content."""


def materialize_effective_profile(destination, root=REF, crs_root=None):
    """Build a confined, ordered ModSecurity include tree and content receipt.

    Virtual ``/etc/modsecurity.d`` paths resolve only to the captured host
    tree; the CRS subtree resolves only to the pinned local CRS checkout.
    Includes are rewritten to absolute paths within *destination*, so clients
    never consult or modify the host configuration.
    """
    root, destination = Path(root).resolve(), Path(destination).resolve()
    crs_root = Path(crs_root).resolve() if crs_root else None
    if (root / 'SHA256SUMS').is_file():
        verify_sums(root)
    if destination == root or root in destination.parents:
        raise MaterializationError('destination must be outside reference source')
    virtual_base = '/etc/modsecurity.d/'
    sources = []
    active = set()
    ordered = []
    resources = []

    def confined_target(target):
        # Resolve existing symlinks as well as lexical ``..`` components. A
        # pre-populated destination must not redirect writes outside its root.
        candidate = target.resolve()
        if candidate != destination and destination not in candidate.parents:
            raise MaterializationError(f'materialized path escapes destination: {target}')
        return candidate

    def resolve_virtual(spec):
        if not spec.startswith(virtual_base):
            raise MaterializationError(f'include outside captured virtual root: {spec}')
        relative = spec[len(virtual_base):]
        if relative.startswith('owasp-crs/'):
            if relative == 'owasp-crs/crs-setup.conf':
                # The runtime entrypoint generates this file from the pinned
                # setup example; the captured host copy is the only observed
                # effective candidate, and is separately receipt-bound.
                return root / 'host/modsecurity/crs-setup.conf'
            if crs_root is None:
                raise MaterializationError(f'CRS include requires explicit pinned checkout: {spec}')
            return crs_root / relative[len('owasp-crs/'):]
        return root / 'host/modsecurity' / relative

    def visit(source, virtual, target):
        source = source.resolve()
        allowed = (root / 'host/modsecurity').resolve()
        if source != allowed and allowed not in source.parents:
            if crs_root is None or (source != crs_root and crs_root not in source.parents):
                raise MaterializationError(f'resolved source escapes captured roots: {source}')
        if source in active:
            raise MaterializationError(f'include cycle: {virtual}')
        if not source.is_file():
            raise MaterializationError(f'missing captured include: {virtual} -> {source}')
        active.add(source)
        original = source.read_bytes()
        sha = hashlib.sha256(original).hexdigest()
        target = confined_target(target)
        sources.append({'path': str(source), 'virtual_path': virtual,
                        'materialized_path': str(target),
                        'size': len(original), 'sha256': sha})
        source_index = len(sources) - 1
        ordered.append(str(source))
        text = original.decode('utf-8')
        rewritten = []
        # CRS loads data files referenced by operators at rule-load time, not
        # through Include. Preserve these relative to their owning rule file.
        for resource in re.findall(r'@pmFromFile\s+([^\s"\\]+\.data)', text):
            resource_source = source.parent / resource
            resource_target = confined_target(target.parent / resource)
            if not resource_source.is_file():
                raise MaterializationError(f'missing referenced data resource: {virtual} -> {resource}')
            resource_bytes = resource_source.read_bytes()
            resource_target.parent.mkdir(parents=True, exist_ok=True)
            resource_target.write_bytes(resource_bytes)
            resources.append({'path': str(resource_source), 'virtual_path': virtual,
                              'resource': resource, 'size': len(resource_bytes),
                              'sha256': hashlib.sha256(resource_bytes).hexdigest()})
        for line_no, line in enumerate(text.splitlines(), 1):
            match = re.match(r'^(\s*Include\s+)(\S+)(\s*)$', line, re.I)
            if not match:
                rewritten.append(line)
                continue
            spec = match.group(2)
            mapped = resolve_virtual(spec)
            has_glob = any(c in str(mapped) for c in '*?[')
            children = sorted(mapped.parent.glob(mapped.name)) if has_glob else [mapped]
            children = [p for p in children if p.is_file()]
            if not children:
                raise MaterializationError(f'{virtual}:{line_no}: no captured target for {spec}')
            for child in children:
                child_virtual = (virtual_base + 'owasp-crs/crs-setup.conf' if child == root / 'host/modsecurity/crs-setup.conf' else virtual_base + ('owasp-crs/' + child.relative_to(crs_root).as_posix() if crs_root and (child == crs_root or crs_root in child.parents) else child.relative_to(allowed).as_posix()))
                child_target = destination / child_virtual.lstrip('/')
                visit(child, child_virtual, child_target)
                rewritten.append(match.group(1) + str(child_target) + match.group(3))
        target.parent.mkdir(parents=True, exist_ok=True)
        rendered = ('\n'.join(rewritten) + '\n').encode('utf-8')
        target.write_bytes(rendered)
        sources[source_index]['materialized_size'] = len(rendered)
        sources[source_index]['materialized_sha256'] = hashlib.sha256(rendered).hexdigest()
        active.remove(source)

    entry = root / 'host/modsecurity/setup.conf'
    entry_virtual = virtual_base + 'setup.conf'
    profile = destination / entry_virtual.lstrip('/')
    visit(entry, entry_virtual, profile)
    # SecUnicodeMapFile is relative to the ModSecurity root configuration.
    modsec_source = root / 'host/modsecurity/modsecurity.conf'
    for line in (modsec_source.read_text().splitlines() if modsec_source.is_file() else []):
        match = re.match(r'^\s*SecUnicodeMapFile\s+(\S+)', line, re.I)
        if match:
            name = match.group(1)
            src = modsec_source.parent / name
            if not src.is_file():
                raise MaterializationError(f'missing referenced ModSecurity resource: {src}')
            data = src.read_bytes()
            dst = confined_target(destination / 'etc/modsecurity.d' / name)
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_bytes(data)
            resources.append({'path': str(src), 'virtual_path': '/etc/modsecurity.d/' + name,
                              'size': len(data), 'sha256': hashlib.sha256(data).hexdigest()})
    # Bind source identity, order and exact emitted profile bytes.
    profile_bytes = profile.read_bytes()
    receipt = {
        'status': 'materialized', 'effective_profile_path': str(profile),
        'ordered_configuration_sources': sources,
        'ordered_data_resources': resources,
        'materialization_receipt': {'status': 'materialized', 'paths': ordered, 'errors': []},
        'tree_fingerprint': hashlib.sha256(json.dumps(
            {'sources': sources, 'resources': resources,
             'effective_profile_sha256': hashlib.sha256(profile_bytes).hexdigest()},
            sort_keys=True, separators=(',', ':')).encode()).hexdigest(),
        'effective_profile_sha256': hashlib.sha256(profile_bytes).hexdigest(),
    }
    (destination / 'effective-profile-receipt.json').write_text(json.dumps(receipt, indent=2, sort_keys=True) + '\n')
    return receipt


def verify_sums(root=REF):
    checked, missing, bad = [], [], []
    for line in (root / 'SHA256SUMS').read_text().splitlines():
        digest, name = line.split(None, 1)
        name = name.lstrip('* ')
        path = root / name
        if not path.is_file():
            missing.append(name)
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            bad.append(name)
        else:
            checked.append(name)
    if missing or bad:
        raise ValueError(f'SHA256SUMS mismatch: missing={missing}, bad={bad}')
    return checked


def includes(path, root=REF, seen=None):
    """Return ordered include graph, preserving unresolved wildcard evidence."""
    seen = set() if seen is None else seen
    key = str(path)
    if key in seen:
        return [], [f'include cycle at {key}']
    seen.add(key)
    text = path.read_text()
    expanded, unresolved = [], []
    for line_no, line in enumerate(text.splitlines(), 1):
        match = re.match(r'^\s*Include\s+(\S+)\s*$', line, re.I)
        if not match:
            continue
        spec = match.group(1)
        # The container's /etc paths map to the captured host directory only
        # for files present in the artifact bundle; CRS runtime trees are absent.
        prefix = '/etc/modsecurity.d/'
        if spec.startswith(prefix):
            local = root / 'host' / 'modsecurity' / spec[len(prefix):]
        else:
            local = Path(spec)
        candidates = sorted(local.parent.glob(local.name)) if any(c in spec for c in '*?[') else [local]
        candidates = [p for p in candidates if p.is_file()]
        if not candidates:
            unresolved.append(f'{path.relative_to(root)}:{line_no}: {spec} has no captured target')
        for candidate in candidates:
            expanded.append(str(candidate.relative_to(root)))
            children, missing = includes(candidate, root, seen)
            expanded.extend(children)
            unresolved.extend(missing)
    seen.remove(key)
    return expanded, unresolved


def derive(root=REF, profile=None):
    profile = json.loads((root / 'profile.json').read_text()) if profile is None else profile
    env = profile['environment']
    required = ('MODSEC_RULE_ENGINE', 'BLOCKING_PARANOIA')
    absent = [k for k in required if k not in env]
    if absent:
        raise ValueError('missing pinned environment fields: ' + ', '.join(absent))
    engine = env['MODSEC_RULE_ENGINE']
    if engine not in ('On', 'Off', 'DetectionOnly'):
        raise ValueError(f'invalid MODSEC_RULE_ENGINE={engine!r}')
    blocking = int(env['BLOCKING_PARANOIA'])
    if blocking not in range(1, 5):
        raise ValueError(f'invalid BLOCKING_PARANOIA={blocking}')
    files = verify_sums(root)
    setup = root / 'host/modsecurity/setup.conf'
    graph, missing = includes(setup, root)
    modsec = (root / 'host/modsecurity/modsecurity.conf').read_text()
    directives = {}
    for line in modsec.splitlines():
        match = re.match(r'^\s*(Sec\w+)\s+(.+?)\s*$', line)
        if match:
            directives[match.group(1)] = match.group(2)
    v4 = (root / 'host/entrypoint.d/configure-rules.v4.conf').read_text()
    config = {}
    for line in v4.splitlines():
        if not line or line.startswith('#'):
            continue
        enabled, name, rule_id, tx, value = line.split('|', 4)
        if enabled == 'false' and name in env:
            config[tx] = {'value': str(env[name]), 'source': f'profile.json:environment.{name}', 'rule_id': rule_id}
        else:
            config[tx] = {'value': None, 'source': 'not supplied in pinned profile environment',
                          'suggested_test_value': value, 'rule_id': rule_id}
    host_nginx = (root / 'host/oracle-nginx.txt').read_text()
    load_record = (root / 'host/oracle-load.txt').read_text().strip()
    runtime_record = (root / 'host/oracle-version.txt').read_text()
    return {
        'provenance': {'profile': 'profile.json', 'files_sha256_verified': len(files),
                       'engine_runtime_record': runtime_record.strip(),
                       'connector_load_record': load_record,
                       'nginx_rules_file': re.findall(r'^\s*modsecurity_rules_file\s+([^;]+);', host_nginx, re.M)},
        'effective_profile_maximum': {
            'SecRuleEngine': directives.get('SecRuleEngine'),
            'MODSEC_RULE_ENGINE_environment': engine,
            'BLOCKING_PARANOIA': blocking,
            'crs_setup_values': config,
            'static_include_order': graph,
        },
        'unresolved': missing + [
            'TX settings with value=null in crs_setup_values are not derived: configure-rules.v4.conf values are test values, and profile.json does not supply the corresponding environment variable; the source crs-setup.conf is not captured',
            'host/entrypoint.d/95-configure-rules.sh is captured as code but was not executed; generated CRS setup contents after rule uncomment/value edits are not captured',
            'host/modsecurity/setup.conf references CRS plugins and rules globs whose resolved runtime files are absent from host/modsecurity; only the oracle aggregate reports 872 local rules',
            'profile.json provides environment metadata, not proof every variable was present in the running container; generated nginx templates and final runtime files are absent',
            'oracle-version.txt identifies v3.0.17, while profile.json.upstream_configuration_only identifies the upstream image as v3.0.16; no runtime transaction is represented in these host artifacts',
        ],
        'interpretation': 'SecRuleEngine DetectionOnly suppresses enforcement. BLOCKING_PARANOIA=4 sets CRS blocking_paranoia_level through rule 900000; it does not enable the ModSecurity engine.',
    }


def self_test():
    result = derive()
    assert result['effective_profile_maximum']['SecRuleEngine'] == 'DetectionOnly'
    assert result['effective_profile_maximum']['BLOCKING_PARANOIA'] == 4
    assert result['effective_profile_maximum']['crs_setup_values']['blocking_paranoia_level']['value'] == '4'
    assert result['effective_profile_maximum']['crs_setup_values']['arg_length']['value'] == '400'
    assert any('rules/*.conf' in item for item in result['unresolved'])
    assert len(result['effective_profile_maximum']['static_include_order']) == 2
    bad = dict(json.loads((REF / 'profile.json').read_text()), environment={'MODSEC_RULE_ENGINE':'On'})
    try:
        derive(profile=bad)
    except ValueError as error:
        assert 'BLOCKING_PARANOIA' in str(error)
    else:
        raise AssertionError('missing field accepted')


if __name__ == '__main__':
    self_test()
    print(json.dumps(derive(), indent=2, sort_keys=True))
