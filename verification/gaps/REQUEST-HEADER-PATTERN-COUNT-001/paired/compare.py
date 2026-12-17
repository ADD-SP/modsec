import json,pathlib,re,hashlib
root=pathlib.Path(__file__).resolve().parent
body=(root/'public-comment.md').read_text()
checks={}
for summary,lang,path in [('Reduced shared count-control/rules.conf','apache','public/rules.conf'),('Final new shared inputs.tsv (also used by count-control)','text','public/inputs.tsv')]:
    expected=re.search(r'```'+lang+r'\n([\s\S]*?)```',body.split(summary+'</summary>')[1]).group(1).encode()
    actual=(root/path).read_bytes()
    assert actual==expected
    checks[path]={'public_fence_equal':True,'sha256':hashlib.sha256(actual).hexdigest()}
(root/'public-extraction.json').write_text(json.dumps(checks,indent=2)+'\n')
def parse(path):
    cases={}; case=None
    for line in path.read_text().splitlines():
        if line.startswith('CASE '):case=line[5:];cases[case]=[]
        if line.startswith('MSG '):cases[case].append(line)
    return cases
report={}
for config in ['public','altered']:
    native=parse(root/f'{config}.native.raw')
    current=parse(root/f'{config}.native-after.raw')
    assert current == native, 'reference messages changed across restart'
    (root/f'{config}.native-after.normalized.json').write_text(json.dumps(current,indent=2)+'\n')
    for endpoint in ['before','after']:
        path=root/f'{config}.{endpoint}.raw'
        if not path.exists():continue
        rust=parse(path)
        assert list(native)==list(rust)
        (root/f'{config}.{endpoint}.normalized.json').write_text(json.dumps(rust,indent=2)+'\n')
        differences=[]
        for label in native:
            a=native[label];b=rust[label]
            if a!=b:differences.append({'case':label,'native':a,'rust':b})
        report[f'{config}.{endpoint}']={'transactions':len(native),'ordered_message_equal':len(native)-len(differences),'differences':differences}
    (root/f'{config}.native.normalized.json').write_text(json.dumps(native,indent=2)+'\n')
(root/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
for k,v in report.items():print(k,v['ordered_message_equal'],'/',v['transactions'])
