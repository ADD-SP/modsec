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
            output=Path(argv[argv.index('--output')+1]); output.mkdir(parents=True)
            (output/'batch-report.json').write_text(json.dumps({'status':'complete','rows':[dict(x,status='observed') for x in shard]}))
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

    def test_command_and_executable_identity_are_fingerprinted(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root); exe=root/'worker'; exe.write_text('v1')
            kwargs=dict(plan=plan,state_dir=root/'state',revision='abc',batch_size=1,
                        fingerprint_paths=[tool])
            with patch.object(resumable_job.subprocess,'run',self.fake(root,[])):
                resumable_job.run_job(**kwargs,command=[str(exe),'--mode','one'])
                for command in ([str(exe),'--mode','two'], [str(exe),'--mode','one']):
                    if command[-1] == 'one': exe.write_text('v2')
                    with self.assertRaisesRegex(ValueError,'stale checkpoint'):
                        resumable_job.run_job(**kwargs,command=command)

    def test_path_resolved_executable_drift_is_stale(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root); bindir=root/'bin'; bindir.mkdir()
            executable=bindir/'worker'; executable.write_text('#!/bin/sh\\nexit 0\\n'); executable.chmod(0o755)
            kwargs=dict(plan=plan,state_dir=root/'state',revision='abc',batch_size=1,
                        fingerprint_paths=[tool],command=['worker'])
            with patch.dict('os.environ',{'PATH':str(bindir)}), patch.object(resumable_job.subprocess,'run',self.fake(root,[])):
                resumable_job.run_job(**kwargs)
                executable.write_text('#!/bin/sh\\nexit 1\\n'); executable.chmod(0o755)
                with self.assertRaisesRegex(ValueError,'stale checkpoint'):
                    resumable_job.run_job(**kwargs)

    def test_invalid_later_row_does_not_commit_earlier_row(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root); calls=[]
            def missing_later(argv, **kwargs):
                calls.append(argv)
                shard=json.loads(Path(argv[argv.index('--selection')+1]).read_text())
                output=Path(argv[argv.index('--output')+1]); output.mkdir(parents=True)
                (output/'batch-report.json').write_text(json.dumps({'status':'complete','rows':[dict(shard[0],status='observed')]}))
                class P: returncode=0; stdout=''; stderr=''
                return P()
            state=root/'state'
            with patch.object(resumable_job.subprocess,'run',missing_later):
                partial=resumable_job.run_job(plan=plan,state_dir=state,revision='abc',batch_size=2,command=['fake'],fingerprint_paths=[tool])
            self.assertEqual(partial['completed'],0)
            def complete(argv, **kwargs):
                calls.append(argv)
                shard=json.loads(Path(argv[argv.index('--selection')+1]).read_text())
                output=Path(argv[argv.index('--output')+1]); output.mkdir(parents=True)
                (output/'batch-report.json').write_text(json.dumps({'status':'complete','rows':[dict(x,status='observed') for x in shard]}))
                class P: returncode=0; stdout=''; stderr=''
                return P()
            with patch.object(resumable_job.subprocess,'run',complete):
                result=resumable_job.run_job(plan=plan,state_dir=state,revision='abc',batch_size=2,command=['fake'],fingerprint_paths=[tool])
            self.assertEqual(result['completed'],2)
            self.assertEqual(len(json.loads(Path(calls[1][calls[1].index('--selection')+1]).read_text())),2)

    def test_no_progress_stops(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td); plan,tool=self.fixture(root)
            with patch.object(resumable_job.subprocess,'run',side_effect=OSError('offline')) as run:
                with self.assertRaisesRegex(RuntimeError,'infrastructure'):
                    resumable_job.run_job(plan=plan,state_dir=root/'s',revision='abc',batch_size=2,command=['bad'],fingerprint_paths=[tool])
                self.assertEqual(run.call_count,1)

if __name__=='__main__': unittest.main()
