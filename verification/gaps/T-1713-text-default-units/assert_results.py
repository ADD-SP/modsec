from pathlib import Path
import re
root=Path(__file__).parent
records={}
for p in (root/'fixtures').glob('*.conf'):
    for line in p.read_text().splitlines():
        m=re.search(r'"@streq (.*?)" "id:(\d+),.*?msg:\'(.*?)\'',line)
        if m: records[m[3]]=(int(m[2]),m[3],m[1])
values={
    'lower_hex':('70656172','207065617220'),
    'hex_lower':('50454152','205045415220'),
    'hex_hex':('3530343534313532','323035303435343135323230'),
    'trim_hex':('50454152','50454152'),
    'hex_trim':('50454152','205045415220'),
    'single_none':('PEAR',' PEAR '),
    'single_lower':('pear',' pear '),
    'single_hex':('50454152','205045415220'),
    'single_trim':('PEAR','PEAR'),
    'rule_hex':('70656172','207065617220'),
}
count=0
for p in sorted((root/'raw').glob('*.txt')):
    text=p.read_text(); name=p.stem
    if name.endswith('_combined') or name.startswith('lower_reset_hex_') or name=='invalid':
        assert 'result=-1' in text and '\nTX ' not in text, name
        reason='Invalid input' if name=='invalid' else ('transformation none' if name.startswith('lower_reset_hex_') else 'only be placed once')
        # Invalid transformation has a generated parser diagnostic, retained raw.
        if name!='invalid': assert reason in text, (name,reason)
    else:
        assert 'result=-1' not in text, name
        key=next((k for k in values if name==k or name.startswith(k+'_')),None)
        if name=='all_miss': expected=[]
        else:
            assert key is not None, name
            expected=[]
            for group in ['before','between','after']:
                for target,value,raw in [('REQUEST_METHOD',values[key][0],'PEAR'),('ARGS:fruit',values[key][1],' PEAR ')]:
                    for mode,v in [('default',value),('reset',raw)]:
                        expected.append(records[f'{group}:{target}:{mode}:{v}'])
            if name=='rule_hex':
                for label in ['local:method:append','local:method:reset_hex','local:arg:append','local:arg:reset_hex','local:method:mid_reset_hex']:
                    expected.append(records[label])
        txs=re.split(r'^TX \d+ .*\n',text,flags=re.M)[1:]
        assert len(txs)==3,name
        for i,tx in enumerate(txs):
            want=expected if i!=1 else []
            def observed(kind):
                return [(int(m[1]),m[2],m[3]) for m in re.finditer(r'^'+kind+r' id=(\d+) msg="(.*?)" data="(.*?)"$',tx,re.M)]
            assert observed('HOST')==want,(name,i,'HOST',observed('HOST'),want)
            assert observed('RETAINED')==want,(name,i,'RETAINED')
            assert f'HEADERS 1 retained={len(want)} host={len(want)}' in tx,(name,i)
            assert 'CONNECTION 1\nURI 1\n' in tx,(name,i)
    count+=1
print(f'PASS: {count} native runs; acceptance/rejection, exact ordered host+retained ID/message/data, phase returns, hit/miss/fresh assertions')
