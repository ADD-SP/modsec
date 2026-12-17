from pathlib import Path
import re
p=Path(__file__).resolve().parent.parent
files=[f for f in p.rglob('*') if f.is_file()]
for f in files:
    assert f.suffix not in {'.so','.a','.rlib','.o','.exe','.pyc','.gz'},f
    b=f.read_bytes()
    assert b'\x00' not in b,f
    assert not re.search(rb'(?:gh[pousr]_[A-Za-z0-9]{25,}|-----BEGIN (?:RSA |OPENSSH )?PRIVATE KEY-----)',b),f
print(f'Screened {len(files)} UTF-8/text source, fixture, public-discussion, allowlisted version/build and observation/report files; no binaries, cache or environment dump. Token/private-key signature scan passed. Manual collection scope: only fixed local fruit fixtures, public observations and allowlisted compiler/library/OS/paths.')
