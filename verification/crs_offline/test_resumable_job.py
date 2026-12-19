import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import resumable_job

class ResumeJobTest(unittest.TestCase):
    def fixture(self, root):
        plan=root/'plan.json'; plan.write_text(json.dumps([{'source_path':'x.yaml','ordinal':0},{'source_path':'x.yaml','ordinal':1}]))
        tool=root/'tool'; tool.write_text('tool')
        return plan,tool

    def fake(self, root, calls):
        def run(argv, **kwargs):
            calls.append(argv)
            shard=json.loads(Path(argv[argv.index('--selection')+1]).read_text())
            output=Path(argv[argv.index('--output')+1])
            output.write_text(json.dumps({'status':'complete','rows':[dict(x,status='complete') for x in shard]}))
            class P: returncode=0; stdout=''; stderr=''
            return P()
        return run

    def test_resume_and_stale_fingerprint(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root); calls=[]
            with patch.object(resumable_job.subprocess,'run',self.fake(root,calls)):
                first=resumable_job.run_job(plan=plan,state_dir=root/'state',revision='abc',batch_size=1,command=['fake'],fingerprint_paths=[tool])
                second=resumable_job.run_job(plan=plan,state_dir=root/'state',revision='abc',batch_size=1,command=['fake'],fingerprint_paths=[tool])
            self.assertEqual(first['completed'],2); self.assertEqual(second['status'],'complete'); self.assertEqual(len(calls),2)
            tool.write_text('changed')
            with self.assertRaisesRegex(ValueError,'stale checkpoint'):
                resumable_job.run_job(plan=plan,state_dir=root/'state',revision='abc',batch_size=1,command=['fake'],fingerprint_paths=[tool])

    def test_no_progress_stops(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root)
            with patch.object(resumable_job.subprocess,'run',side_effect=OSError('offline')) as run:
                with self.assertRaisesRegex(RuntimeError,'infrastructure'):
                    resumable_job.run_job(plan=plan,state_dir=root/'s',revision='abc',batch_size=2,command=['bad'],fingerprint_paths=[tool])
                self.assertEqual(run.call_count,1)

if __name__=='__main__': unittest.main()
