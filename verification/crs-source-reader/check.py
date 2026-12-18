#!/usr/bin/env python3
"""Reproduce inert ingestion, archiving each source record (never executing it)."""
import argparse
from collections import Counter
import gzip
import hashlib
from importlib.metadata import distribution
import json
from pathlib import Path
import platform
import subprocess
import sys

from reader import VERSION, ingest


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('root', type=Path)
    args.add_argument('output', type=Path)
    options = args.parse_args()
    if not options.root.is_dir():
        args.error('root must be a directory')
    options.output.mkdir(parents=True, exist_ok=True)
    counts = Counter()
    held = []
    sources = []
    with gzip.open(options.output / 'records.jsonl.gz', 'wt', encoding='utf-8') as archive:
        for path in sorted(options.root.rglob('*')):
            if path.suffix.lower() not in {'.yaml', '.yml'} or path.is_dir():
                continue
            relative = path.relative_to(options.root).as_posix()
            try:
                if path.is_symlink():
                    raise ValueError('symlink source not followed')
                raw = path.read_bytes()
                record = ingest(raw, relative)
            except (OSError, ValueError) as error:
                record = {'identity': {'path': relative}, 'status': 'held',
                          'execution': 'held', 'tests': [],
                          'reason': f'{type(error).__name__}: {error}'}
            archive.write(json.dumps(record, ensure_ascii=True) + '\n')
            sources.append(record['identity'])
            counts['files'] += 1
            counts[record['status']] += 1
            counts['tests'] += len(record['tests'])
            counts['stages'] += sum(len(test['stages']) for test in record['tests'])
            if record['status'] == 'held':
                held.append({'identity': record['identity'], 'reason': record['reason']})
    parser = distribution('ruamel.yaml')
    # Read only local Git metadata and Python installation; no upstream commands/hooks.
    head = subprocess.run(['git', 'rev-parse', 'HEAD'], check=True, capture_output=True, text=True).stdout.strip()
    summary = {'reader': VERSION, 'head': head, 'command': sys.argv,
               'python': sys.version, 'platform': platform.platform(),
               'parser_version': parser.version, 'parser_requires': parser.requires,
               'parser_metadata_sha256': hashlib.sha256(parser.read_text('METADATA').encode()).hexdigest(),
               'counts': dict(counts), 'executed': 0, 'compatibility': 'held',
               'sources': sources, 'held': held}
    (options.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    (options.output / 'parser-METADATA.txt').write_text(parser.read_text('METADATA'))
    print(json.dumps({k: v for k, v in summary.items() if k not in {'sources', 'held'}}, indent=2))
    print(f'held sources: {len(held)}; see summary.json for exact reasons')


if __name__ == '__main__':
    main()
