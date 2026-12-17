from pathlib import Path
p=Path(__file__).parent
prefix='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
public=prefix+''.join(f'SecRule {s} "@streq guava" "id:{i},phase:{phase},pass,log,msg:guava,logdata:%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}"\n' for s,i,phase in [('ARGS_GET_NAMES',218390,1),('ARGS_GET_NAMES:guava',218391,1),('ARGS_POST_NAMES',218392,2),('ARGS_POST_NAMES:guava',218393,2)])
(p/'public.conf').write_text(public)
(p/'public.tsv').write_text('positive\tPOST\t/orchard?guava=gold\tguava=ripe\nnegative\tPOST\t/orchard?plum=guava\tmelon=guava\n')
rules=prefix
for i,(s,ph) in enumerate([(s,ph) for ph in [1,2] for s in ['ARGS_GET_NAMES','ARGS_GET_NAMES:kumquat','ARGS_POST_NAMES','ARGS_POST_NAMES:kumquat','ARGS_NAMES','ARGS_NAMES:kumquat','ARGS_GET_NAMES:absent','ARGS_POST_NAMES:absent']]):
 rules+=f'SecRule {s} "@streq kumquat" "id:{219100+i},phase:{ph},pass,log,msg:fruit,logdata:%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}"\n'
rules+='SecRule REQUEST_METHOD "@streq POST" "id:219120,phase:1,pass,log,msg:method,logdata:%{MATCHED_VAR_NAME}=%{MATCHED_VAR}"\n'
rules+='SecRule REQUEST_URI "@beginsWith /grove" "id:219121,phase:1,pass,log,msg:uri,logdata:%{MATCHED_VAR_NAME}=%{MATCHED_VAR}"\n'
(p/'altered.conf').write_text(rules)
(p/'altered.tsv').write_text('repeat\tPOST\t/grove?kumquat=gold&pear=green&kumquat=yellow\tkumquat=ripe&fig=purple&kumquat=sweet\nmiss\tPOST\t/grove?pear=kumquat\tfig=kumquat\nfresh\tPOST\t/grove?kumquat=one&apricot=two\tkumquat=three&date=four\nempty\tGET\t/grove?\t\nabsent\tGET\t/grove\t\nrepeat_again\tPOST\t/grove?kumquat=gold&pear=green&kumquat=yellow\tkumquat=ripe&fig=purple&kumquat=sweet\n')
