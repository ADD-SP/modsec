from pathlib import Path
p=Path(__file__).parent
core='''SecRule REQUEST_HEADERS:X-Textile "@noMatch linen" "id:815391,phase:1,pass,log,msg:'negative textile',setvar:TX.label=rejected"
SecRule REQUEST_HEADERS:X-Textile "!@noMatch linen" "id:815392,phase:1,pass,log,msg:'positive textile',setvar:TX.label=accepted"
SecRule TX:label "@streq accepted" "id:815393,phase:2,pass,log,msg:'accepted readback'"
SecRule TX:label "@streq rejected" "id:815394,phase:2,pass,log,msg:'rejected readback'"
'''
config='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
(p/'four.conf').write_text(config+core)
(p/'adjacent.conf').write_text(config+'''SecRule REQUEST_METHOD "@streq GET" "id:815390,phase:1,pass,log,msg:'method control'"
'''+core+'''SecRule REQUEST_URI "@streq /textile-check" "id:815395,phase:1,pass,log,msg:'uri control'"
''')
cases=[('literal-single',['@noMatch linen']),('literal-plus-satin',['@noMatch linen','satin']),('ordinary-linen',['linen']),('ordinary-pair',['linen','satin']),('present-empty',['']),('missing',[]),('fresh-velvet',['velvet']),('fresh-missing',[])]
(p/'inputs.tsv').write_text(''.join(n+'\t'+(','.join(v.encode().hex() for v in vs) if vs else '-')+'\n' for n,vs in cases))
