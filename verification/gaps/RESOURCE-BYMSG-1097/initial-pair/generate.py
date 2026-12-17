from pathlib import Path
p=Path('/tmp/t2302-pairs'); (p/'fixtures').mkdir(exist_ok=True)
for name,phase,target,selector,quote in [('base',1,None,'fruit-label',True),('quoted',1,'RESOURCE:pulp','fruit-label',True),('bare',1,'RESOURCE:pulp','fruit-label',False),('case-miss',1,'RESOURCE:pulp','Fruit-label',True),('missing-label',1,'RESOURCE:missing','fruit-label',True),('phase2',2,'RESOURCE:pulp','fruit-label',True)]:
 s='''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Basket "@rx .+" "id:93101,phase:1,pass,nolog,initcol:resource=%{REQUEST_HEADERS:X-Basket}"
SecRule REQUEST_HEADERS:X-Seed "@rx .+" "id:93102,phase:1,pass,nolog,setvar:RESOURCE.pulp=%{REQUEST_HEADERS:X-Seed}"
SecAction "id:93103,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=none,setvar:TX.name=none"
'''
 s+=f'''SecRule REQUEST_HEADERS:X-Fruit "@streq pear" "id:93104,phase:{phase},pass,log,msg:'fruit-label',logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}',setvar:TX.hits=+1,setvar:TX.saved=%{{MATCHED_VAR}},setvar:TX.name=%{{MATCHED_VAR_NAME}}"
SecAction "id:93105,phase:{phase},pass,log,msg:'later-fruit',logdata:'%{{TX.hits}}|%{{TX.name}}|%{{TX.saved}}'"
SecRule REQUEST_METHOD "@streq POST" "id:93106,phase:1,pass,log,msg:'method-post'"
SecRule REQUEST_URI "@streq /orchard" "id:93107,phase:1,pass,log,msg:'uri-orchard'"
'''
 if target: s+=f'SecRuleUpdateTargetByMsg \'{selector}\' '+('"'+target+'"' if quote else target)+'\n'
 (p/'fixtures'/f'{name}.conf').write_text(s)
# '-' means absent; unique key fruit names avoid previous write influence, final row intentionally reuses pear-basket.
(p/'fixtures'/'inputs.tsv').write_text('original-only\tPOST\tpear\tfig\tquince-basket\naddition-only\tGET\tfig\tpear\tpear-basket\nboth\tGET\tpear\tpear\tplum-basket\nneither\tGET\tfig\tfig\tfig-basket\nmissing-member\tGET\t-\t-\tmedlar-basket\nunbound-write\tPOST\tfig\tpear\t-\nunbound-read\tGET\t-\t-\t-\nselected-read\tGET\t-\t-\tpear-basket\n')

(p/"fixtures"/"altered-label.conf").write_text((p/"fixtures"/"quoted.conf").read_text().replace("pulp","peel"))
