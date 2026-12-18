#!/usr/bin/env python3
"""Small local synthetic bodies; no traffic and no modified oracle."""
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent
BASE = '''SecRuleEngine {mode}
SecRequestBodyAccess {access}
SecRequestBodyNoFilesLimit {limit}
SecAction "id:299101,phase:2,pass,log,msg:'snapshot',logdata:'error=%{{REQBODY_ERROR}};inbound=%{{INBOUND_DATA_ERROR}};processor=%{{REQBODY_PROCESSOR_ERROR}};arg=%{{ARGS:fruit}};file=%{{FILES:upload}};size=%{{FILES_COMBINED_SIZE}}'"
SecRule REQBODY_ERROR "!@eq 0" "id:299102,phase:2,deny,status:400,log,msg:'body error'"
'''

def generate():
    # Headers and their terminating blank lines count; delimiters and file
    # content do not. LF count: 45+1 + 67+1 + 4 = 118.
    (ROOT / 'generated').mkdir(exist_ok=True)
    for newline in ['lf', 'crlf']:
        eol = '\n' if newline == 'lf' else '\r\n'
        for size in [0, 4, 12]:
            body = eol.join(['--fruit', 'Content-Disposition: form-data; name="fruit"', '', 'pear', '--fruit', 'Content-Disposition: form-data; name="upload"; filename="leaf.txt"', '', 'x' * size, '--fruit--', '']).encode()
            (ROOT / f'{newline}-{size}.body').write_bytes(body)
    for mode in ['On', 'DetectionOnly', 'Off']:
        for access in ['On', 'Off']:
            for limit in [0, 80, 117, 118, 119, 121, 122, 123, 160]:
                (ROOT / 'generated' / f'{mode}-{access}-{limit}.rules').write_text(BASE.format(mode=mode, access=access, limit=limit))

def run():
    print(subprocess.check_output(['pkg-config', '--modversion', 'modsecurity'], text=True).strip())
    for fixture in ['original']:
        print(f'CASE {fixture}')
        print(subprocess.check_output(['/tmp/T2991-native', str(ROOT / f'{fixture}.rules'), str(ROOT / f'{fixture}.body'), 'multipart/form-data; boundary=0000'], text=True), end='')
    for config in sorted((ROOT / 'generated').glob('*.rules')):
        for body in sorted(ROOT.glob('*-*.body')):
            print(f'CASE {config.stem}/{body.stem}')
            print(subprocess.check_output(['/tmp/T2991-native', str(config), str(body), 'multipart/form-data; boundary=fruit'], text=True), end='')

if __name__ == '__main__':
    generate()
    run()
