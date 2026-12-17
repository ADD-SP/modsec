from pathlib import Path
import hashlib,json
p=Path(__file__).resolve().parent
original=json.loads((p/'physical-inputs-before.json').read_text())
restored=json.loads((p/'physical-inputs-restored.json').read_text())
assert [(x['path'],x['size'],x['sha256']) for x in original]==[(x['path'],x['size'],x['sha256']) for x in restored]
now=[]
for f in sorted((p/'fixtures').iterdir()):
 s=f.stat();now.append({'path':str(f),'sha256':hashlib.sha256(f.read_bytes()).hexdigest(),'size':s.st_size,'device':s.st_dev,'inode':s.st_ino})
assert now==restored
(p/'physical-inputs-after.json').write_text(json.dumps(now,indent=2)+'\n')
# Raw records retain path and error wording; compare normalization separately.
b=json.loads((p/'before/normalized.json').read_text())
a=json.loads((p/'after/normalized.json').read_text())
o=json.loads((p/'original-before/normalized.json').read_text())
assert b==o,'BEFORE replay differs from original measured normalized records'
assert b['native']==a['native'],'reference native normalized records changed'
changes=[]
for name in b['rust']:
 if b['rust'][name]!=a['rust'][name]:changes.append(name)
assert changes==['altered-single','public-single'],changes
assert not a['rust']['altered-single']['accepted'] and not a['rust']['public-single']['accepted']
residual=[n for n in a['native'] if a['native'][n]['accepted']!=a['rust'][n]['accepted']]
assert residual==['older-spaces'],residual
summary={'restored_bytes_match_original':True,'restored_physical_files_unchanged_between_repeat_before_and_after':True,'historical_physical_continuity':False,'before_replay_normalized_matches_original':True,'native_before_after_normalized_equal':True,'rust_changed_configurations':changes,'after_admission_residual':residual}
(p/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary))
