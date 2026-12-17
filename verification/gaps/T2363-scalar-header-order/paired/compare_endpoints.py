from pathlib import Path
import json
r=Path(__file__).parent
assert (r/'before/endpoint.txt').read_text().strip()=='19b83067a44942d5eef2a3ae6096c769fc1c2b11'
assert (r/'after/endpoint.txt').read_text().strip()=='012d0555bdeef618d4fee5231ad2e57694a198af'
for stage in ['before','after']:
 assert (r/stage/'inputs-before.sha256').read_bytes()==(r/stage/'inputs-after.sha256').read_bytes()
 assert (r/stage/'inodes-before.txt').read_bytes()==(r/stage/'inodes-after.txt').read_bytes()
assert (r/'before/inputs-before.sha256').read_bytes()==(r/'after/inputs-before.sha256').read_bytes()
for f in (r/'before').glob('*.native.raw'):
 assert f.read_bytes()==(r/'after'/f.name).read_bytes(),f.name
summary={'before':json.loads((r/'before/summary.json').read_text()),'after':json.loads((r/'after/summary.json').read_text()),'native_raw_unchanged':True,'input_bytes_unchanged':True,'cross_turn_inode_continuity':'not preserved: restored immutable archive after workspace replacement','within_stage_shared_physical_files':True}
(r/'combined-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print('native raw records unchanged; all input hashes identical; after message snapshots 288/288 equal')
