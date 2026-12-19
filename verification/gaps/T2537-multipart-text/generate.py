"""Generate only well-formed, ordinary in-memory text-field fixtures."""
from pathlib import Path
p = Path(__file__).resolve().parent
cases = [
    ('garden', 'garden', 'multipart/form-data; boundary=garden', [('rose', 'red'), ('mint', ''), ('rose', 'pink'), ('sage', 'green')]),
    ('quoted', 'garden', 'multipart/form-data; boundary="garden"', [('rose', 'red'), ('mint', ''), ('rose', 'pink'), ('sage', 'green')]),
    ('parameters', 'gardenTwo', 'multipart/form-data; boundary="gardenTwo"; charset=UTF-8', [('rose', 'red'), ('mint', ''), ('rose', 'pink'), ('sage', 'green')]),
    ('empty', 'emptyGarden', 'multipart/form-data; boundary=emptyGarden', [('mint', '')]),
    ('single', 'singleGarden', 'multipart/form-data; boundary=singleGarden', [('sage', 'green')]),
]
for name, boundary, content_type, fields in cases:
    body = ''.join(f'--{boundary}\r\nContent-Disposition: form-data; name="{key}"\r\n\r\n{value}\r\n' for key, value in fields) + f'--{boundary}--\r\n'
    (p / f'{name}.body').write_bytes(body.encode())
    (p / f'{name}.type').write_text(content_type)
rules = ['SecRuleEngine On', 'SecRequestBodyAccess On']
i = 253700
for phase in (1, 2, 3, 4, 5):
    for target, op, label in [
        ('REQUEST_METHOD', '@rx ^(GET|POST)$', 'snapshot'),
        ('ARGS_POST:rose', '@streq red', 'rose-red'),
        ('ARGS_POST:rose', '@streq pink', 'rose-pink'),
        ('ARGS_POST:mint', '@rx ^$', 'mint-empty'),
        ('ARGS_POST:sage', '@streq green', 'sage-green'),
        ('MULTIPART_NAME:rose', '@streq rose', 'rose-name'),
        ('MULTIPART_NAME:mint', '@streq mint', 'mint-name'),
        ('MULTIPART_NAME:sage', '@streq sage', 'sage-name'),
    ] + [(target, f'@eq {count}', f'{label}-{count}') for target, label in [('&MULTIPART_NAME', 'names'), ('&ARGS_POST:rose', 'rose-count'), ('&ARGS_POST:mint', 'mint-count'), ('&ARGS_POST:sage', 'sage-count')] for count in range(5)]:
        i += 1
        data = 'value=%{ARGS_POST:rose}' if label == 'snapshot' else label
        rules.append(f'SecRule {target} "{op}" "id:{i},phase:{phase},pass,log,msg:\'p{phase}-{label}\',logdata:\'{data}\'"')
(p / 'rules.conf').write_text('\n'.join(rules) + '\n')
