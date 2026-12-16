from pathlib import Path
root=Path(__file__).resolve().parent
for case in ('two_value','two_name','three_value','three_name'):
 text=(root/'rules'/f'{case}.conf').read_text().split('SecAction ')[0]
 (root/'rules'/f'minimal_{case}.conf').write_text(text)
(root/'cases.txt').write_text('\n'.join(p.stem for p in sorted((root/'rules').glob('*.conf')))+'\n')
