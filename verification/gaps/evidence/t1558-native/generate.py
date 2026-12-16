from pathlib import Path
p=Path(__file__).parent
ops=['@streq 0','@streq 1','@streq 2','@streq 10','@streq 02','@contains 0','@contains 1','@contains 2','@contains 10','@contains 9','!@streq 2','!@contains 1']
families=['ARGS','ARGS_GET','ARGS_POST','ARGS_NAMES','ARGS_GET_NAMES','ARGS_POST_NAMES']
rows=['file\tid\tselector\toperator\tphase']
for file,fams,phase,base in [('args-get.conf',families,1,1558000),('args-post.conf',families,2,1559000),('response.conf',['RESPONSE_HEADERS','RESPONSE_HEADERS_NAMES'],3,1560000)]:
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
