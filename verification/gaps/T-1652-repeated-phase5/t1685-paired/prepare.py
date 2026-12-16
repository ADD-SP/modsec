from pathlib import Path
p=Path(__file__).parent
original='SecRuleEngine On\nSecRule REQUEST_METHOD "@streq GET" "id:991651,phase:5,pass,log,msg:\'fruit apple\',setvar:TX.counter=+1"\n'
(p/'original.conf').write_text(original)
(p/'progress.conf').write_text(original+'SecRule TX:counter "@rx .+" "id:991652,phase:5,pass,log,msg:\'fruit pear\',logdata:\'counter=%{TX.counter}\'"\n')
(p/'state.conf').write_text(original.replace('pass,log,msg:\'fruit apple\'','pass,nolog'))
(p/'body.conf').write_text('SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_BODY "@contains apple" "id:991653,phase:4,pass,log,msg:\'fruit peach\',setvar:TX.selected=%{MATCHED_VAR}"\nSecRule TX:selected "@contains apple" "id:991654,phase:5,pass,log,msg:\'fruit plum\',logdata:\'selected=%{TX.selected};body=%{RESPONSE_BODY}\',setvar:TX.counter=+1"\n')
(p/'inputs.tsv').write_text('hit\tGET\tapple\nfresh-miss\tPOST\tpear\nfresh-hit\tGET\tapple\n')
