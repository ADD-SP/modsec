from pathlib import Path
p=Path(__file__).parent
(p/'fixtures').mkdir(exist_ok=True)
f=p/'fixtures'
for collection,tag in [('RESPONSE_HEADERS','values'),('RESPONSE_HEADERS_NAMES','names')]:
 for selector,kind in [('/^X-Note$/','pattern'),('X-Note','exact')]:
  (f/f'published-{tag}-{kind}.conf').write_text('SecRuleEngine On\n'+''.join(f'SecRule {collection}:{selector} "@rx .*" "id:{790000+i},phase:{i},pass,log,msg:\'regex-{tag}-p{i}\'"\n' for i in range(1,4)))
# Deliberately new equivalent controls, not the author's unavailable original files.
for kind,selector in [('exact','X-Note'),('pattern','/^X-Note$/')]:
 lines=['SecRuleEngine On']
 for phase in range(1,4):
  for offset,(coll,op,label) in enumerate([
   ('RESPONSE_HEADERS','@rx .*','value'),
   ('RESPONSE_HEADERS_NAMES','@streq X-Note','name'),
   ('RESPONSE_HEADERS','@streq quince','quince'),
   ('RESPONSE_HEADERS','@streq lychee','lychee'),
   ('RESPONSE_HEADERS','@rx ^$','empty')]):
   rid=810000+phase*100+offset
   key=f'{label}_p{phase}'
   lines.append(f'SecRule {coll}:{selector} "{op}" "id:{rid},phase:{phase},pass,log,msg:\'{key}\',logdata:\'%{{MATCHED_VAR}}\',setvar:tx.{key}=%{{MATCHED_VAR}}"')
  lines.append(f'SecRule TX:quince_p1 "@streq quince" "id:{810000+phase*100+20},phase:{phase},pass,log,msg:\'retained-quince-p1-at-p{phase}\'"')
 (f/f'equivalent-{kind}.conf').write_text('\n'.join(lines)+'\n')
# Same physical rows are reusable by both language consumers. ';' separates headers,
# '=' separates name/value, '-' means no entries. This grammar is fixture-specific.
rows=[
 ('pre-single','pre','X-Note=quince;Content-Type=persimmon'),
 ('pre-duplicate','pre','X-Note=quince;Content-Type=persimmon;X-Note=lychee'),
 ('between-single','between','X-Note=quince;Content-Type=persimmon'),
 ('between-duplicate','between','X-Note=quince;Content-Type=persimmon;X-Note=lychee'),
 ('missing','never','-'),
 ('pre-empty','pre','X-Note=;Content-Type=persimmon'),
 ('between-empty','between','X-Note=;Content-Type=persimmon'),
 ('pre-negative','pre','X-Note=durian;Content-Type=jackfruit'),
 ('between-negative','between','X-Note=durian;Content-Type=jackfruit'),
 ('fresh-final','never','-')]
(f/'cases.tsv').write_text('case\ttiming\theaders\n'+''.join('\t'.join(r)+'\n' for r in rows))
