"""Offline synthetic name-effect reference through unmodified public C++ API."""
import argparse
from pathlib import Path
import subprocess
import tempfile

p = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--kind', choices=['all', 'ordinary', 'capture', 'reduction'], default='all')
kind = parser.parse_args().kind
flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True).split()
with tempfile.TemporaryDirectory(prefix='t2583-') as tmp:
    binary = Path(tmp) / 'native'
    subprocess.run(['c++', '-std=c++17', str(p/'native.cpp'), '-o', str(binary), *flags], check=True)
    for variant, config, destination in [
        ('ordinary', 'rules.conf', 'native.txt'),
        ('capture', 'capture-rules.conf', 'capture-native.txt'),
    ]:
        if kind not in ['all', variant]:
            continue
        output = []
        for index, line in enumerate((p/'cases.tsv').read_text().splitlines()):
            selector, mode, names = line.split('\t')
            uri = '/orchard?' + names if mode in ['query', 'mixed'] else '/orchard'
            body = names if mode in ['form', 'mixed'] else ''
            ct = 'application/x-www-form-urlencoded'
            if mode == 'multipart':
                ct = 'multipart/form-data; boundary=orchard'
                body = ''.join(
                    '--orchard\r\nContent-Disposition: form-data; name="' + k + '"\r\n\r\n' + v + '\r\n'
                    for k, v in (pair.split('=') for pair in names.split('&'))
                ) + '--orchard--\r\n'
            conf = Path(tmp) / 'rules.conf'
            conf.write_text((p/config).read_text().replace('SELECTOR', selector))
            output.append('case=' + str(index) + '\n' + subprocess.check_output(
                [str(binary), str(conf), uri, ct, body], text=True))
        (p/destination).write_text(''.join(output))
    if kind in ['all', 'reduction']:
        (p/'reduction-native.txt').write_text(subprocess.check_output([
            str(binary), str(p/'reduction.conf'), '/orchard?orch_plum=11&orch_plum=22',
            'application/x-www-form-urlencoded', '', 'GET'], text=True))
