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
  def run_pair(manifest, source_root, path, ordinal, rust, native, dest, profile, stage_runner, host_receipt, **kwargs):
   dest.mkdir(parents=True)
   return {'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[observed('compatible',0),observed('disagreement',1)]}
  with patch('original_stage_pair.run',run_pair):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('rust'),Path('native'),Path('stage'),self.profile)
  self.assertEqual(r['status'],'complete'); self.assertEqual(r['rows'][0]['status'],'observed'); self.assertFalse(r['profile']['effective_host_claim'])
  self.assertEqual(r['accounting']['distinct_actual_paired_executions'],2)
  self.assertEqual(r['accounting']['behavioral_disagreements'],1)
 def test_inventory_validation_constructed_once_for_pinned_batch(self):
  # Use the small local fixture and substitute the pinned digest solely to
  # instrument the batch boundary; the child is stubbed and no CRS is run.
  digest=actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()
  calls=[]
  class Snapshot:
   def __init__(self,*args): calls.append(args)
  report={'manifest':{'sha256':digest},'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},
   'stage_count':2,'fully_observed_original_stage_count':0,'observations':[]}
  def run_pair(*args,**kwargs):
   self.assertIsInstance(kwargs.get('_validated_snapshot'),Snapshot)
   return report
  with (patch.object(actual_batch,'INVENTORY_SHA256',digest,create=True),
        patch('original_stage_pair.INVENTORY_SHA256',digest),
        patch('original_stage_pair.InventorySnapshot',Snapshot),
        patch('original_stage_pair.run',run_pair)):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'instrument',
       Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(len(calls),1)
  self.assertEqual(result['rows'][0]['status'],'failed')
 def test_real_snapshot_and_pair_selection_are_shared_by_bounded_batch(self):
  # Real inventory generation, freezing, selection and held-report execution;
  # only the pinned digest is substituted for this isolated synthetic input.
  import original_stage_pair as pair
  from inventory import inventory as generate
  self.source.write_text('tests:\n' + ''.join(
   f'  - test_id: case{i}\n    stages:\n'
   '      - input: {method: GET, port: 65536, uri: /known}\n'
   '      - input: {method: GET, port: 65536, uri: /dependent}\n' for i in range(3)))
  self.manifest.write_text(json.dumps(generate(self.d)))
  digest=actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()
  output=self.d/'real-bounded'
  with (patch.object(pair,'INVENTORY_SHA256',digest),
        patch('inventory.inventory',wraps=generate) as construction,
        patch.object(pair.InventorySnapshot,'select',autospec=True,
                     side_effect=pair.InventorySnapshot.select) as select,
        patch.object(pair,'execute',side_effect=AssertionError('must not dispatch held input'))):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',i) for i in range(3)],
     output,Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(construction.call_count,1)
  self.assertEqual(select.call_count,3)
  self.assertEqual(result['status'],'incomplete')
  self.assertEqual((output/'source-inventory.json').read_bytes(),self.manifest.read_bytes())
  for row in result['rows']:
   report=row['report']
   self.assertEqual(report['stage_count'],2)
   self.assertEqual(report['paired_actual_stage_count'],0)
   self.assertEqual([item['identity']['stage_ordinal'] for item in report['observations']],[0,1])
   self.assertIn('prior_stage_host_response_and_session_state_unavailable',
                 report['observations'][1]['hold_reasons'])
  self.assertEqual(len(list(output.rglob('source-inventory.json'))),1)
 def test_failure_and_duplicate_controls(self):
  with self.assertRaises(ValueError): actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)]*2,self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  def bad(*args,**kwargs): raise RuntimeError('fault')
  with patch('original_stage_pair.run',bad):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertEqual(r['rows'][0]['status'],'failed'); self.assertEqual(r['rows'][0]['stderr'],'fault')
 def test_partial_child_report_is_retained_and_counted_as_observed_execution(self):
  stage={'identity':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0,'stage_ordinal':0},
   'rust':{'phase_returns':[0]*6},'native':{'phase_returns':[0]*6},
   'original_assertions':{'rust':{'predicates':[{'result':'pass'}]},
                          'native':{'predicates':[{'result':'pass'}]}}}
  def failed_pair(manifest, source_root, path, ordinal, rust, native, dest, profile, stage_runner, host_receipt, **kwargs):
   dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},
    'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,
    'observations':[stage]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   raise RuntimeError('child failure')
  with patch('original_stage_pair.run',failed_pair):
   result=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'failed-report',
    Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(result['rows'][0]['report']['observations'],[stage])
  self.assertEqual(result['accounting']['distinct_actual_paired_executions'],1)
  self.assertEqual(result['accounting']['distinct_actual_executions_by_side'],{'rust':1,'native':1})
  self.assertEqual(result['accounting']['original_assertions_by_side'],
   {'rust':{'pass':1,'fail':0,'missing':0},'native':{'pass':1,'fail':0,'missing':0}})
 def test_zero_exit_held_report_and_wrong_identity_are_not_success(self):
  def report(path='local.yaml', sha=None, stages=None, observed=2):
   return {'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':path,'sha256':sha or self.source_sha,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':observed,'observations': stages or []}
  def held_pair(*args,**kw):
   dest=args[6]; dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':self.source_sha,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':1,'observations':[{'evidence_complete':True,'compatibility':'compatible'},{'evidence_complete':False,'compatibility':'held','holds':['missing assertion']} ]}
   return report
  with patch('original_stage_pair.run',held_pair):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'held',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('held',r['rows'][0]['failure'])
  def wrong_pair(*args,**kw): return report('elsewhere','a'*64,[{'evidence_complete':True,'compatibility':'compatible'}]*2)
  with patch('original_stage_pair.run',wrong_pair):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'wrong',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('identity',r['rows'][0]['failure'])
 def test_complete_flag_without_attributable_assertions_is_rejected(self):
  def invoke(*args,**kw):
   dest=args[6]; dest.mkdir(parents=True)
   row={'evidence_complete':True,'compatibility':'compatible','identity':{'path':'other','sha256':'a'*64,'ordinal':0,'stage_ordinal':0},'original_assertions':{}}
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[row,row]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return report
  with patch('original_stage_pair.run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'badassert',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete')
  self.assertEqual(r['accounting']['distinct_actual_paired_executions'],0)
  self.assertEqual(r['accounting']['evidence_complete_stages'],0)
 def test_phase_disagreement_with_equal_ids_is_reliable_and_not_compatible(self):
  def invoke(*args,**kw):
   dest=args[6]; dest.mkdir(parents=True)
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
   return report
  with patch('original_stage_pair.run',invoke):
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
  def stopped_pair(*args, **kwargs):
   seen.extend(['--profile', str(args[7])])
   raise RuntimeError('synthetic harness stop')
  with patch('original_stage_pair.run',stopped_pair):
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
