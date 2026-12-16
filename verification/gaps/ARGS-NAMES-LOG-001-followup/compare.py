from pathlib import Path
root=Path(__file__).resolve().parent

def parse(path):
    snapshots=[]
    current=None
    for line in path.read_text().splitlines():
        fields=line.split('\t')
        if fields[0]=='SNAP':
            current={'id':fields[1], 'stage':fields[2], 'messages':[], 'tx':{}}
            snapshots.append(current)
        elif fields[0]=='MSG': current['messages'].append(tuple(fields[2:]))
        elif fields[0]=='TX': current['tx'][fields[1]]=fields[2]
    return snapshots
count=0
for family in ('get','post'):
    for variant in ('minimal','on','off','unchanged','partial','miss'):
        native=parse(root/'native'/f'{family}-{variant}.stdout')
        rust=parse(root/'rust'/f'current-{family}-{variant}.stdout')
        assert len(native)==len(rust)==9, (family,variant,len(native),len(rust))
        for a,b in zip(native,rust):
            assert a==b, (family,variant,a['id'],a['stage'],a,b)
            count+=2
print(f'PASS: {count} message/TX assertions over 108 cumulative snapshots')
