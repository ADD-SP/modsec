#!/usr/bin/env python3
"""Incremental, fingerprint-bound driver for bounded actual_batch invocations.

This layer deliberately treats actual_batch reports as evidence, not as an
inventory/summary implementation. A checkpoint is reusable only while all
input bytes and tool bytes are unchanged.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import os
import subprocess
import sys
import shutil
from pathlib import Path
from typing import Any

def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def fingerprint(paths: list[Path], revision: str) -> dict[str, Any]:
    return {'revision': revision, 'files': {str(p.resolve()): sha(p) for p in paths}}

def command_identity(command: list[str]) -> dict[str, Any]:
    """Bind argv and, when addressable, the executable bytes to resume state."""
    if not command:
        raise ValueError('command must not be empty')
    executable = Path(command[0])
    # Match subprocess executable lookup: a bare name is resolved against
    # PATH, while an explicit relative/absolute path is resolved as given.
    found = str(executable) if os.path.dirname(command[0]) else shutil.which(command[0])
    resolved = Path(found).resolve() if found else None
    files = {}
    for arg in command:
        candidate = Path(arg)
        if candidate.is_file():
            files[str(candidate.resolve())] = sha(candidate)
    return {'argv': command, 'executable': str(resolved) if resolved else command[0],
            'executable_sha256': sha(resolved) if resolved and resolved.is_file() else None,
            'argument_files': files}

def identity(row: dict[str, Any]) -> tuple[str, int]:
    return row['source_path'], row['ordinal']

def run_job(*, plan: Path, state_dir: Path, revision: str, batch_size: int,
            command: list[str], fingerprint_paths: list[Path], max_failures: int = 2) -> dict[str, Any]:
    if batch_size < 1 or max_failures < 1:
        raise ValueError('batch_size and max_failures must be positive')
    state_dir.mkdir(parents=True, exist_ok=True)
    state_path = state_dir / 'job-checkpoint.json'
    raw_plan = plan.read_bytes()
    entries = json.loads(raw_plan)
    if not isinstance(entries, list):
        raise ValueError('plan must be an array of explicit stage identities')
    keys = [(x['source_path'], x['ordinal']) for x in entries]
    if len(set(keys)) != len(keys) or any(not isinstance(o, int) or o < 0 for _, o in keys):
        raise ValueError('plan identities must be unique non-negative ordinals')
    fp = fingerprint([plan, *fingerprint_paths], revision)
    fp['plan_sha256'] = hashlib.sha256(raw_plan).hexdigest()
    fp['command'] = command_identity(command)
    if state_path.exists():
        state = json.loads(state_path.read_text())
        if state.get('fingerprint') != fp:
            raise ValueError('stale checkpoint fingerprint; refusing resume')
    else:
        state = {'schema':'crs-resumable-job/1', 'fingerprint':fp, 'completed':{}, 'failures':0, 'attempts':[]}
    def persist() -> None:
        tmp = state_path.with_suffix('.tmp')
        tmp.write_text(json.dumps(state, indent=2, sort_keys=True)+'\n')
        os.replace(tmp, state_path)
    done = state['completed']
    pending = [x for x in entries if identity(x)[0]+'#'+str(identity(x)[1]) not in done]
    for start in range(0, len(pending), batch_size):
        shard = pending[start:start+batch_size]
        shard_file = state_dir / f'shard-{len(state["attempts"]):06d}.json'
        shard_file.write_text(json.dumps(shard, indent=2)+'\n')
        # actual_batch's --output is a directory, not a report filename. Keep
        # each attempt isolated so a failed invocation cannot reuse old output.
        report_dir = state_dir / f'output-{len(state["attempts"]):06d}'
        report = report_dir / 'batch-report.json'
        argv = [*command, '--selection', str(shard_file), '--output', str(report_dir)]
        try:
            proc = subprocess.run(argv, capture_output=True, text=True)
            record = {'identities': shard, 'argv': argv, 'returncode':proc.returncode,
                      'stdout':proc.stdout, 'stderr':proc.stderr}
        except OSError as e:
            record = {'identities':shard, 'argv':argv, 'returncode':None, 'stdout':'', 'stderr':str(e)}
        state['attempts'].append(record)
        if record['returncode'] != 0 or not report.is_file():
            state['failures'] += 1; persist()
            raise RuntimeError('infrastructure failure; stopped without retrying identical shard')
        try:
            result = json.loads(report.read_text())
            rows = result['rows']
            if result.get('status') != 'complete': raise ValueError('batch incomplete')
            by_key = {(r['source_path'],r['ordinal']):r for r in rows}
            expected = {identity(item) for item in shard}
            if len(by_key) != len(rows) or set(by_key) != expected:
                raise ValueError('report identities do not exactly match shard')
            validated = {}
            for item in shard:
                k=identity(item); row=by_key.get(k)
                # actual_batch uses report.status='complete' and row.status=
                # 'observed'. Do not confuse this producer contract with the
                # wrapper's completion checkpoint state.
                if row is None or row.get('status') != 'observed': raise ValueError(f'incomplete identity {k}')
                validated[k[0]+'#'+str(k[1])] = {'report':str(report), 'row':row}
            # Commit completion only after the entire shard validates.
            done.update(validated)
            state['failures']=0
        except (ValueError, KeyError, TypeError) as e:
            state['failures'] += 1
            record['validation_error']=str(e)
        persist()
        if state['failures'] >= max_failures:
            raise RuntimeError('no reliable progress; stopped before redundant executions')
    return {'status':'complete' if len(done)==len(entries) else 'incomplete',
            'selected':len(entries), 'completed':len(done), 'checkpoint':str(state_path)}

def main() -> int:
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--plan',type=Path,required=True); p.add_argument('--state-dir',type=Path,required=True)
    p.add_argument('--revision',required=True); p.add_argument('--batch-size',type=int,default=10)
    p.add_argument('--fingerprint-file',type=Path,action='append',default=[])
    p.add_argument('--max-failures',type=int,default=2); p.add_argument('command',nargs=argparse.REMAINDER)
    a=p.parse_args(); cmd=a.command[1:] if a.command and a.command[0]=='--' else a.command
    if not cmd: p.error('provide command after --')
    try: result=run_job(plan=a.plan,state_dir=a.state_dir,revision=a.revision,batch_size=a.batch_size,
        command=cmd,fingerprint_paths=a.fingerprint_file,max_failures=a.max_failures)
    except (ValueError,RuntimeError,OSError) as e:
        print(str(e),file=sys.stderr); return 2
    print(json.dumps(result)); return 0 if result['status']=='complete' else 1
if __name__=='__main__': raise SystemExit(main())
