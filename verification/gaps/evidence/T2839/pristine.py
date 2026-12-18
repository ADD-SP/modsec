import tarfile,hashlib,json
from pathlib import Path
archive=Path('/opt/modsecurity-v3.0.17.tar.gz')
h=hashlib.sha256(archive.read_bytes()).hexdigest(); assert h=='f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
count=0;diff=[]
with tarfile.open(archive) as t:
 for m in t:
  parts=Path(m.name).parts
  if not m.isfile() or len(parts)<2 or parts[1] not in ['src','headers']:continue
  p=Path('/opt/modsecurity-3.0.17').joinpath(*parts[1:])
  if p.read_bytes()!=t.extractfile(m).read():diff.append(str(p))
  count+=1
print(json.dumps(dict(archive_sha256=h,compared_files=count,differences=diff),indent=2)); assert not diff
