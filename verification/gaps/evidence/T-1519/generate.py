from pathlib import Path
root=Path(__file__).resolve().parent/'fixtures'
root.mkdir(exist_ok=True)
for encoding,label in [('ascii','kiwi'),('utf8','🥝李')]:
 for ending,nl in [('lf','\n'),('crlf','\r\n')]:
  prefix='SecRuleEngine On'+nl
  rule='SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:\''+label
  terminal=prefix+rule+'"'
  valid=prefix+rule+'\'"'
  # Existing public bounded categories only. Following-label control is valid and independent.
  configs={'eof':terminal, 'newline':terminal+nl, 'valid':valid,
           'following':valid+nl+'SecRule REQUEST_METHOD "@streq GET" "id:98642,phase:1,pass,log,msg:\'next-pear\'"'}
  for suffix,text in configs.items():
   (root/f'{encoding}-{ending}-{suffix}.conf').write_bytes(text.encode('utf-8'))
