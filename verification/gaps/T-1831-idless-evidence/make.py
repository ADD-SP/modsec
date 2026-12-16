from pathlib import Path
p=Path('/tmp/idless'); (p/'configs').mkdir(exist_ok=True)
(p/'inputs.tsv').write_text('GET\t/peach\tpeach\nPOST\t/melon\tmelon\nGET\t/peach\tpeach\nPOST\t/melon\tmelon\n')
(p/'configs/00-published-minimal.conf').write_text("""SecRuleEngine On
SecAction "phase:1,pass,msg:'apricot-idless'"
SecDefaultAction "phase:1,pass,nolog"
""")
base='SecRuleEngine On\nSecAuditEngine Off\n'
for phase in (1,2):
 for log in ('log','nolog'):
  s=base+f"""SecRule REQUEST_URI "@streq /peach" "id:864291,phase:1,pass,log,msg:'peach-prior',setvar:TX.start=plum"
SecAction "phase:{phase},pass,msg:'apricot-early',setvar:TX.first=fig,setvar:TX.copy=%{{TX.first}},setvar:TX.first=lime"
SecAction "phase:{phase},pass,log,msg:'apricot-explicit',logdata:'copy=%{{TX.copy}};first=%{{TX.first}}'"
SecAction "phase:{phase},pass,nolog,msg:'apricot-silent',setvar:TX.silent=pear"
SecAction "phase:{3-phase},pass,msg:'papaya-other'"
SecDefaultAction "phase:{phase},pass,{log}"
SecDefaultAction "phase:{3-phase},pass,{'nolog' if log=='log' else 'log'}"
SecAction "id:864211,phase:{phase},pass,msg:'apricot-later'"
SecRule TX:copy "@streq fig" "id:864212,phase:{phase},pass,log,msg:'fig-copy',logdata:'copy=%{{TX.copy}};first=%{{TX.first}};silent=%{{TX.silent}}'"
SecRule TX:start "@streq plum" "id:864215,phase:3,pass,log,msg:'plum-isolated'"
SecAction "phase:5,pass,log,msg:'mango-five',logdata:'copy=%{{TX.copy}};first=%{{TX.first}}'"
"""
  (p/f'configs/10-new-{log}-p{phase}.conf').write_text(s)
for name,action in [('20-absent',''),('21-zero','id:0,'),('22-missing-operand','id,'),('23-empty-operand','id:,'),('24-bad-operand','id:apple,')]:
 (p/f'configs/{name}.conf').write_text(base+f'SecAction "{action}phase:1,pass,log,msg:\'apple\'"\n')
for name,action in [('30-rule-absent',''),('31-rule-zero','id:0,'),('32-rule-missing','id,'),('33-rule-empty','id:,'),('34-rule-bad','id:apple,')]:
 (p/f'configs/{name}.conf').write_text(base+f'SecRule REQUEST_METHOD "@streq GET" "{action}phase:1,pass,log,msg:\'apple\'"\n')
