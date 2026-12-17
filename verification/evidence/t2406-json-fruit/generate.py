from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
(p/'fixtures').mkdir(exist_ok=True)
(p/'raw').mkdir(exist_ok=True)
rows=[('apple','AZ','apple-request','apple-response'),('pear','ACEZ','pear "ripe" \\ branch','pear \\ basket "green"'),('plum','ACEZ','',''),('lime','ACEZ',None,None),('mango','AZ','mango-hidden-request','mango-hidden-response'),('kiwi','ACEZ','kiwi-request','kiwi-response')]
lines=[]
for ident,parts,req,res in rows:
 names=[]
 for label,body in [('request',req),('response',res)]:
  name=f'{ident}.{label}.txt' if body is not None else '-'; names.append(name)
  if body is not None:(p/'fixtures'/name).write_text(body)
 lines.append('\t'.join([ident,parts,*names]))
(p/'fixtures/cases.tsv').write_text('\n'.join(lines)+'\n')
for parts in ['AZ','ACEZ']:
 (p/f'fixtures/{parts}.conf').write_text(f'SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLogFormat JSON\nSecAuditLogParts {parts}\nSecAuditLog {p}/raw/native-{parts}.audit\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n')
(p/'fixtures.sha256').write_text(''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.relative_to(p)}\n' for f in sorted((p/'fixtures').iterdir())))
