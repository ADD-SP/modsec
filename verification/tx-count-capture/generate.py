"""Deterministic ordinary synthetic TX count fixtures, not random validation."""
from pathlib import Path
root = Path(__file__).parent / 'inputs'
for index, (name, setup, selector, operand, actions) in enumerate([
    ('absent', '', 'Bloom', '@rx ^([01])$', 'capture'),
    ('empty', 'setvar:TX.Bloom=%{TX.missing},', 'Bloom', '@rx ^([01])$', 'capture'),
    ('renamed', 'setvar:TX.Petal=Violet,', 'Petal', '@rx ^([01])$', 'capture'),
    ('case', 'setvar:TX.BLOOM=Magnolia,', 'bloom', '@rx ^([01])$', 'capture'),
    ('without-capture', 'setvar:TX.Bloom=Azalea,', 'Bloom', '@rx ^([01])$', 't:none'),
    ('nonmatch', 'setvar:TX.Bloom=Azalea,', 'Bloom', '@rx ^(7)$', 'capture'),
    ('negated-match', 'setvar:TX.Bloom=Azalea,', 'Bloom', '!@rx ^(1)$', 'capture'),
    ('negated-nonmatch', 'setvar:TX.Bloom=Azalea,', 'Bloom', '!@rx ^(7)$', 'capture'),
    ('macro', 'setvar:TX.Bloom=Azalea,setvar:TX.pattern=^([01])$,', 'Bloom', '@rx %{TX.pattern}', 'capture'),
    ('length', '', 'Bloom', '@rx ^([01])$', 'capture,t:length'),
    ('hex', '', 'Bloom', '@rx ^(3)(0)$', 'capture,t:hexEncode'),
    ('rounds', '', 'Bloom', '@rx ^([0-9]+)$', 'capture,multiMatch,t:none,t:hexEncode'),
    ('rounds-first', '', 'Bloom', '@rx ^(0)$', 'capture,multiMatch,t:none,t:hexEncode'),
    ('rounds-last', '', 'Bloom', '@rx ^(30)$', 'capture,multiMatch,t:none,t:hexEncode'),
    ('string-rounds', '', 'Bloom', '@contains 0', 'multiMatch,t:none,t:hexEncode'),
    ('numeric-rounds', '', 'Bloom', '@ge 0', 'multiMatch,t:none,t:hexEncode'),
    ('optional', 'setvar:TX.Bloom=Azalea,', 'Bloom', '@rx ^(1)(2)?$', 'capture'),
]):
    n = 285200 + index * 10
    source = f'''SecRuleEngine On
SecAuditEngine Off
SecAction "id:{n},phase:1,pass,nolog,{setup}setvar:TX.0=seedzero,setvar:TX.1=seedone,setvar:TX.2=seedtwo"
SecRule &TX:{selector} "{operand}" "id:{n+1},phase:1,pass,log,{actions},msg:count,tag:garden,logdata:'%{{MATCHED_VAR}}|%{{MATCHED_VAR_NAME}}|%{{TX.0}}|%{{TX.1}}|%{{TX.2}}|%{{TX.count}}',setvar:TX.count=+1,setvar:TX.last=%{{TX.0}}|%{{TX.1}},setvar:TX.walk=%{{TX.walk}}>%{{MATCHED_VAR}}:%{{TX.0}}:%{{TX.1}}"
SecAction "id:{n+2},phase:2,pass,log,msg:readback,logdata:'%{{TX.count}}|%{{TX.last}}|%{{TX.walk}}|%{{TX.0}}|%{{TX.1}}|%{{TX.2}}'"
'''
    (root / f'{name}.conf').write_text(source)
