"""Ordinary deterministic fruit metadata controls, not security or random testing."""
import itertools
import pathlib
import sys
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
nums = ["accuracy:'7',maturity:3", "maturity:'3',accuracy:7",
        "accuracy:'7',accuracy:4", "maturity:'3',maturity:6",
        "accuracy:'7',maturity:'3'", "maturity:'3',accuracy:'7'",
        'accuracy:7,maturity:3', 'maturity:3,accuracy:7',
        "accuracy:7,maturity:'3'", "maturity:3,accuracy:'7'",
        "accuracy:'0',maturity:-1", "maturity:'0',accuracy:2147483647",
        "accuracy:'7',maturity:apple", "maturity:'3',accuracy:2147483648",
        "accuracy:'7',maturity:3,accuracy:4", "maturity:'3',accuracy:7,maturity:6"]
for i, (directive, numeric, suffix, ending) in enumerate(itertools.product(
        ['SecRule REQUEST_METHOD "@streq HEAD"', 'SecAction'], nums,
        ['', ',nolog', ',msg:peach'], ['\n', '\r\n'])):
    source = ('SecRuleEngine On\nSecAuditEngine Off\n' + directive +
              ' "id:252101,phase:1,pass,log,msg:\'apple\',logdata:\'pear\',tag:\'plum\',rev:\'r1\',ver:\'v1\',severity:NOTICE,' +
              numeric + suffix + '"' + ending)
    (out / f'mixed-{i:03}.conf').write_bytes(source.encode())
