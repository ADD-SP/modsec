from pathlib import Path
p=Path(__file__).parent/'fixtures'
# Exact four lines quoted publicly in #7779846089, not fetched archived files.
original='''SecRuleEngine On
SecDefaultAction "phase:2,pass,log,tag:'cranberry'"
SecRule REQUEST_URI "@streq /quince" "id:196804,phase:2,pass,log,chain,msg:'mulberry',logdata:'lychee',severity:NOTICE,tag:'satsuma'"
SecRule REQUEST_METHOD "@streq PUT" "t:none"
'''
(p/'public-chain-min.conf').write_text(original)
def make(name,n=2,defaults=['cranberry'],local=[['satsuma'],[]],late=False,phase=2,third=False):
 d='SecDefaultAction "phase:%d,pass,log%s"'%(phase,''.join(",tag:'%s'"%x for x in defaults))
 lines=['SecRuleEngine On']
 if defaults and not late:lines+=[d]
 fields=[('REQUEST_URI','/quince'),('REQUEST_METHOD','PUT'),('REQUEST_HEADERS:X-Fruit','KumQuat')]
 for i in range(n):
  var,val=fields[i];a=(f"id:196804,phase:{phase},pass,log,msg:'mulberry',logdata:'lychee',severity:NOTICE" if i==0 else 't:none')
  if i<n-1:a+=',chain'
  a+=''.join(",tag:'%s'"%x for x in (local[i] if i<len(local) else []))
  lines += [f'SecRule {var} "@streq {val}" "{a}"']
 if defaults and late:lines+=[d]
 # Matched standalone control distinguishes default application and fresh state.
 lines+=[f'SecRule REQUEST_URI "@streq /quince" "id:196805,phase:{phase},pass,log,msg:\'apple\',tag:\'pear\'"']
 (p/(name+'.conf')).write_text('\n'.join(lines)+'\n')
make('two-default')
make('two-default-late',late=True)
make('three-default',n=3)
make('three-all-local',n=3,local=[['satsuma'],['plum'],['fig']])
make('two-all-local',local=[['satsuma'],['plum']])
make('two-repeat-default',defaults=['cranberry','cranberry','guava'],local=[['satsuma','satsuma'],['plum','plum']])
make('three-multiple-default',n=3,defaults=['cranberry','guava'],local=[['satsuma'],['plum'],['fig']])
make('three-multiple-late',n=3,defaults=['cranberry','guava'],local=[['satsuma'],['plum'],['fig']],late=True)
make('two-child-only',local=[[],['plum']])
make('three-middle-only',n=3,local=[[],['plum'],[]])
make('three-last-only',n=3,local=[[],[],['fig']])
make('two-no-default',defaults=[],local=[['satsuma'],['plum']])
make('three-no-default',n=3,defaults=[],local=[['satsuma'],['plum'],['fig']])
make('standalone-default',n=1)
make('standalone-repeat-default',n=1,defaults=['cranberry','cranberry','guava'],local=[['satsuma','satsuma']])
make('phase-one-three',n=3,phase=1,local=[['satsuma'],['plum'],['fig']])
