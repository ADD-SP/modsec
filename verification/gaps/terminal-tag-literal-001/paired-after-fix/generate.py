from pathlib import Path
import json, hashlib
root=Path('/tmp/p2048/evidence'); f=root/'fixtures'
original=('SecRuleEngine On\n'
'SecRule REQUEST_METHOD "@streq OPTIONS" "id:202001,phase:1,pass,log,msg:\'Index\',tag:\'linen\'"\n'
'SecRule REQUEST_METHOD "@streq OPTIONS" "id:202002,phase:1,pass,log,msg:\'Labels\',tag:\'birch\',tag:\'birch\',')
minimal='SecRuleEngine On\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:204103,phase:1,pass,log,tag:\'hazel'
cases={
'original-after':original+'tag:\'hazel"\t',
'minimal-after':minimal+'"\t',
'minimal-no-after':minimal+'"',
'original-internal':original+'tag:\'olive\tbranch"',
'original-before':original+'tag:\'willow\t"',
'after-space':minimal+'" ',
'after-mixed':minimal+'" \t  ',
'after-lf':minimal+'"\t\n',
'after-crlf':minimal+'"\t\r\n',
'after-indent':minimal.replace('\nSecRule ', '\n  SecRule ')+'"\t',
'closed-tab':minimal+'\'"\t',
'closed-lf':minimal+'\'" \t\n',
'closed-internal':minimal.replace("hazel",'olive\tbranch')+'\'"\t',
'open-no-outer':minimal,
'bad-apostrophe':minimal+"'roll\"\t",
'bad-percent':minimal+'%roll"\t',
'bad-after-text':minimal+'"\tfruit',
'nonterminal':minimal+'"\t\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:204104,phase:1,pass,log,msg:\'Apple\'"\n',
'closed-next':minimal+'\'"\t\nSecRule REQUEST_METHOD "@streq OPTIONS" "id:204104,phase:1,pass,log,msg:\'Apple\'"\n',
}
for name, text in cases.items(): (f/(name+'.conf')).write_bytes(text.encode())
(root/'manifest.txt').write_text(''.join(str(f/(n+'.conf'))+'|OPTIONS\n' for n in cases))
(root/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
(root/'fixtures.sha256').write_text(''.join(hashlib.sha256((f/(n+'.conf')).read_bytes()).hexdigest()+'  fixtures/'+n+'.conf\n' for n in cases))
