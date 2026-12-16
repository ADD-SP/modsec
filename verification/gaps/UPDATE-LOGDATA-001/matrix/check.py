from pathlib import Path
import re
root=Path(__file__).parent
checks=0
for file in sorted((root/'raw').glob('*.stdout')):
 name=file.stem
 text=file.read_text()
 assert 'error=""' in text,name
 blocks=re.split(r'transaction method=',text)[1:]
 assert len(blocks)==4,name
 for block,method in zip(blocks,['GET','POST','PUT','GET']):
  assert block.startswith(method+' connection=1 uri=1 headers=1 '),name
  messages={int(i):(m,d) for i,m,d in re.findall(r'id=(\d+) message="([^"]*)" data="([^"]*)"',block)}
  if name in ('omitted','rules'):
   if method=='GET':
    assert messages[42390][1]==('second=GET' if name=='omitted' else 'declared=GET')
    assert (42391 in messages)==(name=='rules')
   else: assert messages=={}
   checks+=1
   continue
  # Every matrix fixture has the same adjacent declaration/readback control.
  assert messages[42407][1]=='adjacent='+method
  assert messages[42408][1]=='read=adjacent='+method
  hit=method!='PUT' and name not in ('absent-target','unmatched-target')
  if not hit:
   assert set(messages)=={42401,42407,42408},(name,method,messages)
  else:
   if name.startswith('declared-'):
    event=captured='declared='+method; marker=42406
   elif name.startswith('reader-positive-'):
    value=name.removeprefix('reader-positive-')
    event=captured=value+'='+method; marker={'first':42404,'last':42405}[value]
   else:
    captured='';marker=42403
    event='' if name in ('omitted-none','missing-update-target') else name.split('-')[-1]+'='+method
   assert messages[42400][1]==event,(name,method,messages)
   assert messages[42402][1]=='value=['+captured+']',(name,method,messages)
   assert set(messages)=={42400,42402,marker,42407,42408},(name,method,messages)
  checks+=1
print(f'PASS {checks} transaction outcome assertions across 25 fixtures')
