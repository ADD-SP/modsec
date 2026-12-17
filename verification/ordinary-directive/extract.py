"""Extract only misc.json zero-based record 0 from the pinned local release."""
import hashlib
import json
from pathlib import Path
import tarfile

archive = Path('/opt/modsecurity-v3.0.17.tar.gz')
assert hashlib.sha256(archive.read_bytes()).hexdigest() == (
    'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
)
member = 'modsecurity-v3.0.17/test/test-cases/regression/misc.json'
with tarfile.open(archive) as source:
    entry = source.getmember(member)
    assert entry.isfile(), 'Refuse non-regular archive member'
    stream = source.extractfile(entry)
    assert stream is not None
    text = stream.read().decode('utf-8')
    start = len(text) - len(text.lstrip())
    assert text[start] == '['
    start += 1
    while text[start].isspace():
        start += 1
    # Decode only the first object; no other record is decoded or displayed.
    record, _ = json.JSONDecoder().raw_decode(text, start)
    assert record['title'] == 'Testing action :: SecRule directives should be case insensitive'
    here = Path(__file__).parent
    assert json.loads((here / 'record.json').read_text()) == record
    assert (here / 'record-rules.conf').read_text() == '\n'.join(record['rules']) + '\n'
    print(f'digest verified; regular member={member}; ordinal=0; retained data verified')
