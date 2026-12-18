#!/usr/bin/env python3
"""Temporary ordinary offline probe; reports raw process results, not compatibility scoring."""
import json, subprocess
from pathlib import Path
root=Path(__file__).resolve().parent
values=['fruit %{REQUEST_METHOD}%','fruit %{REQUEST_METHOD}%tail','%{REQUEST_METHOD}%{REQUEST_METHOD}','%{REQUEST_METHOD}%%','literal 10%','literal','',r'fruit \%{REQUEST_METHOD}',r'fruit \\%{REQUEST_METHOD}',r'\%{REQUEST_METHOD}','%{TX.absent}%','%{REQUEST_METHOD}% tail',r'fruit \%{NOT_A_VARIABLE}']
rows=[]
for i,v in enumerate(values):
 p=root/f'{i}.rules'
 p.write_text('SecRuleEngine On\nSecRule REQUEST_METHOD "@streq POST" "id:6501,phase:1,pass,log,msg:\''+v+'\',logdata:\''+v+'\',tag:\''+v+'\'"\n')
 row={'value':v,'rules':p.read_text()}
 for label,cmd in [('native',[str(root/'native')]),('rust',['target/debug/ordinary-labels-rust'])]:
  r=subprocess.run(cmd+['--named-pair-kat',str(p)],capture_output=True)
  row[label]={'code':r.returncode,'stdout':r.stdout.hex(),'stderr':r.stderr.hex()}
 rows.append(row)
(root/'after.json').write_text(json.dumps(rows,indent=2)+'\n')
