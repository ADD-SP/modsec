from pathlib import Path
p=Path('/tmp/t2125-evidence'); (p/'fixtures').mkdir(exist_ok=True)
variants={'omitted':'','native':'SecAuditLogFormat Native','lower':'SecAuditLogFormat native','upper':'SecAuditLogFormat NATIVE','mixed':'SecAuditLogFormat nAtIvE','quoted':'SecAuditLogFormat "Native"','directive-lower':'secauditlogformat Native','unknown':'SecAuditLogFormat Fruit','missing':'SecAuditLogFormat','extra':'SecAuditLogFormat Native fruit','unclosed':'SecAuditLogFormat "Native','json':'SecAuditLogFormat JSON','json-lower':'SecAuditLogFormat json','duplicate-native':'SecAuditLogFormat Native\nSecAuditLogFormat Native','json-native':'SecAuditLogFormat JSON\nSecAuditLogFormat Native','native-json':'SecAuditLogFormat Native\nSecAuditLogFormat JSON','native-unknown':'SecAuditLogFormat Native\nSecAuditLogFormat Fruit','off-native':'SecAuditLogFormat Native','relevant-native':'SecAuditLogFormat Native','ruleoff-native':'SecAuditLogFormat Native','off-omitted':'','relevant-omitted':'','ruleoff-omitted':''}
for name,directive in variants.items():
 audit='Off' if name.startswith('off-') else 'RelevantOnly' if name.startswith('relevant-') or name.startswith('ruleoff-') else 'On'
 engine='Off' if name.startswith('ruleoff-') else 'On'
 text=f'SecRuleEngine {engine}\nSecAuditEngine {audit}\nSecAuditLogType Serial\n'+(directive+'\n' if directive else '')+f'SecAuditLogParts AZ\nSecAuditLog {p}/destination.log\n'+'''SecRule REQUEST_HEADERS:X-Harvest "@streq apricot" "id:95861,phase:1,pass,log,msg:'apricot-one'"
SecRule REQUEST_HEADERS:X-Harvest "@streq apricot" "id:95862,phase:5,pass,log,msg:'apricot-five'"
SecRule REQUEST_METHOD "@streq OPTIONS" "id:95863,phase:1,pass,nolog"
SecRule REQUEST_URI "@streq /basket/apricot?slot=9" "id:95864,phase:1,pass,nolog"
'''
 (p/'fixtures'/f'{name}.conf').write_text(text)
(p/'inputs.tsv').write_text('basket-E.42\tapricot\n'+'basket-F.73\tmulberry\n')
