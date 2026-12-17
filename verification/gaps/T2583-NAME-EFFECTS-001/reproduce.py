"""Offline synthetic name-effect reference through unmodified public C++ API."""
from pathlib import Path
import subprocess
import tempfile
p = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix='t2583-') as tmp:
    binary = Path(tmp) / 'native'
    flags = subprocess.check_output(['pkg-config','--cflags','--libs','modsecurity'],text=True).split()
    subprocess.run(['c++','-std=c++17',str(p/'native.cpp'),'-o',str(binary),*flags],check=True)
    output=[]
    for index,line in enumerate((p/'cases.tsv').read_text().splitlines()):
        selector,mode,names=line.split('\t')
        uri='/orchard?'+names if mode in ['query','mixed'] else '/orchard'
        body=names if mode in ['form','mixed'] else ''
        ct='application/x-www-form-urlencoded'
        if mode=='multipart':
            ct='multipart/form-data; boundary=orchard'
            body=''.join('--orchard\r\nContent-Disposition: form-data; name="'+k+'"\r\n\r\n'+v+'\r\n' for k,v in (pair.split('=') for pair in names.split('&')))+'--orchard--\r\n'
        conf=Path(tmp)/'rules.conf'
        conf.write_text((p/'rules.conf').read_text().replace('SELECTOR',selector))
        output.append('case='+str(index)+'\n'+subprocess.check_output([str(binary),str(conf),uri,ct,body],text=True))
    (p/'native.txt').write_text(''.join(output))

with tempfile.TemporaryDirectory(prefix='t2583-reduction-') as tmp:
    binary = Path(tmp) / 'native'
    subprocess.run(['c++','-std=c++17',str(p/'native.cpp'),'-o',str(binary),*flags],check=True)
    (p/'reduction-native.txt').write_text(subprocess.check_output([str(binary),str(p/'reduction.conf'),'/orchard?orch_plum=11&orch_plum=22','application/x-www-form-urlencoded','','GET'],text=True))
