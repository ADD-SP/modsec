from pathlib import Path
p=Path(__file__).parent
r=(p/'client.rs').read_text().replace('Engine,Request,Header,Argument','Engine,Request,Header')
r=r[:r.index(' let explicit=')]+ '}\n'
r=r.replace(' println!("STATUS {} p2', ' println!("STATUS {} p2')
pos=r.index(' for (names,args)')
r=r[:pos]+''' println!("STATUS {} p3 {:?}",c[0],tx.process_response_headers());
 println!("STATUS {} p4 {:?}",c[0],tx.process_response_body());
 println!("STATUS {} p5 {:?}",c[0],tx.process_logging());
 for m in tx.messages(){println!("MSG\\t{}\\tfinal\\t{}\\t{}\\t{}",c[0],m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 for key in ["qn","qv","fn","fv"] {println!("TX {} {} {:?}",c[0],key,tx.tx_get(key).unwrap().map(hex));}
'''+r[pos:]
r=r.replace(' println!("HOST {} {} {:?}",',' assert!(n.as_ref().is_none_or(|v|v.iter().all(|x|x.key.is_none())));\n println!("HOST {} {} {:?}",')
(p/'client.rs').write_text(r)
c=(p/'client.cpp').read_text();pos=c.index('\n }\n}')
c=c[:pos]+'''
 std::cout<<"STATUS "<<c[0]<<" p3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\\n";
 std::cout<<"STATUS "<<c[0]<<" p4 "<<tx.processResponseBody()<<"\\n";
 std::cout<<"STATUS "<<c[0]<<" p5 "<<tx.processLogging()<<"\\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\\t"<<c[0]<<"\\tfinal\\t"<<m.m_rule.m_ruleId<<"\\t"<<hex(m.m_message)<<"\\t"<<hex(m.m_data)<<"\\n";
'''+c[pos:];(p/'client.cpp').write_text(c)
setup='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
def rule(t,op,id,phase,extra=''):
 return f'SecRule {t} "@streq {op}" "id:{id},phase:{phase},pass,log,msg:fruit,logdata:%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}{extra}"\n'
# Exactly the original four-rule public #1061 text, not the altered msg labels.
public=setup
for t,id,ph in [('ARGS_GET_NAMES',218390,1),('ARGS_GET_NAMES:guava',218391,1),('ARGS_POST_NAMES',218392,2),('ARGS_POST_NAMES:guava',218393,2)]:
 public+=rule(t,'guava',id,ph).replace('msg:fruit','msg:guava')
(p/'original1061.conf').write_text(public)
(p/'original1061.tsv').write_text('positive\tPOST\t/orchard?guava=gold\tguava=ripe\nnegative\tPOST\t/orchard?plum=guava\tmelon=guava\n')
# Reconstructed from public #1063 four-rule reduction: complete original action bytes unavailable.
reduced=setup
for t,fruit,prefix,id,ph in [('ARGS_GET_NAMES','kumquat','q',221610,1),('ARGS_POST_NAMES','sapote','f',221620,2)]:
 reduced+=rule(t,fruit,id,ph,f',t:none,t:lowercase,setvar:tx.{prefix}n=%{{MATCHED_VAR_NAME}},setvar:tx.{prefix}v=%{{MATCHED_VAR}}')
 reduced+=rule('TX:'+prefix+'n','ARGS_'+('GET' if ph==1 else 'POST')+'_NAMES:'+('Kumquat' if ph==1 else 'Sapote'),id+1,ph)
 # Witness operator must match both identities so data difference observable, as published observed record.
 reduced=reduced.replace('"@streq ARGS_'+('GET' if ph==1 else 'POST')+'_NAMES:'+('Kumquat' if ph==1 else 'Sapote')+'"','"@rx ."')
(p/'reduced1063.conf').write_text(reduced)
(p/'reduced1063.tsv').write_text('positive\tPOST\t/grove?Kumquat=gold\tSapote=ripe\nnegative\tPOST\t/grove?Pear=Kumquat\tFig=Sapote\n')
matrix=reduced
for t,fruit,original,id,ph in [('ARGS_GET_NAMES','kumquat','Kumquat',222010,1),('ARGS_POST_NAMES','sapote','Sapote',222020,2)]:
 matrix+=rule(t+':'+original,fruit,id,ph,',t:none,t:lowercase')
 matrix+=rule(t,original,id+1,ph,',t:none')
 matrix+=rule(t,'mango',id+2,ph,',t:none,t:lowercase')
matrix+=rule('REQUEST_METHOD','POST',222001,1)+rule('REQUEST_URI','/grove?Kumquat=gold',222002,1)
for key,id,ph in [('qn',222030,3),('fn',222031,3),('qv',222032,5),('fv',222033,5)]:
 matrix+=f'SecRule TX:{key} "@rx ." "id:{id},phase:{ph},pass,log,msg:fruit,logdata:%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}"\n'
(p/'matrix.conf').write_text(matrix)
cases=[('positive','POST','/grove?Pear=amber&Kumquat=gold&Kumquat=sweet','Sapote=ripe&Fig=dry&Sapote=soft'),('negative','POST','/grove?Pear=Kumquat&Fig=kumquat','Plum=Sapote&Melon=sapote'),('equals-first-upper','POST','/grove?KUMQUAT=one&Kumquat=two&kumquat=three','SAPOTE=one&Sapote=two&sapote=three'),('equals-first-lower','POST','/grove?kumquat=three&Kumquat=two&KUMQUAT=one','sapote=three&Sapote=two&SAPOTE=one'),('empty-name','POST','/grove?=kumquat',' =sapote'),('empty-values','POST','/grove?Kumquat=','Sapote='),('absent','GET','/grove',''),('empty','POST','/grove?',''),('altered','POST','/grove?Mango=one','Mango=two'),('positive-again','POST','/grove?Kumquat=gold','Sapote=ripe')]
(p/'matrix.tsv').write_text(''.join('\t'.join(c)+'\n' for c in cases))
