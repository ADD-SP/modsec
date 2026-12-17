import pathlib,json
p=pathlib.Path('/tmp/t2172-pairs');cases=json.loads((p/'inputs.json').read_text())
base=cases['new-open-significant-text']
for i,(name,suffix) in enumerate([('altered-text',' guava'),('altered-tab','\tkiwi'),('altered-punctuation',' .,:;!?'),('altered-lf-text','\nplum'),('altered-crlf-comment','\r\n# lychee\r\n'),('altered-padding',' \t'),('altered-bare',''),('altered-crlf-only','\r\n'),('altered-cr-comment','\r# date\r')]):
 s=base[:base.rfind('"')+1]+suffix
 s=s.replace('315721',str(417201+i*10)).replace('315722',str(417202+i*10)).replace('kumquat22','apricot'+str(i)).replace('pomelo22','peach'+str(i)).replace('tamarind22','cherry'+str(i)).replace('persimmon22','fig'+str(i)).replace('lychee22','grape'+str(i)).replace('rambutan22','nectarine'+str(i))
 cases[name]=s
for name,s in cases.items():(p/'fixtures'/f'{name}.conf').write_bytes(s.encode('ascii'))
(p/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(p/'manifest').write_text(''.join(str(p/'fixtures'/f'{k}.conf')+'\n' for k in cases))
print(len(cases))
