from pathlib import Path
p=Path(__file__).parent
ops=[op+' '+arg for op in ['@beginsWith','@endsWith','@containsWord','@strmatch','@within'] for arg in ['0','1','2','10','02','9']]
ops += ['@within 210','@within 01210']
ops += ['!'+op+' 1' for op in ['@beginsWith','@endsWith','@containsWord','@strmatch','@within']]
families=['ARGS','ARGS_GET','ARGS_POST','ARGS_NAMES','ARGS_GET_NAMES','ARGS_POST_NAMES']
rows=['file\tid\tselector\toperator\tphase']
for file,fams,phase,base in [('args-get.conf',families,1,1579000),('args-post.conf',families,2,1581000),('response.conf',['RESPONSE_HEADERS','RESPONSE_HEADERS_NAMES'],3,1583000)]:
    lines=['SecRuleEngine On','SecRequestBodyAccess On']
    for fam in fams:
        for key in ['',':fruit',':empty',':absent']:
            sel='&'+fam+key
            for op in ops:
                rid=base; base+=1
                lines.append(f'SecRule {sel} "{op}" "id:{rid},phase:{phase},pass,log,msg:\'pear\',logdata:\'plum\'"')
                rows.append(f'{file}\t{rid}\t{sel}\t{op}\t{phase}')
    (p/file).write_text('\n'.join(lines)+'\n')
(p/'rules.tsv').write_text('\n'.join(rows)+'\n')
cases=[('zero','/fruit','',''),('single','/fruit?fruit=apple','fruit=apple','fruit=apple'),('repeat','/fruit?fruit=apple&fruit=pear','fruit=apple&fruit=pear','fruit=apple&fruit=pear'),('ten','/fruit?'+'&'.join(['fruit=apple']*10),'&'.join(['fruit=apple']*10),'&'.join(['fruit=apple']*10)),('empty-value','/fruit?empty=','empty=','empty='),('other-name','/fruit?plum=lime','plum=lime','plum=lime'),('present-empty','/fruit?','',''),('fresh','/fruit','','')]
(p/'transactions.tsv').write_text('case\tget_uri\tpost_body\tresponse_fields\n'+'\n'.join('\t'.join(x) for x in cases)+'\n')
# Companion configs expose actual decimal candidate bytes through public logdata.
for mode,src in [('get','args-get.conf'),('post','args-post.conf'),('response','response.conf')]:
    source=(p/src).read_text().splitlines(); out=source[:2]
    for line in source[2:]:
        if any('"@strmatch '+n+'"' in line for n in ['0','1','2']):
            out.append(line.replace("logdata:'plum'", "logdata:'%{MATCHED_VAR}'"))
    (p/('decimal-'+mode+'.conf')).write_text('\n'.join(out)+'\n')
