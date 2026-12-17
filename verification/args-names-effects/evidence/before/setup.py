from pathlib import Path
import re,hashlib,json
p=Path('/tmp/pair2299'); body=(p/'public-comment.md').read_text(); blocks=re.findall(r'```apache\n(.*?)```',body,re.S)
for name,block in zip(['duplicate','literal'],blocks):
 (p/(name+'.conf')).write_text(block)
 assert (p/(name+'.conf')).read_text()==block
(p/'public-block-hashes.json').write_text(json.dumps({n:hashlib.sha256((p/(n+'.conf')).read_bytes()).hexdigest() for n in ['duplicate','literal']},indent=2))
(p/'duplicate.tsv').write_text('exact\tPOST\t/basket?PeAcH=pear&PeAcH=plum&PeAcH=fig\tPeAcH=pear&PeAcH=plum\nnegative\tPOST\t/basket?Pear=peach\tFig=peach\nfresh-negative\tPOST\t/basket?Pear=peach\tFig=peach\n')
(p/'literal.tsv').write_text('exact\tPOST\t/basket?PEACH=pear&Peach=fig\tFig=plum\nreverse\tPOST\t/basket?Peach=fig&PEACH=pear\tFig=plum\nnegative\tPOST\t/basket?Fig=peach\tPear=peach\nfresh-negative\tPOST\t/basket?Fig=peach\tPear=peach\n')
rows=[('mixed','/basket?PeAcH=pear&PEACH=plum&peach=fig','peACH=pear&Peach=plum'),('reverse','/basket?peach=fig&PEACH=plum&PeAcH=pear','Peach=plum&peACH=pear'),('duplicates','/basket?PeAcH=pear&PeAcH=plum&PeAcH=fig','PeAcH=pear&PeAcH=plum'),('query','/basket?PEACH=pear&PeAcH=fig','Fig=plum'),('body','/basket?Fig=plum','PEACH=pear&PeAcH=fig'),('values-negative','/basket?Pear=peach','Fig=peach'),('fresh-negative','/basket?Fig=peach','Pear=peach')]
for fruit in ['peach','lychee']:
 for literal in [False,True]:
  name=fruit+('-literal' if literal else '-bare'); lines=['SecRuleEngine On','SecRequestBodyAccess On','SecAuditEngine Off']
  for k,(target,phase) in enumerate([('ARGS_NAMES',1),('ARGS_GET_NAMES',1),('ARGS_POST_NAMES',1),('ARGS_NAMES',2),('ARGS_GET_NAMES',2),('ARGS_POST_NAMES',2)]):
   rid=229200+k*10; sel=target+(':'+('PeAcH' if fruit=='peach' else 'LyChEe') if literal else '')
   lines += [f'SecAction "id:{rid},phase:1,pass,nolog,setvar:tx.h{k}=0,setvar:tx.o{k}=seed"',f'SecRule {sel} "@streq {fruit}" "id:{rid+1},phase:{phase},pass,log,t:none,t:lowercase,msg:fruit,logdata:\'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}\',setvar:tx.h{k}=+1,setvar:tx.o{k}=%{{TX.o{k}}}/%{{MATCHED_VAR_NAME}}"',f'SecRule TX:h{k} "@ge 0" "id:{rid+2},phase:3,pass,log,msg:fruit,logdata:\'%{{TX.h{k}}}|%{{TX.o{k}}}\'"']
  # Public processURI argument-order known answers.
  lines += ['SecRule REQUEST_METHOD "@streq POST" "id:229290,phase:1,pass,log,msg:method"','SecRule REQUEST_URI "@beginsWith /basket" "id:229291,phase:1,pass,log,msg:uri"']
  (p/(name+'.conf')).write_text('\n'.join(lines)+'\n')
  text=''.join(f'{n}\tPOST\t{u}\t{b}\n' for n,u,b in rows)
  if fruit=='lychee':
   for a,b in [('PeAcH','LyChEe'),('PEACH','LYCHEE'),('peach','lychee'),('peACH','lyCHEE'),('Peach','Lychee')]:text=text.replace(a,b)
  (p/(name+'.tsv')).write_text(text)
