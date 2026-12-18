import json, tempfile, unittest
from pathlib import Path
from unittest.mock import patch
import actual_batch

class ActualBatchTests(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory(); self.d=Path(self.tmp.name)
  self.manifest=self.d/'inventory.json'; self.profile=self.d/'profile'; self.profile.write_text('profile')
  self.manifest.write_text(json.dumps({'files':[{'path':'local.yaml','status':'parsed','sha256':'a'*64,'tests':[{'ordinal':0,'test_id':'benign','identity':{'path':'local.yaml','ordinal':0,'sha256':'a'*64},'stages':[{},{}]}]}]}))
 def tearDown(self): self.tmp.cleanup()
 def test_positive_complete_kat_and_benign_stage(self):
  def observed(compatibility, stage):
   ids=[911] if compatibility=='compatible' else [912]
   return {'evidence_complete':True,'compatibility':compatibility,
    'identity':{'path':'local.yaml','sha256':'a'*64,'ordinal':0,'stage_ordinal':stage},
    'rust':{'stored_messages':[{'ids':ids}]},
    'native':{'stored_messages':[{'ids':ids if compatibility=='compatible' else [913]}]},
    'paired_stored_ids_equal':compatibility=='compatible','holds':[],
    'original_assertions':{side:{'predicates':[{'predicate':'log.expect_id','result':result}]}
     for side,result in [('rust','fail'),('native','pass')]}}
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   (dest/'original-stage-pair.json').write_text(json.dumps({'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[observed('compatible',0),observed('disagreement',1)]}))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('rust'),Path('native'),Path('stage'),self.profile)
  self.assertEqual(r['status'],'complete'); self.assertEqual(r['rows'][0]['status'],'observed'); self.assertFalse(r['profile']['effective_host_claim'])
 def test_failure_and_duplicate_controls(self):
  with self.assertRaises(ValueError): actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)]*2,self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  def bad(cmd,**kw): return type('P',(),{'returncode':1,'stdout':b'partial','stderr':b'fault'})()
  with patch.object(actual_batch.subprocess,'run',bad):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'out',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertEqual(r['rows'][0]['status'],'failed'); self.assertEqual(r['rows'][0]['stderr'],'fault')
 def test_zero_exit_held_report_and_wrong_identity_are_not_success(self):
  def invoke(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   report={'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'local.yaml','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':1,'observations':[{'evidence_complete':True,'compatibility':'compatible'},{'evidence_complete':False,'compatibility':'held','holds':['missing assertion']} ]}
   (dest/'original-stage-pair.json').write_text(json.dumps(report))
   return type('P',(),{'returncode':0,'stdout':b'held','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',invoke):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'held',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('held',r['rows'][0]['failure'])
  def wrong(cmd,**kw):
   dest=Path(cmd[6]); dest.mkdir(parents=True)
   (dest/'original-stage-pair.json').write_text(json.dumps({'manifest':{'sha256':actual_batch.hashlib.sha256(self.manifest.read_bytes()).hexdigest()},'source':{'path':'elsewhere','sha256':'a'*64,'ordinal':0},'stage_count':2,'fully_observed_original_stage_count':2,'observations':[{'evidence_complete':True,'compatibility':'compatible'}]*2}))
   return type('P',(),{'returncode':0,'stdout':b'ok','stderr':b''})()
  with patch.object(actual_batch.subprocess,'run',wrong):
   r=actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'wrong',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(r['status'],'incomplete'); self.assertIn('identity',r['rows'][0]['failure'])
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
 def test_bound(self):
  with self.assertRaises(ValueError): actual_batch.run_batch(self.manifest,self.d,[('local.yaml',0)],self.d/'o',Path('r'),Path('n'),Path('s'),self.profile,limit=0)
 def test_empty_selection_is_not_a_completed_run(self):
  result=actual_batch.run_batch(self.manifest,self.d,[],self.d/'empty',Path('r'),Path('n'),Path('s'),self.profile)
  self.assertEqual(result['status'],'incomplete')
if __name__=='__main__': unittest.main()
