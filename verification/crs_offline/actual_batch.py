#!/usr/bin/env python3
"""Bounded, inventory-complete orchestration of actual original_stage_pair runs."""
from __future__ import annotations
import argparse, hashlib, json, subprocess
from pathlib import Path
from typing import Any


def run_batch(manifest: Path, source_root: Path, selections: list[tuple[str,int]], output: Path,
              rust: Path, native: Path, stage_runner: Path, profile: Path, *, host_receipt: Path | None=None, limit: int=100) -> dict[str,Any]:
    receipt_digest = None
    if host_receipt is not None:
        # Receipt acceptance is deliberately byte-bound: a profile merely
        # named in a receipt is not enough unless its current bytes match.
        receipt_raw = host_receipt.read_bytes()
        receipt = json.loads(receipt_raw)
        if not isinstance(receipt, dict) or receipt.get('status') != 'materialized':
            raise ValueError('host profile receipt is not successfully materialized')
        # effective_host_profile emits the materialized profile separately
        # from the ordered source files. Bind both independently: rewritten
        # Include paths in the effective profile are not themselves source
        # read receipts.
        effective_path = receipt.get('effective_profile_path')
        effective_sha = receipt.get('effective_profile_sha256')
        if (not isinstance(effective_path, str) or not isinstance(effective_sha, str)
                or len(effective_sha) != 64 or Path(effective_path).resolve() != profile.resolve()
                or hashlib.sha256(profile.read_bytes()).hexdigest() != effective_sha):
            raise ValueError('host profile receipt does not bind effective profile bytes')
        sources = receipt.get('ordered_configuration_sources')
        materialization = receipt.get('materialization_receipt')
        if (not isinstance(sources, list) or not sources or not isinstance(materialization, dict)
                or materialization.get('status') != 'materialized'
                or materialization.get('errors') != []):
            raise ValueError('host profile receipt lacks successful ordered materialization evidence')
        source_paths = []
        for source in sources:
            if not isinstance(source, dict):
                raise ValueError('host profile source entry is malformed')
            source_name, source_size, source_digest = source.get('path'), source.get('size'), source.get('sha256')
            if (not isinstance(source_name, str) or not isinstance(source_size, int)
                    or isinstance(source_size, bool) or not isinstance(source_digest, str)
                    or len(source_digest) != 64
                    or any(ch not in '0123456789abcdef' for ch in source_digest)):
                raise ValueError('host profile source entry is malformed')
            p = Path(source_name)
            if not p.is_file() or p.stat().st_size != source_size or hashlib.sha256(p.read_bytes()).hexdigest() != source_digest:
                raise ValueError('host profile source bytes differ from receipt')
            source_paths.append(str(p.resolve()))
        materialized_paths = materialization.get('paths')
        if (not isinstance(materialized_paths, list)
                or not all(isinstance(path, str) for path in materialized_paths)
                or [str(Path(path).resolve()) for path in materialized_paths] != source_paths):
            raise ValueError('host profile materialization order mismatch')
        resources = receipt.get('ordered_data_resources')
        if not isinstance(resources, list):
            raise ValueError('host profile receipt lacks ordered data-resource evidence')
        for resource in resources:
            if not isinstance(resource, dict):
                raise ValueError('host profile data-resource entry is malformed')
            resource_path, resource_size, resource_digest = (resource.get('path'), resource.get('size'), resource.get('sha256'))
            if (not isinstance(resource_path, str) or not isinstance(resource_size, int)
                    or isinstance(resource_size, bool) or not isinstance(resource_digest, str)
                    or len(resource_digest) != 64
                    or any(ch not in '0123456789abcdef' for ch in resource_digest)):
                raise ValueError('host profile data-resource entry is malformed')
            resource_file = Path(resource_path)
            if (not resource_file.is_file() or resource_file.stat().st_size != resource_size
                    or hashlib.sha256(resource_file.read_bytes()).hexdigest() != resource_digest):
                raise ValueError('host profile data-resource bytes differ from receipt')
        tree_fingerprint = receipt.get('tree_fingerprint')
        fingerprint_payload = {'sources': sources, 'resources': resources,
                               'effective_profile_sha256': effective_sha}
        computed_fingerprint = hashlib.sha256(json.dumps(
            fingerprint_payload, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
        if tree_fingerprint != computed_fingerprint:
            raise ValueError('host profile tree fingerprint mismatch')
        receipt_digest = hashlib.sha256(receipt_raw).hexdigest()
    raw=manifest.read_bytes(); digest=hashlib.sha256(raw).hexdigest()
    # Validate the complete pinned tree exactly once for this bounded batch.
    # In-process workers reuse detached immutable rows; selected-byte and
    # identity checks remain enabled. Archive the manifest only once per batch.
    from original_stage_pair import InventorySnapshot, INVENTORY_SHA256, run as run_pair
    snapshot = None
    if digest == INVENTORY_SHA256:
        snapshot = InventorySnapshot(manifest, source_root, INVENTORY_SHA256)
        output.mkdir(parents=True, exist_ok=True)
        (output / "source-inventory.json").write_bytes(raw)
    if limit < 1 or len(selections)>limit: raise ValueError('selection exceeds positive batch limit')
    inventory=json.loads(raw)
    # Provenance and exact source identity are separate facts: the former
    # identifies the mounted tree, the latter binds each selected fixture.
    crs_root = next((candidate for candidate in (source_root, *source_root.parents)
                     if (candidate / "rules").is_dir()), None)
    if crs_root is not None:
        try:
            from source_provenance import inspect as inspect_source
            source_provenance = inspect_source(crs_root)
        except (OSError, ValueError) as error:
            source_provenance = {"status": "held_provenance_unverified", "root": str(crs_root), "error": str(error)}
    else:
        source_provenance = {"status": "not_crs_tree", "fixture_root": str(source_root),
                             "note": "fixture identity is checked per selected source file"}
    if len(set(selections)) != len(selections): raise ValueError('duplicate source selection')
    rows=[]
    file_index = {}
    for file_row in inventory.get('files', []):
        file_index.setdefault(file_row.get('path'), []).append(file_row)
    for path, ordinal in selections:
        matches=file_index.get(path, [])
        if len(matches)!=1 or matches[0].get('status')!='parsed':
            rows.append({'source_path':path,'ordinal':ordinal,'status':'failed','failure':'source absent/ambiguous/unparsed'}); continue
        tests=matches[0].get('tests',[])
        if ordinal<0 or ordinal>=len(tests):
            rows.append({'source_path':path,'ordinal':ordinal,'status':'failed','failure':'ordinal out of range'}); continue
        ident=tests[ordinal].get('identity',{})
        if ident.get('path')!=path or ident.get('ordinal')!=ordinal or ident.get('sha256')!=matches[0].get('sha256'):
            rows.append({'source_path':path,'ordinal':ordinal,'status':'failed','failure':'identity mismatch'}); continue
        source_file=source_root/path
        try:
            source_bytes=source_file.read_bytes()
        except OSError as error:
            rows.append({'source_path':path,'ordinal':ordinal,'status':'failed',
                         'failure':f'source unavailable: {error}',
                         'source_identity':{'path':path,'expected_sha256':matches[0].get('sha256'),
                                            'status':'unavailable'}}); continue
        source_sha=hashlib.sha256(source_bytes).hexdigest()
        if source_sha != matches[0].get('sha256'):
            rows.append({'source_path':path,'ordinal':ordinal,'status':'failed',
                         'failure':'source bytes do not match pinned inventory identity',
                         'source_identity':{'path':path,'expected_sha256':matches[0].get('sha256'),
                                            'observed_sha256':source_sha,'status':'mismatch'}}); continue
        dest=output/f'{hashlib.sha256((path+"#"+str(ordinal)).encode()).hexdigest()[:16]}'
        cmd=['python3',str(Path(__file__).with_name('original_stage_pair.py')),str(manifest),str(source_root),path,str(ordinal),str(dest),'--rust',str(rust),'--native',str(native),'--stage-runner',str(stage_runner),'--profile',str(profile)]
        if host_receipt is not None:
            cmd += ['--host-receipt', str(host_receipt)]
        # In-process only: the validated object never crosses an untrusted CLI
        # boundary. Standalone run() continues to construct its own snapshot.
        try:
            report = run_pair(manifest, source_root, path, ordinal, rust, native,
                              dest, profile, stage_runner, host_receipt,
                              _validated_snapshot=snapshot)
            returncode, stdout, stderr = 0, b"", b""
        except (OSError, ValueError, RuntimeError) as error:
            returncode, stdout, stderr, report = 1, b"", str(error).encode(), None
        report_path=dest/'original-stage-pair.json'; error=None
        if report is not None:
            pass
        elif report_path.exists():
            try: report=json.loads(report_path.read_text())
            except (OSError,json.JSONDecodeError) as e: error=f'invalid report: {e}'
        else: error='runner produced no report'
        valid=(report is not None and report.get('manifest',{}).get('sha256')==digest
               and report.get('source',{}).get('path')==path
               and report.get('source',{}).get('ordinal')==ordinal
               and report.get('source',{}).get('sha256')==matches[0].get('sha256')
               and report.get('stage_count')==len(tests[ordinal].get('stages',[])))
        # A held report is valid evidence of an attempted stage, even when the
        # runner exits zero. Never collapse that state into a successful batch.
        stage_rows=report.get('observations',[]) if isinstance(report,dict) else []
        def attributable_assertions(row: Any, index: int) -> bool:
            if not isinstance(row, dict): return False
            ident=row.get('identity', {})
            if (ident.get('path') != path or ident.get('sha256') != matches[0].get('sha256')
                    or ident.get('ordinal') != ordinal or ident.get('stage_ordinal') != index
                    or index >= len(tests[ordinal].get('stages', []))): return False
            expected_identity = tests[ordinal].get('stages', [])[index].get('identity')
            if expected_identity is not None and ident != expected_identity: return False
            sides=row.get('original_assertions')
            if not isinstance(sides, dict) or set(sides) != {'rust','native'}: return False
            for side in sides.values():
                predicates=side.get('predicates') if isinstance(side,dict) else None
                if (not isinstance(predicates,list) or not predicates
                        or any(not isinstance(p,dict) or p.get('result') not in {'pass','fail'}
                               for p in predicates)):
                    return False
                outcome = side.get('outcome')
                expected_outcome = 'fail' if any(p['result'] == 'fail' for p in predicates) else 'pass'
                if outcome != expected_outcome: return False
            # `evidence_complete` and `compatibility` are summaries, not source
            # evidence. Require both observable result channels and verify the
            # reported comparison against their final ordered stored snapshots.
            rust, native = row.get('rust'), row.get('native')
            if not isinstance(rust, dict) or not isinstance(native, dict): return False
            rust_rows, native_rows = rust.get('stored_messages'), native.get('stored_messages')
            if not isinstance(rust_rows, list) or not rust_rows or not isinstance(native_rows, list) or not native_rows: return False
            for channel in (rust, native):
                phases = channel.get('phase_returns')
                snapshots = channel.get('stored_messages')
                if (not isinstance(phases, list) or len(phases) != 6
                        or not isinstance(snapshots, list) or len(snapshots) != 6): return False
                if any(not isinstance(item, dict) or not isinstance(item.get('ids'), list)
                       for item in snapshots): return False
            rust_ids, native_ids = rust_rows[-1].get('ids'), native_rows[-1].get('ids')
            if not isinstance(rust_ids, list) or not isinstance(native_ids, list): return False
            engine = row.get('engine_stage_file_profile')
            if not isinstance(engine, dict) or engine.get('status') != 'observed': return False
            engine_ids = engine.get('stored_log_ids')
            if isinstance(engine_ids, list):
                # Producer reports are stage-local: one ordered ID list per
                # observation. Validate association via the stage identity.
                stage_engine_ids = engine_ids
            elif isinstance(engine_ids, dict):
                stage_engine_ids = engine_ids.get(index, engine_ids.get(str(index)))
            else:
                stage_engine_ids = None
            if not isinstance(stage_engine_ids, list): return False
            same = (stage_engine_ids == rust_ids
                    and rust.get('phase_returns') == native.get('phase_returns')
                    and rust_rows == native_rows)
            equal = rust_ids == native_ids
            return (row.get('paired_stored_ids_equal') is equal
                    and row.get('observable_results_equal') is same
                    and row.get('compatibility') == ('compatible' if same else 'disagreement')
                    and not row.get('holds'))
        stages_complete=(isinstance(stage_rows,list) and len(stage_rows)==(report.get('stage_count') if isinstance(report,dict) else -1)
                         and all(isinstance(row,dict) and row.get('evidence_complete') is True
                                 and row.get('compatibility') in {'compatible','disagreement'}
                                 and attributable_assertions(row,index)
                                 for index,row in enumerate(stage_rows))
                         and report.get('fully_observed_original_stage_count')==len(stage_rows))
        status='observed' if valid and returncode==0 and stages_complete else 'failed'
        failure=error or (None if status=='observed' else
            ('child exited nonzero' if returncode!=0 else
             'report identity/completeness mismatch' if not valid else 'report contains held/incomplete stages'))
        rows.append({'source_path':path,'source_sha256':matches[0]['sha256'],'source_identity':
                     {'path':path,'sha256':source_sha,'status':'verified_exact_file_bytes'},
                     'source_provenance':source_provenance,
                     'producer_source_provenance':(report.get('source_provenance')
                         if isinstance(report,dict) else None),
                     'ordinal':ordinal,'test_id':tests[ordinal].get('test_id'),'inventory_sha256':digest,'command':cmd,'returncode':returncode,'stdout':stdout.decode('utf-8','replace'),'stderr':stderr.decode('utf-8','replace'),'report_path':str(report_path),'report':report,'status':status,'failure':failure})
    expected={(p,o) for p,o in selections}; seen=[(r['source_path'],r['ordinal']) for r in rows]
    completeness={'expected':len(expected),'reported':len(seen),'duplicates':len(seen)-len(set(seen)),'missing':sorted(expected-set(seen)),'unexpected':sorted(set(seen)-expected)}
    status='complete' if expected and len(rows)==len(expected) and not completeness['duplicates'] and not completeness['missing'] and not completeness['unexpected'] and all(r['status']=='observed' for r in rows) else 'incomplete'
    # Accounting consumes only rows attributable to the selected inventory
    # identity and a report bound to this manifest/source. Raw child output is
    # retained above, but malformed/duplicate identities cannot inflate totals.
    attributed=[]
    for batch_row in rows:
        report=batch_row.get('report')
        # A nonzero launch/runner exit does not erase already emitted,
        # identity-bound stage observations. Attribute those observations,
        # while keeping the enclosing row failed above.
        if (not isinstance(report,dict)
                or report.get('manifest',{}).get('sha256') != digest
                or report.get('source',{}).get('path') != batch_row['source_path']
                or report.get('source',{}).get('ordinal') != batch_row['ordinal']
                or report.get('source',{}).get('sha256') != batch_row.get('source_sha256')):
            continue
        source_entry=next((f for f in inventory.get('files',[]) if f.get('path')==batch_row['source_path']),None)
        if not source_entry: continue
        tests=source_entry.get('tests',[])
        ordinal=batch_row['ordinal']
        if ordinal < 0 or ordinal >= len(tests): continue
        expected_stages=tests[ordinal].get('stages',[])
        observations=report.get('observations',[])
        if not isinstance(observations,list): continue
        seen_stage_indices=set()
        for stage in observations:
            ident=stage.get('identity') if isinstance(stage,dict) else None
            if not isinstance(ident,dict): continue
            index=ident.get('stage_ordinal')
            if (not isinstance(index,int) or isinstance(index,bool) or index < 0
                    or index >= len(expected_stages) or index in seen_stage_indices): continue
            expected_identity=expected_stages[index].get('identity')
            if (ident.get('path') != batch_row['source_path']
                    or ident.get('sha256') != batch_row.get('source_sha256')
                    or ident.get('ordinal') != ordinal
                    or (expected_identity is not None and ident != expected_identity)):
                continue
            seen_stage_indices.add(index)
            attributed.append(stage)
    stage_rows=attributed
    paired_actual=sum(isinstance(s.get('rust'),dict) and isinstance(s.get('native'),dict)
                      for s in stage_rows)
    actual_by_side={side:sum(isinstance(s.get(side),dict) for s in stage_rows)
                    for side in ('rust','native')}
    side_assertions={side:{'pass':0,'fail':0,'missing':0} for side in ('rust','native')}
    for stage in stage_rows:
        assertions=stage.get('original_assertions',{}) if isinstance(stage,dict) else {}
        for side in side_assertions:
            predicates=assertions.get(side,{}).get('predicates',[]) if isinstance(assertions,dict) else []
            if not predicates:
                side_assertions[side]['missing']+=1
            else:
                for predicate in predicates:
                    value=predicate.get('result') if isinstance(predicate,dict) else None
                    if value in {'pass','fail'}: side_assertions[side][value]+=1
                    else: side_assertions[side]['missing']+=1
    # Partition the *selected stage identities*, rather than merely counting
    # observation rows. Producers may stop before emitting any rows (e.g. a
    # whole-test dependency hold), so the inventory is the denominator and
    # absence of an observation is not silently lost.
    selected_stage_count = sum(
        len(next((f.get('tests', [])[ordinal].get('stages', [])
                  for f in inventory.get('files', [])
                  if f.get('path') == path and f.get('status') == 'parsed'
                  and 0 <= ordinal < len(f.get('tests', []))), []))
        for path, ordinal in selections)
    stage_states = {'evidence_complete': 0, 'disagreement': 0,
                    'held': 0, 'missing_observation': 0}
    represented = set()
    held_without_rows = 0
    for batch_row in rows:
        report = batch_row.get('report')
        if not isinstance(report, dict):
            continue
        source_entry = next((f for f in inventory.get('files', [])
                             if f.get('path') == batch_row['source_path']), None)
        ordinal = batch_row['ordinal']
        if not source_entry or ordinal < 0 or ordinal >= len(source_entry.get('tests', [])):
            continue
        expected = source_entry['tests'][ordinal].get('stages', [])
        by_index = {}
        for stage in report.get('observations', []):
            ident = stage.get('identity', {}) if isinstance(stage, dict) else {}
            index = ident.get('stage_ordinal') if isinstance(ident, dict) else None
            expected_identity = expected[index].get('identity') if isinstance(index, int) and 0 <= index < len(expected) else None
            if (isinstance(index, int) and not isinstance(index, bool) and 0 <= index < len(expected)
                    and ident.get('path') == batch_row['source_path']
                    and ident.get('sha256') == batch_row.get('source_sha256')
                    and ident.get('ordinal') == ordinal
                    and (expected_identity is None or ident == expected_identity)):
                by_index[index] = stage
        whole_hold = report.get('dispatch') == 'held_whole_test_no_partial_execution'
        for index, expected_stage in enumerate(expected):
            identity = (batch_row['source_path'], ordinal, index)
            if identity in represented:
                continue
            represented.add(identity)
            stage = by_index.get(index)
            if stage is None:
                state = 'held' if whole_hold else 'missing_observation'
                if whole_hold: held_without_rows += 1
            elif (stage.get('dispatch') == 'held' or stage.get('compatibility') == 'held'
                  or stage.get('hold_reasons') or stage.get('holds')):
                state = 'held'
            elif (stage.get('evidence_complete') is True
                  and stage.get('observable_results_equal') is False
                  and attributable_assertions(stage, index)):
                state = 'disagreement'
            elif (stage.get('evidence_complete') is True
                  and attributable_assertions(stage, index)):
                state = 'evidence_complete'
            else:
                state = 'missing_observation'
            stage_states[state] += 1
    unrepresented = max(0, selected_stage_count - len(represented))
    # If inventory identities could not be mapped, keep them explicitly in
    # the incomplete bucket; never turn unavailable evidence into a pass.
    stage_states['missing_observation'] += unrepresented
    accounting={'distinct_actual_executions_by_side':actual_by_side,
        'distinct_actual_paired_executions':paired_actual,
        'evidence_complete_stages':sum(isinstance(s,dict) and s.get('evidence_complete') is True
                                       and attributable_assertions(s,s['identity']['stage_ordinal'])
                                       for s in stage_rows),
        'original_assertions_by_side':side_assertions,
        'behavioral_agreements':sum(isinstance(s,dict) and s.get('observable_results_equal') is True for s in stage_rows),
        'behavioral_disagreements':sum(isinstance(s,dict) and s.get('observable_results_equal') is False
                                       and isinstance(s.get('rust'),dict) and isinstance(s.get('native'),dict)
                                       for s in stage_rows),
        # Dispatch holds precede compatibility evaluation. Include either
        # explicit stage dispatch or hold reasons; compatibility alone misses
        # all pre-execution holds in current producer reports.
        'held_stages':stage_states['held'],
        'stage_partition':stage_states,
        'unrepresented_selected_stages':unrepresented,
        'selected_stage_count':selected_stage_count,
        'launch_failures':sum(r.get('status') == 'failed' for r in rows),
        'held_or_incomplete_stages':sum(isinstance(s,dict) and
            (s.get('compatibility')=='held' or s.get('dispatch')=='held' or
             bool(s.get('hold_reasons')) or bool(s.get('holds'))) for s in stage_rows)}
    return {'schema':'crs-actual-batch/2','status':status,'inventory_sha256':digest,'source_provenance':source_provenance,'accounting':accounting,'profile':{'path':str(profile),'sha256':hashlib.sha256(profile.read_bytes()).hexdigest(),'host_receipt_sha256':receipt_digest,'receipt_validated':receipt_digest is not None,'host_tree_fingerprint':tree_fingerprint if receipt_digest is not None else None,'ordered_data_resource_count':len(resources) if receipt_digest is not None else None,'effective_host_claim':False},'completeness':completeness,'rows':rows}


def main():
 p=argparse.ArgumentParser(description=__doc__); p.add_argument('--manifest',type=Path,required=True); p.add_argument('--source-root',type=Path,required=True); p.add_argument('--selection',type=Path,required=True,help='JSON array of {source_path,ordinal}'); p.add_argument('--output',type=Path,required=True); p.add_argument('--rust',type=Path,required=True); p.add_argument('--native',type=Path,required=True); p.add_argument('--stage-runner',type=Path,required=True); p.add_argument('--profile',type=Path,required=True); p.add_argument('--host-receipt',type=Path); p.add_argument('--limit',type=int,default=100); a=p.parse_args()
 selection=json.loads(a.selection.read_text()); pairs=[(x['source_path'],x['ordinal']) for x in selection]
 result=run_batch(a.manifest,a.source_root,pairs,a.output,a.rust,a.native,a.stage_runner,a.profile,host_receipt=a.host_receipt,limit=a.limit)
 a.output.mkdir(parents=True,exist_ok=True); (a.output/'batch-report.json').write_text(json.dumps(result,indent=2)+'\n')
 print(json.dumps({'status':result['status'],'rows':len(result['rows']),'report':str(a.output/'batch-report.json')}))
 if result['status']!='complete': raise SystemExit(1)
if __name__=='__main__': main()
