#!/usr/bin/env python3
"""Bind offline startup observations to the mounted CRS profile and tree.

No server, network, libmodsecurity instrumentation, or source-tree mutation is used.
"""
from __future__ import annotations
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
CRS_DEFAULT = Path('/opt/owasp-crs-4.31.0')
REFERENCE_DEFAULT = Path('/opt/crs-reference')
EXPECTED_COMMIT = 'af4996c059bb1bdfc269f685b5c816d33027f242'
EXPECTED_ARCHIVE_SHA256 = 'e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0'


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tree_digest(root: Path) -> tuple[str, int]:
    """Hash every regular file by relative path, content digest, and size."""
    rows = []
    for path in sorted(p for p in root.rglob('*') if p.is_file()):
        rel = path.relative_to(root).as_posix()
        rows.append({'path': rel, 'sha256': sha(path), 'size': path.stat().st_size})
    wire = (json.dumps(rows, sort_keys=True, separators=(',', ':')) + '\n').encode()
    return hashlib.sha256(wire).hexdigest(), len(rows)


def verify_reference(reference: Path) -> list[str]:
    failures = []
    try:
        subprocess.run(['python3', '-I', str(reference / 'verify.py')], check=True,
                       capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as exc:
        failures.append(f'reference SHA256SUMS verification failed: {exc}')
    try:
        profile = json.loads((reference / 'profile.json').read_text())
        if profile.get('crs') != '4.31.0' or profile.get('crs_commit') != EXPECTED_COMMIT:
            failures.append('reference profile does not declare authoritative CRS 4.31.0 commit')
        if profile.get('crs_archive_sha256') != EXPECTED_ARCHIVE_SHA256:
            failures.append('reference profile CRS archive digest disagrees with expected pin')
    except (OSError, ValueError) as exc:
        failures.append(f'cannot read reference profile: {exc}')
    return failures


def build(startup: dict, reference: Path = REFERENCE_DEFAULT,
          crs: Path = CRS_DEFAULT) -> dict:
    failures = verify_reference(reference)
    try:
        fingerprint, count = tree_digest(crs)
    except OSError as exc:
        fingerprint, count = None, 0
        failures.append(f'cannot fingerprint CRS tree: {exc}')
    rules = sorted((crs / 'rules').glob('*.conf')) if crs.is_dir() else []
    if len(rules) != 27:
        failures.append(f'expected 27 CRS rule files, observed {len(rules)}')
    expected_paths = [crs / 'crs-setup.conf.example', *rules]
    sources = startup.get('ordered_configuration_sources', [])
    seen = [row.get('path') for row in sources]
    for row in sources:
        try:
            path = Path(row['path'])
            if not path.is_file() or path.stat().st_size != row.get('size') or sha(path) != row.get('sha256'):
                failures.append(f"source bytes do not match startup snapshot: {row.get('path')}")
        except (KeyError, OSError, TypeError):
            failures.append('malformed or unreadable startup source snapshot')
    actual_profile_graph = [str(p.resolve()) for p in expected_paths]
    # The startup source list may include profile and recommended ModSecurity first.
    if seen[-len(actual_profile_graph):] != actual_profile_graph:
        failures.append('startup source list does not end with exact local CRS setup/rules graph')
    rust_receipt = startup.get('rust_read_receipt', {})
    rust_paths = [path for path in rust_receipt.get('paths', []) if path in set(seen)]
    if rust_receipt.get('status') != 'observed' or rust_paths != seen or rust_receipt.get('errors'):
        failures.append('Rust ordered read receipt is absent, incomplete, or differs from startup source graph')
    if startup.get('status') != 'observed':
        failures.append('startup receipt is held; full-profile load/read evidence is incomplete')
    tree = startup.get('tree_fingerprint')
    if not isinstance(tree, str) or len(tree) != 64 or any(c not in '0123456789abcdef' for c in tree):
        failures.append('startup tree fingerprint is absent or malformed')
    elif tree != fingerprint:
        failures.append('startup tree fingerprint differs from current CRS tree')
    return {
        'schema': 'crs-full-profile-evidence-v1',
        'status': 'observed' if not failures else 'held',
        'startup_receipt_status': startup.get('status'),
        'source_tree': {'root': str(crs), 'sha256': fingerprint, 'files': count,
                        'binding': 'measured local bytes; not a Git commit proof'},
        'profile_provenance': {'release': '4.31.0', 'commit': EXPECTED_COMMIT,
            'archive_sha256': EXPECTED_ARCHIVE_SHA256,
            'basis': 'Appendix A pin corroborated by /opt/crs-reference/profile.json and SHA256SUMS-verified reference package',
            'tree_to_commit_cryptographic_binding': False},
        'coverage': {'expected_rule_files': 27,
            'observed_ordered_crs_sources': actual_profile_graph,
            'rust_ordered_reads': startup.get('rust_read_receipt', {}),
            'native_per_file_reads': 'not exposed by unmodified v3.0.17 public API; not inferred'},
        'startup': startup,
        'failures': failures,
        'limits': ['a successful native public loader call is not proof of per-file native reads',
                   'Rust byte-read receipts are source reads, not rule-by-rule semantic equivalence',
                   'the mounted CRS tree has no Git metadata or archive bytes for commit-to-tree verification',
                   'finite configuration/TX readbacks and load count do not establish full compatibility or stage readiness']}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('startup_receipt', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--reference', type=Path, default=REFERENCE_DEFAULT)
    parser.add_argument('--crs', type=Path, default=CRS_DEFAULT)
    args = parser.parse_args()
    result = build(json.loads(args.startup_receipt.read_text()), args.reference, args.crs)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(result['status'])
    if result['failures']:
        raise SystemExit(1)

if __name__ == '__main__':
    main()
