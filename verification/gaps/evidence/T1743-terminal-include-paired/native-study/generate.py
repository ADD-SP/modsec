#!/usr/bin/env python3
"""Create only local synthetic fruit fixtures; absolute Include paths are self-created."""
import pathlib, sys, hashlib
base = pathlib.Path(sys.argv[1]).resolve()
base.mkdir(parents=True, exist_ok=True)
entries = []
def save(name, data):
    p = base / (name + '.conf'); p.write_bytes(data); return p
def add(name, data, memory=False):
    p = save(name, data); entries.append((name, 'file', p))
    if memory: entries.append((name + '-memory', 'memory', p))
    return p
def inc(path, ending): return b'Include ' + str(path).encode() + ending
ends = {'eof': b'', 'lf': b'\n', 'crlf': b'\r\n'}
minimal = b'SecRuleEngine On\nSecRule REQUEST_METHOD \\\n "@streq PUT" "id:91305,phase:1,pass,log,msg:\'bilberry-7!"'
prefix = b'''SecRuleEngine On
SecRule REQUEST_METHOD "@streq PUT" "id:91401,phase:1,pass,log,msg:'apricot',setvar:tx.fruit=apricot,logdata:'%{TX.fruit}'"
SecRule REQUEST_URI "@streq /grove" "id:91402,phase:1,pass,log,msg:'fig',setvar:tx.fruit=%{TX.fruit}-fig,logdata:'%{TX.fruit}'"
SecRule TX:fruit "@contains fig" "id:91403,phase:1,pass,log,msg:'grape',logdata:'%{TX.fruit}'"
SecRule TX:fruit "@contains fig" "id:91404,phase:2,pass,log,msg:'pear',logdata:'%{TX.fruit}'"
'''
rich = b'SecRule REQUEST_METHOD \\\n "@streq PUT" "id:91405,phase:1,pass,log,setvar:tx.fruit=%{TX.fruit}-pluot,logdata:\'%{TX.fruit}\',msg:\'bilberry-7!"'
complete = b'SecRule REQUEST_METHOD \\\n "@streq PUT" "id:91405,phase:1,pass,log,setvar:tx.fruit=%{TX.fruit}-pluot,logdata:\'%{TX.fruit}\',msg:\'bilberry-7!\'"'
for child_name, suffix in ends.items():
    child = add('minimal-child-' + child_name, minimal + suffix, True)
    for root_name, root_suffix in ends.items():
        add('minimal-child-' + child_name + '-root-' + root_name, inc(child, root_suffix))
        mid = save('middle-' + child_name + '-' + root_name, inc(child, root_suffix))
        for outer_name, outer_suffix in ends.items():
            add('nested-child-' + child_name + '-middle-' + root_name + '-root-' + outer_name, inc(mid, outer_suffix))
    rich_child = save('rich-child-' + child_name, rich + suffix)
    full_child = save('complete-child-' + child_name, complete + suffix)
    add('rich-direct-' + child_name, prefix + rich + suffix, True)
    add('complete-direct-' + child_name, prefix + complete + suffix, True)
    for root_name, root_suffix in ends.items():
        add('rich-child-' + child_name + '-root-' + root_name, prefix + inc(rich_child, root_suffix))
        add('complete-child-' + child_name + '-root-' + root_name, prefix + inc(full_child, root_suffix))
unknown = add('unknown-fruit-action', b'SecRuleEngine On\nSecAction "id:91409,phase:1,pass,log,msg:\'apple\',fruitAction"\n', True)
for root_name, root_suffix in ends.items():
    add('unknown-fruit-include-' + root_name, inc(unknown, root_suffix))
(base / 'manifest.tsv').write_text(''.join(f'{name}\t{mode}\t{p}\n' for name, mode, p in entries))
(base / 'SHA256SUMS').write_text(''.join(hashlib.sha256(p.read_bytes()).hexdigest() + '  ' + p.name + '\n' for p in sorted(base.glob('*.conf'))))
print(f'{len(entries)} load groups; {len(list(base.glob("*.conf")))} physical files')
