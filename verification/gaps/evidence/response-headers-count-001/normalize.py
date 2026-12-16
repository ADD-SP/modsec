from pathlib import Path
def read(f):
 rows=[];case=None
 for line in Path(f).read_text().splitlines():
  if line.startswith('CASE '):case=line[5:];rows.append((case,'CASE'))
  elif line.startswith('MESSAGE '):rows.append((case,line))
  elif line.startswith('ENTRY ') and not line.startswith('ENTRY direct '):rows.append((case,line))
 return rows
n=read('native.raw');pre=read('pre.raw');post=read('post.raw')
Path('normalized-native.txt').write_text('\n'.join(map(str,n))+'\n')
Path('normalized-pre.txt').write_text('\n'.join(map(str,pre))+'\n')
Path('normalized-post.txt').write_text('\n'.join(map(str,post))+'\n')
print('NATIVE_VS_PRE_ENTRIES_AND_ORDERED_RULE_LABELS',n==pre)
print('NATIVE_VS_POST_ENTRIES_AND_ORDERED_RULE_LABELS',n==post)
print('PRE_VS_POST_ENTRIES_AND_ORDERED_RULE_LABELS',pre==post)
def labels(rows):return [r for r in rows if r[1].startswith('MESSAGE ')]
def entries(rows):
 from collections import Counter
 return Counter(r for r in rows if r[1].startswith('ENTRY '))
assert labels(n)==labels(pre)==labels(post)
assert entries(n)==entries(pre)==entries(post)
print('ORDERED_RULE_LABELS_EQUAL PASS')
print('HEADER_OCTETS_AND_MULTIPLICITIES_EQUAL PASS')
print('STRICT_HEADER_ORDER_DIFF pre-existing native groups duplicate keys; Rust insertion order')
expected={'absent':'None','empty':'Some(0)','single':'Some(1)','multi':'Some(3)','keyed':'Some(3)','fresh':'None'}
case=None
for line in Path('post.raw').read_text().splitlines():
 if line.startswith('CASE '):case=line[5:]
 if line.startswith('HOST ') and not line.startswith('HOST direct'):
  want='None' if line.startswith('HOST new') else expected[case]
  assert line.endswith('typed='+want),(case,line,want)
print('POST_TYPED_OPTIONAL_COUNTS_ALL_ORDERED_STAGES PASS')
print('PHASE_LABEL_COUNT',sum('MESSAGE ' in r[1] for r in post))
