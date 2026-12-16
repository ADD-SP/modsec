from pathlib import Path
p=Path(__file__).resolve().parent
for action in ['Reject','ProcessPartial']:
 text=f'''SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecResponseBodyLimit 5
SecResponseBodyLimitAction {action}
'''
 for phase in [3,4,5]:
  base=981000+phase*100
  text+=f'''SecAction "id:{base+1},phase:{phase},pass,log,msg:'P{phase}<%{{RESPONSE_BODY}}>',logdata:'D{phase}<%{{RESPONSE_BODY}}>'"
SecRule RESPONSE_BODY "@streq pear" "id:{base+2},phase:{phase},pass,log,msg:'PEAR_P{phase}',logdata:'PEAR_D{phase}<%{{RESPONSE_BODY}}>'"
SecRule &RESPONSE_BODY "@eq 0" "id:{base+3},phase:{phase},pass,log,msg:'ABSENT_P{phase}'"
SecRule &RESPONSE_BODY "@eq 1" "id:{base+4},phase:{phase},pass,log,msg:'PRESENT_P{phase}'"
SecRule RESPONSE_BODY "@rx ^$" "id:{base+5},phase:{phase},pass,log,msg:'EMPTY_P{phase}'"
'''
 (p/f'{action}.conf').write_text(text)
rows=[]
for media in ['text/plain','application/octet-stream']:
 for label,body in [('empty',''),('below','pear'),('at','peach'),('above','banana'),('fresh','pear')]: rows.append(f'{media}-{label}\t{media}\t{body}\n')
rows += ['selected-after-unselected\ttext/plain\tpear\n','selected-no-append\ttext/plain\t\n','unselected-no-append\tapplication/octet-stream\t\n']
(p/'inputs.tsv').write_text(''.join(rows))
# Original marker-only minimal phase5 config, without extra selectors.
(p/'minimal.conf').write_text('''SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecResponseBodyLimit 5
SecResponseBodyLimitAction Reject
SecAction "id:981501,phase:5,pass,log,msg:'P5<%{RESPONSE_BODY}>',logdata:'D5<%{RESPONSE_BODY}>'"
''')
