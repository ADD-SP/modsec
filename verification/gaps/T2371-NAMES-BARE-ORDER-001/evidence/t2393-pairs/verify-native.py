from pathlib import Path
import tarfile,hashlib,json
root=Path('/opt/modsecurity-3.0.17'); n=0; differences=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as archive:
 for member in archive:
  if member.isfile() and Path(member.name).suffix in {'.c','.cc','.cpp','.h','.hpp'}:
   rel=Path(*Path(member.name).parts[1:]); disk=root/rel
   n+=1
   if not disk.is_file() or disk.read_bytes()!=archive.extractfile(member).read(): differences.append(str(rel))
result={'compared_source_headers':n,'differences':differences}
print(json.dumps(result,indent=2))
assert n>0 and not differences
