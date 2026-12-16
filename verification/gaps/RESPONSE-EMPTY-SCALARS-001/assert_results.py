from pathlib import Path
lines=(Path(__file__).parent/'raw.out').read_text().splitlines()
cases={}; current=None; phase=None
for line in lines:
    if line.startswith('CASE '):
        current=line.split()[1]; cases[current]={}
    elif line.startswith('OBS '):
        phase=line.split()[1]; cases[current][phase]=[]
    elif line.startswith('MESSAGE '):
        cases[current][phase].append(line)
assert list(cases)==['absent','ordinary','fresh_absent']
expected1=[140401,140404,140405,140408,140411,140412,140415,140418,140419,140422]
for case,obs in cases.items():
    def ids(rows): return [int(x.split('id=')[1].split()[0]) for x in rows]
    assert ids(obs['phase1'])==expected1,(case,obs)
    assert obs['phase3'][:10]==obs['phase1'],case
    expected3=[140424,140426,140428,140431,140433,140435]+([140438,140440,140442] if case=='ordinary' else [140437,140440,140441])+[140444]
    assert ids(obs['phase3'][10:])==expected3,case
    assert all('_negative' not in x for x in obs['phase3'])
    assert obs['phase1'][-1].endswith('data="status=<> protocol=<> type=<>"')
    media='text/plain' if case=='ordinary' else ''
    assert obs['phase3'][-1].endswith(f'data="status=<201> protocol=<HTTP/1.1> type=<{media}>"')
    print(case, 'PASS exact phase1/phase3 IDs, retained prior messages unchanged, negative controls absent, delimited values')
assert cases['absent']==cases['fresh_absent']
assert lines[1]=='LOAD 44 error='
print('PASS fresh transaction resets; native LOAD44; all process returns1:', all(x.endswith(' 1') for x in lines if x.split()[0] in ['CONNECTION','URI','REQUEST_HEADERS','REQUEST_BODY','ADD_TYPE','RESPONSE_HEADERS']))
