import json, tempfile, unittest, sys
from pathlib import Path
from unittest.mock import patch
import actual_batch

class ActualBatchTests(unittest.TestCase):
 def test_cli_output_contract_is_directory_with_batch_report(self):
  with tempfile.TemporaryDirectory() as td:
   root=Path(td); selection=root/'selection.json'; selection.write_text('[]')
   output=root/'producer-output'
   result={'schema':'crs-actual-batch/2','status':'complete','rows':[]}
   args=['actual_batch.py','--manifest',str(root/'manifest'),'--source-root',str(root),
    '--selection',str(selection),'--output',str(output),'--rust','r','--native','n',
    '--stage-runner','s','--profile',str(root/'profile')]
   with patch.object(sys,'argv',args), patch.object(actual_batch,'run_batch',return_value=result):
    actual_batch.main()
   self.assertTrue(output.is_dir())
   self.assertEqual(json.loads((output/'batch-report.json').read_text()),result)

 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory(); self.d=Path(self.tmp.name)
  self.manifest=self.d/'inventory.json'; self.profile=self.d/'profile'; self.profile.write_text('profile')
  self.source=self.d/'local.yaml'; self.source.write_text('fixture: original\n')
  self.source_sha=actual_batch.hashlib.sha256(self.source.read_bytes()).hexdigest()
  self.manifest.write_text(json.dumps({'files':[{'path':'local.yaml','status':'parsed','sha256':self.source_sha,'tests':[{'ordinal':0,'test_id':'benign','identity':{'path':'local.yaml','ordinal':0,'sha256':self.source_sha},'stages':[{},{}]}]}]}))
 def write_host_receipt(self, path):
  digest=actual_batch.hashlib.sha256(self.profile.read_bytes()).hexdigest()
  source={'path':str(self.profile.resolve()),'size':len(self.profile.read_bytes()),'sha256':digest}
  receipt={'status':'materialized','effective_profile_path':str(self.profile.resolve()),
   'effective_profile_sha256':digest,'ordered_configuration_sources':[source],
   'ordered_data_resources':[],
   'materialization_receipt':{'status':'materialized','paths':[str(self.profile.resolve())],'errors':[]}}
  receipt['tree_fingerprint']=actual_batch.hashlib.sha256(json.dumps(
   {'sources':receipt['ordered_configuration_sources'],'resources':[],
    'effective_profile_sha256':digest},sort_keys=True,separators=(',',':')).encode()).hexdigest()
  path.write_text(json.dumps(receipt))
 def tearDown(self): self.tmp.cleanup()
 def test_positive_complete_kat_and_benign_stage(self):
  def observed(compatibility, stage):
   ids=[911] if compatibility=='compatible' else [912]
   native_ids=ids if compatibility=='compatible' else [913]
   rust_rows=[{'ids':ids} for _ in range(6)]
   native_rows=[{'ids':native_ids} for _ in range(6)]
   equal=compatibility=='compatible'
   return {'evidence_complete':True,'compatibility':compatibility,
    'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':stage},
    'rust':{'phase_returns':[0]*6,'stored_messages':rust_rows},
    'native':{'phase_returns':[0]*6,'stored_messages':native_rows},
    'engine_stage_file_profile':{'status':'observed','stored_log_ids':ids},
    'paired_stored_ids_equal':equal,'observable_results_equal':equal,'holds':[],
    'original_assertions':{side:{'predicates':[{'predicate':'log.expect_id','result':result}],
      'outcome':'fail' if result=='fail' else 'pass'}
     for side,result in [('rust','fail'),('native','pass')]}}
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   (dest/'original-stage-pair.json').write_text(json.dumps({'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[observed('compatible',0),observed('disagreement',1)]}))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('rust'),Path('native'),Path('stage'),self.profile)
  self.assertEqual(r['status'],'complete'); self.assertEqual(r['rows'][0]['status'],'observed'); self.assertFalse(r['profile']['effective_host_claim'])
  self.assertEqual(r['accounting']['distinct_actual_paired_executions'],2)
  self.assertEqual(r['accounting']['behavioral_disagreements'],1)
 def test_failure_and_duplicate_controls(self):
  with self.assertRaises(ValueError): actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)]*2,self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  def bad(cmd,**kw): return type('P',(),{'returncode':1,'stdout':b'partial','stderr':b'fault'})()
  with patch.object(actual_batch.subprocess,'run',bad):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertEqual(r['rows'][0]['status'],'failed'); self.assertEqual(r['rows'][0]['stderr'],'fault')
 def test_failed_child_report_retains_and_counts_bound_partial_observation(self):
  stage={'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':0},
   'rust':{'phase_returns':[0]*6},'native':{'phase_returns':[0]*6},
   'original_assertions':{'rust':{'predicates':[{'result':'pass'}]},
                          'native':{'predicates':[{'result':'pass'}]}}}
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,
    'observations':[stage]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':1,'stdout':b'partial','stderr':b'child failure'})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'failed-report',
    Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(result['rows'][0]['report']['observations'],[stage])
  self.assertEqual(result['accounting']['distinct_actual_paired_executions'],1)
  self.assertEqual(result['accounting']['distinct_actual_executions_by_side'],{'rust':1,'native':1})
  self.assertEqual(result['accounting']['original_assertions_by_side'],
   {'rust':{'pass':1,'fail':0,'missing':0},'native':{'pass':1,'fail':0,'missing':0}})
 def test_zero_exit_held_report_and_wrong_identity_are_not_success(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':1,'observations':[{'evidence_complete':True,'compatibility':'compatible'},{'evidence_complete':False,'compatibility':'held','holds':['missing assertion']} ]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':0,'stdout':b'held','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'held',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('held',r['rows'][0]['failure'])
  # The unmodified stage-pair producer emits pre-execution holds as dispatch
  # metadata; compatibility is intentionally absent until comparison runs.
  # Preserve this exact report shape as a known-answer accounting regression.
  def dispatch_held(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   held={'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':1},
         'dispatch':'held','hold_reasons':['dependency unavailable']}
   (dest/'original-stage-pair.json').write_text(json.dumps({'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,'observations':[
     {'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':0},'compatibility':'compatible','rust':{'phase_returns':[0]},'native':{'phase_returns':[0]}}, held]}))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',dispatch_held):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'dispatch-held',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['accounting']['held_or_incomplete_stages'],1)
  self.assertEqual(r['accounting']['distinct_actual_executions_by_side'],{'rust':1,'native':1})
  def wrong(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   (dest/'original-stage-pair.json').write_text(json.dumps({'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'elsewhere','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[{'evidence_complete':True,'compatibility':'compatible'}]*2}))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',wrong):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'wrong',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('identity',r['rows'][0]['failure'])

 def test_whole_test_hold_without_observation_rows_is_partitioned(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},
    'stage_count':2,'dispatch':'held_whole_test_no_partial_execution','observations':[]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':1,'stdout':b'held','stderr':b'dependency unavailable'})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'whole-hold',
    Path('r'),Path('n'),Path('s'),self.profile)
  accounting=result['accounting']
  self.assertEqual(accounting['selected_stage_count'],2)
  self.assertEqual(accounting['stage_partition'],{'evidence_complete':0,'disagreement':0,
   'held':2,'missing_observation':0})
  self.assertEqual(accounting['held_stages'],2)
  self.assertEqual(accounting['launch_failures'],1)
  self.assertEqual(accounting['distinct_actual_paired_executions'],0)

 def test_retained_unmodified_producer_whole_test_hold_fixture(self):
  report=json.loads((Path(__file__).parent/'fixtures/actual-batch/real-whole-test-hold.json').read_text())
  self.assertEqual(report['schema'],'crs-original-stage-pair/1')
  self.assertEqual(report['dispatch'],'held_whole_test_no_partial_execution')
  self.assertEqual(report['stage_count'],1)
  self.assertEqual(report['observations'][0]['dispatch'],'held')
  self.assertTrue(report['observations'][0]['hold_reasons'])
  self.assertNotIn('rust',report['observations'][0])
  self.assertNotIn('native',report['observations'][0])

 def test_stage_partition_keeps_partial_evidence_separate_from_failed_launch(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   observed={'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':0},
    'evidence_complete':False,'compatibility':'disagreement','observable_results_equal':False,
    'rust':{'phase_returns':[0]},'native':{'phase_returns':[1]}}
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,
    'observations':[observed]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':2,'stdout':b'partial','stderr':b'failed after first stage'})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'partial-partition',
    Path('r'),Path('n'),Path('s'),self.profile)
  accounting=result['accounting']
  self.assertEqual(accounting['launch_failures'],1)
  self.assertEqual(accounting['stage_partition'],{'evidence_complete':0,'disagreement':0,
   'held':0,'missing_observation':2})
  self.assertEqual(accounting['distinct_actual_paired_executions'],1)
 def test_complete_flag_without_attributable_assertions_is_rejected(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   row={'evidence_complete':True,'compatibility':'compatible','identity':{'path':'other','sha256':'a'*64,'ordinal':0,'stage_ordinal':0},'original_assertions':{}}
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[row,row]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'badassert',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete')
  self.assertEqual(r['accounting']['distinct_actual_paired_executions'],0)
  self.assertEqual(r['accounting']['evidence_complete_stages'],0)
 def test_phase_disagreement_with_equal_ids_is_reliable_and_not_compatible(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   ident={'path':'local.yaml','sha256':self.source_sha,'ordinal':0}
   rows=[]
   for i in range(2):
    rid={'ids':[911]}; nid={'ids':[911]}
    rows.append({'identity':{**ident,'stage_ordinal':i},'evidence_complete':True,
     'compatibility':'disagreement','paired_stored_ids_equal':True,
     'observable_results_equal':False,'holds':[],
     'rust':{'phase_returns':[0]*6,'stored_messages':[rid]*6},
     'native':{'phase_returns':[0,0,1,0,0,0],'stored_messages':[nid]*6},
     'engine_stage_file_profile':{'status':'observed','stored_log_ids':{i:[911]}},
     'original_assertions':{side:{'predicates':[{'predicate':'expected absence','result':result}],
      'outcome':result} for side,result in [('rust','fail'),('native','fail')]}})
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,
    'fully_observed_original_stage_count':2,'observations':rows}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'phase-diff',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'complete')
  self.assertEqual(r['rows'][0]['status'],'observed')
 def test_bound(self):
  with self.assertRaises(ValueError): actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'o',Path('r'),Path('n'),Path('s'),self.profile,limit=0)
 def test_empty_selection_is_not_a_completed_run(self):
  result=actual_batch.run_batch(self.manifest,self.d,[],self.d/'empty',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(result['status'],'incomplete')
 def test_source_file_hash_is_bound_before_execution(self):
  self.source.write_text('changed whitespace\n')
  with patch.object(actual_batch.subprocess,'run',side_effect=AssertionError('must not execute')):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'changed-source',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(result['status'],'incomplete')
  self.assertEqual(result['rows'][0]['source_identity']['status'],'mismatch')
  self.assertEqual(result['accounting']['distinct_actual_paired_executions'],0)
 def test_verified_receipt_binds_profile_bytes_and_ordered_reads(self):
  import hashlib
  receipt=self.d/'host.json'
  self.write_host_receipt(receipt)
  digest=hashlib.sha256(self.profile.read_bytes()).hexdigest()
  with patch.object(actual_batch.subprocess,'run',side_effect=OSError('not invoked for empty selection')):
   result=actual_batch.run_batch(self.manifest,self.d,[],self.d/'receipt',Path('r'),Path('n'),Path('s'),self.profile,host_receipt=receipt)
  self.assertTrue(result['profile']['receipt_validated'])
  self.assertFalse(result['profile']['effective_host_claim'])
  self.assertEqual(result['profile']['host_receipt_sha256'],hashlib.sha256(receipt.read_bytes()).hexdigest())
  self.profile.write_text('changed')
  with self.assertRaisesRegex(ValueError,'effective profile'):
   actual_batch.run_batch(self.manifest,self.d,[],self.d/'changed',Path('r'),Path('n'),Path('s'),self.profile,host_receipt=receipt)
 def test_receipt_cannot_substitute_sources_for_effective_profile(self):
  import hashlib
  digest=hashlib.sha256(self.profile.read_bytes()).hexdigest()
  receipt=self.d/'host.json'
  self.write_host_receipt(receipt)
  record=json.loads(receipt.read_text()); record.pop('effective_profile_path'); record.pop('effective_profile_sha256')
  receipt.write_text(json.dumps(record))
  with self.assertRaisesRegex(ValueError,'effective profile'):
   actual_batch.run_batch(self.manifest,self.d,[],self.d/'reject',Path('r'),Path('n'),Path('s'),self.profile,host_receipt=receipt)
 def test_malformed_source_receipt_entries_fail_as_validation_errors(self):
  import hashlib
  digest=hashlib.sha256(self.profile.read_bytes()).hexdigest()
  receipt=self.d/'malformed.json'
  for source in [None, {'path': str(self.profile), 'size': 'bad', 'sha256': digest}]:
   self.write_host_receipt(receipt)
   record=json.loads(receipt.read_text()); record['ordered_configuration_sources']=[source]
   receipt.write_text(json.dumps(record))
   with self.subTest(source=source), self.assertRaisesRegex(ValueError,'source entry is malformed'):
    actual_batch.run_batch(self.manifest,self.d,[],self.d/'malformed',Path('r'),Path('n'),Path('s'),self.profile,host_receipt=receipt)
 def test_nonempty_batch_passes_receipted_profile_to_pair_runner(self):
  import hashlib
  digest=hashlib.sha256(self.profile.read_bytes()).hexdigest()
  receipt=self.d/'host.json'
  self.write_host_receipt(receipt)
  seen=[]
  def invoke(cmd,**kw):
   seen.extend(cmd)
   return type('P',(),{'returncode':1,'stdout':b'','stderr':b'synthetic harness stop'})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'nonempty',Path('r'),Path('n'),Path('s'),self.profile,host_receipt=receipt)
  self.assertEqual(result['status'],'incomplete')
  self.assertEqual(seen[seen.index('--profile')+1],str(self.profile))
  self.assertEqual(result['profile']['sha256'],digest)
 def test_host_tree_fingerprint_is_required_and_data_resource_bytes_are_bound(self):
  import hashlib
  resource=self.d/'resource.data'; resource.write_bytes(b'known local bytes')
  receipt=self.d/'host.json'; self.write_host_receipt(receipt)
  record=json.loads(receipt.read_text())
  record['ordered_data_resources']=[{'path':str(resource),'size':resource.stat().st_size,
   'sha256':hashlib.sha256(resource.read_bytes()).hexdigest()}]
  record['tree_fingerprint']=hashlib.sha256(json.dumps({'sources':record['ordered_configuration_sources'],
   'resources':record['ordered_data_resources'],'effective_profile_sha256':record['effective_profile_sha256']},
   sort_keys=True,separators=(',',':')).encode()).hexdigest()
  receipt.write_text(json.dumps(record))
  result=actual_batch.run_batch(self.manifest,self.d,[],self.d/'resource',Path('r'),Path('n'),Path('s'),
   self.profile,host_receipt=receipt)
  self.assertEqual(result['profile']['ordered_data_resource_count'],1)
  resource.write_bytes(b'tampered')
  with self.assertRaisesRegex(ValueError,'data-resource bytes'):
   actual_batch.run_batch(self.manifest,self.d,[],self.d/'tampered-resource',Path('r'),Path('n'),
    Path('s'),self.profile,host_receipt=receipt)
if __name__=='__main__': unittest.main()
