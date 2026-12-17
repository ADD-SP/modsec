from pathlib import Path
p=Path(__file__).parent/'fixtures'
p.joinpath('cases.tsv').write_text('head-original\tHEAD\t/library?edition=4\t1.1\noptions-absent\tOPTIONS\t/pear\t1.0\nget-empty\tGET\t/pear?\t1.1\nput-encoded\tPUT\t/peach%2Fplum?fruit=pear+plum\t1.1\nget-empty-uri\tGET\t\t1.1\nhead-repeat\tHEAD\t/library?edition=4\t1.1\n')
names=[]
def write(name,lines):
    p.joinpath(name+'.rules').write_text('SecRuleEngine On\n'+'\n'.join(lines)+'\n');names.append(name)
write('original',['SecRule &REQUEST_METHOD "@eq 1" "id:200199,phase:1,pass,log,t:none,msg:\'method-count-one\'"'])
fields=['REQUEST_METHOD','REQUEST_URI','REQUEST_URI_RAW','QUERY_STRING']
for i,f in enumerate(fields):
    lines=[]
    for phase in (1,2,5):
        for n in (1,0,2):
            rid=210000+i*1000+phase*10+n
            lines.append(f'SecRule &{f} "@eq {n}" "id:{rid},phase:{phase},pass,log,t:none,msg:\'{f}-count-{n}-p{phase}\',logdata:\'%{{{f}}}\'"')
        rid=220000+i*1000+phase*10
        lines.append(f'SecRule {f} "@rx ^.*$" "id:{rid},phase:{phase},pass,log,t:none,msg:\'{f}-value-p{phase}\',logdata:\'%{{{f}}}\'"')
    write(f.lower(),lines)
# Ordinary scalar readback protected independently from rejected count configurations.
lines=[]
for i,f in enumerate(fields):
    for phase in (1,2,5):
        lines.append(f'SecRule {f} "@rx ^.*$" "id:{230000+i*1000+phase},phase:{phase},pass,log,t:none,msg:\'{f}-ordinary-p{phase}\',logdata:\'%{{{f}}}\'"')
write('ordinary',lines)
write('protocol-control',['SecRule &REQUEST_PROTOCOL "@eq 1" "id:240001,phase:1,pass,log,t:none,msg:\'protocol-count-one\',logdata:\'%{REQUEST_PROTOCOL}\'"'])
for i,f in enumerate(fields):
    write('key-'+f.lower(),[f'SecRule &{f}:pear "@eq 1" "id:{250000+i},phase:1,pass,log,t:none,msg:\'key-control\'"'])
write('dotted-error',['SecRule &QUERY_STRING.pear "@eq 1" "id:250100,phase:1,pass,log,t:none,msg:\'dotted-control\'"'])
p.joinpath('manifest.txt').write_text('\n'.join(names)+'\n')
