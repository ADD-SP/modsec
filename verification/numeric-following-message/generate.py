"""Deterministic ordinary synthetic admission/retention matrix, not a random suite."""
import itertools
import pathlib
import sys
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
nums = ['accuracy:7', 'maturity:3', 'accuracy:7,maturity:3', 'maturity:3,accuracy:7',
        "accuracy:'7',maturity:3", "maturity:'3',accuracy:7", "msg:'apple',accuracy:7",
        "accuracy:'7',maturity:'3'", "maturity:'3',accuracy:'7'"]
following = ["msg:'peach'", "msg:'green pear'", "msg:'plum',logdata:'fruit'", "accuracy:'4',msg:'apricot'", 'msg:peach']
for i, (numeric, later, ending) in enumerate(itertools.product(nums, following, ['\n', '\r\n', '\n\n'])):
    source = ('SecRuleEngine On\nSecAuditEngine Off\n'
              'SecRule REQUEST_METHOD "@streq HEAD" "id:252101,phase:1,pass,' + numeric + '"' + ending +
              'SecRule REQUEST_METHOD "@streq HEAD" "id:252102,phase:1,pass,' + later + '"\n')
    (out / f'{i:03}.conf').write_bytes(source.encode())
# The exact public reduction: no added phase/pass settings.
(out / 'original.conf').write_text('SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD "@streq HEAD" "id:252101,accuracy:7"\nSecRule REQUEST_METHOD "@streq HEAD" "id:252102,msg:\'peach\'"\n')
# Terminal and same-logical-line controls.
for i, numeric in enumerate(['accuracy:7', 'maturity:3', "accuracy:7,msg:'apple'", "maturity:3,msg:'green pear'"]):
    (out / f'terminal-{i}.conf').write_text('SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD "@streq HEAD" "id:252101,phase:1,pass,' + numeric + '"\n')
