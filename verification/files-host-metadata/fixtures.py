from pathlib import Path
p = Path(__file__).parent
rules = 'SecRuleEngine On\nSecRequestBodyAccess On\n'
for phase in (1, 2, 3):
    rules += f'''SecAction "id:{phase}00,phase:{phase},pass,log,msg:'snapshot',logdata:'file=%{{FILES.fruit}};all=%{{FILES}};name=%{{FILES_NAMES}}'"\n'''
    for target, offset in [('FILES', 10), ('FILES:fruit', 20), ('FILES_NAMES', 30)]:
        for count in range(5):
            rules += f'SecRule &{target} "@eq {count}" "id:{phase*100+offset+count},phase:{phase},pass,log,logdata:\'{target}={count}\'"\n'
    for filename, offset in [('first.txt', 40), ('second.txt', 41), ('host.txt', 42), ('star.txt', 43)]:
        rules += f'SecRule FILES:fruit "@streq {filename}" "id:{phase*100+offset},phase:{phase},pass,log,logdata:\'match={filename}\'"\n'
p.joinpath('probe.rules').write_text(rules)
def part(name, filename, data='plum', extra=''):
    disposition = f'form-data; name="{name}"'
    if filename is not None:
        disposition += f'; filename="{filename}"'
    return f'--fruit\r\nContent-Disposition: {disposition}{extra}\r\n\r\n{data}\r\n'
cases = {
    'ordinary': part('fruit', 'first.txt'),
    'duplicate': part('fruit', 'first.txt')+part('fruit', 'second.txt'),
    'case-duplicate': part('fruit', 'first.txt')+part('FRUIT', 'second.txt'),
    'same-filename': part('fruit', 'first.txt')+part('other', 'first.txt'),
    'empty-file': part('fruit', 'first.txt', ''),
    'empty-filename': part('fruit', ''),
    'empty-name': part('', 'first.txt'),
    'text': part('fruit', None),
    'filename-star': part('fruit', 'first.txt', extra="; filename*=UTF-8''star.txt"),
    'empty': '',
}
for name, body in cases.items():
    p.joinpath(name+'.body').write_bytes((body+'--fruit--\r\n').encode())
p.joinpath('incomplete.body').write_bytes(part('fruit', 'first.txt').encode())
