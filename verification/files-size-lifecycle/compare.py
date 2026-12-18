from pathlib import Path
p=Path(__file__).parent

def rows(name):
    return [l for l in (p/name).read_text().splitlines() if l.startswith(('CASE ', 'transaction ', 'log '))]
# Physical mixed-case target identity is a separately registered preexisting gap;
# do not normalize it away. All scalar snapshots, count rules and numeric rules
# otherwise agree. CASE lines define the same lexical fixture order on both ends.
a,b=rows('native.txt'),rows('after.txt')
assert len(a)==len(b), (len(a),len(b))
differences=[(x,y) for x,y in zip(a,b) if x!=y]
assert differences == [
 ('log 265 FILES_SIZES:HERB=5','log 265 FILES_SIZES:herb=5'),
 ('log 365 FILES_SIZES:HERB=5','log 365 FILES_SIZES:herb=5'),
 ('log 365 FILES_SIZES:HERB=5','log 365 FILES_SIZES:herb=5'),
], differences
assert rows('followup-native.txt') == rows('followup-rust.txt')
print(f'{len(a)} paired case/transaction/log rows; only 3 physical-name differences in separately open FILES-SIZES-TARGET-CONTEXT-001; TX follow-up rows identical')
