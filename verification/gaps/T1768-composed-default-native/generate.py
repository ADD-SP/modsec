from pathlib import Path
import json
root=Path(__file__).resolve().parent
base='SecRuleEngine On\nSecAuditEngine Off\n'
def default(*ts):
 return 'SecDefaultAction "phase:1,pass,log,'+','.join('t:'+t for t in ts)+'"\n'
def rules(pos,vals,reset=False):
 out=''
 for n,v in enumerate(vals):
  label=pos+'-'+str(n)+'-'+v.strip()
  out+=f'SecRule REQUEST_METHOD "@streq {v}" "id:{1000+100*posids[pos]+n},phase:1,pass,log,'+('t:none,' if reset else '')+f"msg:'{label}',logdata:'%{{MATCHED_VAR}}'"+'"\n'
 return out
posids={'early':1,'middle':2,'late':3,'reset':4}
cases={}
def case(name,parts,methods):
 d=root/'fixtures'/name; d.mkdir(parents=True,exist_ok=True)
 paths=[]
 for i,p in enumerate(parts):
  f=d/f'{i:02}.conf'; f.write_text(p); paths.append(str(f.relative_to(root)))
 cases[name]={'paths':paths,'methods':methods}
vals=['Apple','apple','APPLE']
for name,first,second in [('lower-upper','lowercase','uppercase'),('upper-lower','uppercase','lowercase')]:
 # earliest rules predate both defaults; middle rules predate second.
 parts=[base+rules('early',vals),default(first)+rules('middle',vals),default(second)+rules('late',vals)+rules('reset',vals,True)]
 case(name+'-split',parts,['Apple','Pear','Apple'])
 case(name+'-joined-duplicate',[''.join(parts)],['Apple'])
 # Valid one-declaration control establishes transformation order independently.
 case(name+'-one-default',[base+default(first,second)+rules('late',vals)+rules('reset',vals,True)],['Apple','Pear','Apple'])
 # First default is in prologue, not loaded beside rules.
 case(name+'-prologue',[base+default(first),rules('early',vals),default(second)+rules('late',vals)],['Apple','Pear','Apple'])
hv=['fig','666967','363636393637']
case('hex-single',[base+rules('early',hv),default('hexEncode')+rules('middle',hv),rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('hex-double-split',[base+rules('early',hv),default('hexEncode')+rules('middle',hv),default('hexEncode')+rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('hex-double-one-default',[base+default('hexEncode','hexEncode')+rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('hex-double-joined-duplicate',[base+default('hexEncode')+rules('early',hv)+default('hexEncode')+rules('late',hv)],['fig'])
case('default-none-after-hex',[base+default('hexEncode')+rules('early',hv),default('none')+rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('default-none-then-upper',[base+default('lowercase')+rules('early',vals),default('none','uppercase')+rules('late',vals)+rules('reset',vals,True)],['Apple','Pear','Apple'])
case('trim-lower-split',[base+rules('early',vals),default('trim')+rules('middle',vals),default('lowercase')+rules('late',vals)+rules('reset',vals,True)],[' Apple ','Pear',' Apple '])
case('invalid-transform',[base,default('fruitColourMissing')+rules('late',vals)],['Apple'])
(root/'manifest.json').write_text(json.dumps(cases,indent=2)+'\n')
case('hex-double-prologue',[base+default('hexEncode'),rules('early',hv),default('hexEncode')+rules('middle',hv),rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('hex-then-empty-default',[base+default('hexEncode')+rules('early',hv),'SecDefaultAction "phase:1,pass,log"\n'+rules('late',hv)+rules('reset',hv,True)],['fig','pear','fig'])
case('local-reset-then-lower',[base+default('uppercase')+rules('early',vals),default('uppercase')+rules('late',vals)+rules('reset',vals,True).replace('t:none,','t:none,t:lowercase,')],['Apple','Pear','Apple'])
(root/'manifest.json').write_text(json.dumps(cases,indent=2)+'\n')
