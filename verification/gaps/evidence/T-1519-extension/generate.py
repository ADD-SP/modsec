from pathlib import Path
import json
root=Path(__file__).resolve().parent
labels={'mixed1':'AbC7','mixed2':'Z9x2','digits1':'17','digits2':'204','cjk1':'梨','cjk2':'桃','cyrillic1':'манго','cyrillic2':'банан','symbol1':'🍐','symbol2':'🍒','combined1':'A🍐','combined2':'桃🍒'}
(root/'labels.json').write_text(json.dumps(labels,ensure_ascii=False,indent=2)+'\n')
(root/'fixtures').mkdir(exist_ok=True)
for key,label in labels.items():
 for ending,nl in [('lf','\n'),('crlf','\r\n')]:
  prefix='SecRuleEngine On'+nl+'SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:\''+label
  for kind,config in [('eof',prefix+'"'),('newline',prefix+'"'+nl),('valid',prefix+'\'"')]:
   (root/'fixtures'/f'{key}-{ending}-{kind}.conf').write_bytes(config.encode('utf-8'))
