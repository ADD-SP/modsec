from pathlib import Path
p=Path(__file__).parent
# Literal candidates transcribed solely from retained projection outcomes.
candidates=[('raw','Pear'),('once','50656172'),('twice','3530363536313732'),('lower_once','70656172'),('lower_twice','3730363536313732')]
names=['bare','once','twice','default_only','default_lower_explicit_hex','default_hex_explicit_hex','default_hex_reset_hex','default_hex_hex_reset','default_hex_hex_reset_hex','default_hex_reset','default_phase2_hex_explicit_hex','default_declared_after']
for n,name in enumerate(names):
 original=(p/(name+'.conf')).read_text().splitlines()
 rule=next(x for x in original if x.startswith('SecRule '))
 rules=[]
 for j,(label,value) in enumerate(candidates):
  text=rule.replace('@rx ^.*$', '@streq '+value)
  oldid=text.split('id:')[1].split(',')[0]
  text=text.replace('id:'+oldid+',','id:'+str(7200+n*10+j)+',').replace("msg:'"+name+"'", "msg:'"+name+'_'+label+"'")
  rules.append(text)
 index=original.index(rule)
 original[index:index+1]=rules
 (p/(name+'.streq.conf')).write_text('\n'.join(original)+'\n')
