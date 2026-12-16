"""Known-input checks for the ephemeral comparison script (no engine invocation)."""
from pathlib import Path
from tempfile import TemporaryDirectory
import shutil, subprocess
p=Path(__file__).resolve().parent
for label,old,new in [('message','message=972720 msg=66727569742d7031','message=972720 msg=66727569742d7032'),('tx','tx=p1 present=1 value=746578742f70656172','tx=p1 present=1 value=746578742f706c756d')]:
    with TemporaryDirectory(prefix='t1727-comparator-') as tmp:
        q=Path(tmp);(q/'t1727-native').mkdir()
        for f in ['compare.py','before.stdout','after.stdout']:shutil.copyfile(p/f,q/f)
        for f in ['native.stdout','inputs.tsv']:shutil.copyfile(p/'t1727-native'/f,q/'t1727-native'/f)
        text=(q/'after.stdout').read_text(); assert old in text
        (q/'after.stdout').write_text(text.replace(old,new,1))
        r=subprocess.run(['python3',str(q/'compare.py')],capture_output=True,text=True)
        assert r.returncode!=0,(label,'failed to reject mutation')
        print(label,'known changed fruit record correctly rejected; exit',r.returncode)
print('2/2 comparator negative controls passed; original positive and pre-edit controls are in comparison.stdout.')
