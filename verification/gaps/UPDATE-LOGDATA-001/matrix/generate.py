from pathlib import Path
root=Path(__file__).parent/'fixtures'
# All generated cases use the same public client and GET/POST/PUT/GET sequence.
readers='''SecRule &TX:captured "@eq 0" "id:42401,phase:1,pass,log,msg:'missing',logdata:'count=0'"
SecRule &TX:captured "@eq 1" "id:42402,phase:1,pass,log,msg:'present',logdata:'value=[%{TX:captured}]'"
SecRule TX:captured "@rx ^$" "id:42403,phase:1,pass,log,msg:'empty',logdata:'empty=pear'"
SecRule TX:captured "@streq first=%{REQUEST_METHOD}" "id:42404,phase:1,pass,log,msg:'first',logdata:'first=pear'"
SecRule TX:captured "@streq last=%{REQUEST_METHOD}" "id:42405,phase:1,pass,log,msg:'last',logdata:'last=pear'"
SecRule TX:captured "@streq declared=%{REQUEST_METHOD}" "id:42406,phase:1,pass,log,msg:'declared',logdata:'declared=pear'"
SecRule REQUEST_METHOD "@rx ^(GET|POST|PUT)$" "id:42407,phase:1,pass,log,msg:'adjacent',logdata:'adjacent=%{REQUEST_METHOD}',setvar:tx.adjacent=%{RULE:logdata}"
SecRule TX:adjacent "@streq adjacent=%{REQUEST_METHOD}" "id:42408,phase:1,pass,log,msg:'adjacent-reader',logdata:'read=%{TX:adjacent}'"
'''
def update(value, target=42400):
 return f'SecRuleUpdateActionById {target} "logdata:\'{value}=%{{REQUEST_METHOD}}\'"\n'
def emit(name, before=(), after=(), declared=False, match=True, target=True, missing=False):
 text='SecRuleEngine On\n'+''.join(update(x,42999 if missing else 42400) for x in before)
 if target:
  text+='SecRule REQUEST_METHOD "@rx '+('^(GET|POST)$' if match else '^PEAR$')+'" "id:42400,phase:1,pass,log,msg:\'fruit\''
  if declared: text+=",logdata:'declared=%{REQUEST_METHOD}'"
  text+=',setvar:tx.captured=%{RULE:logdata}"\n'
 text+=readers+''.join(update(x,42999 if missing else 42400) for x in after)
 (root/(name+'.conf')).write_text(text)
for declared in (False,True):
 prefix='declared' if declared else 'omitted'
 for name,before,after in [('none',[],[]),('pre-first',['first'],[]),('post-last',[],['last']),('pre-first-last',['first','last'],[]),('pre-last-first',['last','first'],[]),('post-first-last',[],['first','last']),('post-last-first',[],['last','first']),('split-first-last',['first'],['last']),('split-last-first',['last'],['first'])]:
  emit(prefix+'-'+name,before,after,declared)
emit('missing-update-target',['first'],['last'],missing=True)
emit('absent-target',['first'],['last'],target=False)
emit('unmatched-target',['first'],['last'],match=False)
# Positive controls prove each distinct value reader can actually fire.
for marker in ('first','last'):
 text=(root/'declared-split-first-last.conf').read_text()
 text=text.replace("logdata:'declared=%{REQUEST_METHOD}',setvar", "logdata:'"+marker+"=%{REQUEST_METHOD}',setvar")
 (root/('reader-positive-'+marker+'.conf')).write_text(text)
