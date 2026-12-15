import tempfile
import unittest
from pathlib import Path
from batch import batch
class BatchKat(unittest.TestCase):
    def test_opt_in_distinguishes_producers_and_duplicate_same_side(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); src=root/'inventory'; cfg=root/'config'; cfg.write_text('fruit')
            digest='e'*64
            test={'ordinal':0,'identity':{'path':'fruit.yaml','ordinal':0,'sha256':digest},'stages':[{'ordinal':0}]}
            inv={'files':[{'path':'fruit.yaml','sha256':digest,'tests':[test]}]}
            import json
            src.write_text(json.dumps(inv))
            def rec(side,status='observed'):
                return {'root_binding':d,'digest_binding':'v1','path':'fruit.yaml','ordinal':0,'stage_ordinal':0,
                        'sha256':digest,'status':status,'producer_id':side}
            kw=dict(root=d,digest_source='v1',source_path=str(src),config_path=str(cfg),output_dir='raw')
            one=batch(inv,[rec('left'),rec('right','failed')],producer_ids=('left','right'),**kw)
            stage=one['tests'][0]['stages'][0]
            self.assertEqual([p['status'] for p in stage['producers']],['observed','failed'])
            duplicate=batch(inv,[rec('left'),rec('left'),rec('right')],producer_ids=('left','right'),**kw)
            self.assertEqual([p['status'] for p in duplicate['tests'][0]['stages'][0]['producers']],['duplicate','observed'])
            partial=batch(inv,[rec('left')],producer_ids=('left','right'),**kw)
            self.assertEqual([p['status'] for p in partial['tests'][0]['stages'][0]['producers']],['observed','missing'])
            unexpected=batch(inv,[rec('left'),rec('right'),rec('intruder')],producer_ids=('left','right'),**kw)
            stage=unexpected['tests'][0]['stages'][0]
            self.assertEqual(stage['status'],'failed')
            self.assertEqual(stage['producers'][-1]['status'],'unexpected')
            self.assertEqual(stage['producers'][-1]['producer_id'],'intruder')
            self.assertEqual(stage['producers'][-1]['records'][0]['original']['producer_id'],'intruder')
    def test_same_basename_stages_failure_timeout_and_missing_sibling(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); src=root/'inventory'; cfg=root/'config'; src.write_text('{}'); cfg.write_text('fruit only')
            digest='a'*64
            def test(path): return {'ordinal':0,'test_id':'fruit','identity':{'path':path,'ordinal':0,'sha256':digest},'stages':[{'ordinal':i} for i in range(2)]}
            inv={'files':[{'path':'a/same.yaml','sha256':digest,'tests':[test('a/same.yaml')]},{'path':'b/same.yaml','sha256':digest,'tests':[test('b/same.yaml')]}]}
            import json
            src.write_text(json.dumps(inv))
            def record(path,stage,status): return {'root_binding':d,'digest_binding':'v1','path':path,'ordinal':0,'stage_ordinal':stage,'sha256':digest,'status':status,'raw_output_ref':f'raw/{path}/{stage}'}
            out=batch(inv,[record('a/same.yaml',0,'observed'),record('a/same.yaml',1,'timed_out'),record('a/same.yaml',0,'not_called'),record('b/same.yaml',0,'failed'),record('b/same.yaml',1,'not_called')],root=d,digest_source='v1',source_path=str(src),config_path=str(cfg),output_dir='raw')
            self.assertEqual([s['status'] for s in out['tests'][0]['stages']],['duplicate','timed_out'])
            self.assertEqual([r['producer_status'] for r in out['tests'][0]['stages'][0]['records']],['observed','not_called'])
            self.assertEqual([s['status'] for s in out['tests'][1]['stages']],['failed','not_called'])
            self.assertEqual(out['tests'][1]['status'],'failed')
            self.assertEqual(out['tests'][1]['stages'][1]['records'][0]['producer_status'],'not_called')
            self.assertIn('raw_output_ref',out['tests'][0]['stages'][0]['records'][0]['original'])
            self.assertEqual(out['provenance']['config_source_sha256'],__import__('hashlib').sha256(cfg.read_bytes()).hexdigest())
    def test_malformed_inventory_and_wrong_digest(self):
        with tempfile.TemporaryDirectory() as d:
            src=Path(d)/'s'; cfg=Path(d)/'c'; src.write_text('x'); cfg.write_text('y')
            kw=dict(root=d,digest_source='v',source_path=str(src),config_path=str(cfg),output_dir='raw')
            with self.assertRaisesRegex(ValueError, 'files array required'):
                batch({},[],**kw)
            with self.assertRaisesRegex(ValueError, 'not valid JSON'):
                batch({'files': []},[],**kw)
            inv={'files':[{'path':'x','sha256':'b'*64,'tests':[{'ordinal':0,'stages':[{'ordinal':0}]}]}]}
            import json
            src.write_text(json.dumps(inv))
            r={'root_binding':d,'digest_binding':'v','path':'x','ordinal':0,'stage_ordinal':0,'sha256':'c'*64,'status':'observed'}
            out=batch(inv,[r],**kw)
            self.assertEqual(out['tests'][0]['stages'][0]['status'],'missing')
            self.assertIn('digest_mismatch_or_orphan',out['ingress']['records'][0]['reasons'])
            src.write_text('{"files":[]}')
            with self.assertRaisesRegex(ValueError, 'digest does not identify'):
                batch(inv,[],**kw)
    def test_inventory_provenance_source_mismatch_is_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); parsed=root/'parsed.json'; claimed=root/'claimed.json'; cfg=root/'config'
            inv={'files':[]}
            import json
            parsed.write_text(json.dumps(inv)); claimed.write_text(json.dumps({'files':[{'path':'other'}]})); cfg.write_text('fruit config')
            with self.assertRaisesRegex(ValueError, 'does not identify'):
                batch(inv,[],root=d,digest_source='v',source_path=str(claimed),config_path=str(cfg),output_dir='raw')
    def test_non_string_terminal_status_is_a_failure_not_an_exception(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); src=root/'inventory'; cfg=root/'config'
            digest='d'*64
            test={'ordinal':0,'test_id':'fruit','identity':{'path':'fruit.yaml','ordinal':0,'sha256':digest},'stages':[{'ordinal':0}]}
            inv={'files':[{'path':'fruit.yaml','sha256':digest,'tests':[test]}]}
            import json
            src.write_text(json.dumps(inv)); cfg.write_text('fruit config')
            record={'root_binding':d,'digest_binding':'v1','path':'fruit.yaml','ordinal':0,'stage_ordinal':0,
                    'sha256':digest,'status':[],'raw_output_ref':'raw/fruit'}
            out=batch(inv,[record],root=d,digest_source='v1',source_path=str(src),config_path=str(cfg),output_dir='raw')
            self.assertEqual(out['tests'][0]['stages'][0]['status'],'invalid_terminal_status')
            self.assertEqual(out['tests'][0]['failure_reasons'],[{'stage_ordinal':0,'reason':'invalid_terminal_status'}])
            self.assertEqual(out['tests'][0]['stages'][0]['records'][0]['original']['raw_output_ref'],'raw/fruit')
if __name__=='__main__': unittest.main()
