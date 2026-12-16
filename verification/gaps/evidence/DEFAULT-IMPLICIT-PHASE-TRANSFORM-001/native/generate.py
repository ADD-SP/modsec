from pathlib import Path
root=Path(__file__).resolve().parent
D1='SecDefaultAction "phase:1,pass,log,t:lowercase"'
D2='SecDefaultAction "phase:2,pass,log,t:lowercase"'
def rule(id, operand, key, phase='', extra=''):
    return f'SecRule REQUEST_METHOD "@streq {operand}" "id:{id},{phase}pass,log,msg:\'{key}-guava\',logdata:\'next=%{{TX.next}};raw=%{{TX.raw}};lower=%{{TX.lower}}\',setvar:TX.{key}=guava{extra}"'
minimal='SecRule REQUEST_METHOD "@streq get" "id:984831,msg:\'guava-default-next\',setvar:TX.next=guava"'
def put(name, lines): (root/'configs'/f'{name}.conf').write_text('SecRuleEngine On\n'+'\n'.join(lines)+'\n')
put('minimal', [D2,minimal])
put('explicit1',[D2,rule(984831,'get','next','phase:1,')])
put('explicit2',[D2,rule(984831,'get','next','phase:2,')])
put('raw_before',[rule(984832,'GET','raw'),D2])
put('raw_after',[D2,rule(984832,'GET','raw')])
put('lower_before',[rule(984831,'get','next'),D2])
put('same_phase_before',[rule(984831,'get','next'),D1])
put('same_phase_after',[D1,rule(984831,'get','next')])
put('phase1_final_phase2_last',[D1,D2,rule(984831,'get','next'),rule(984832,'GET','raw')])
put('phase2_first_phase1_final',[D2,D1,rule(984831,'get','next'),rule(984832,'GET','raw')])
put('neighbors',[
 rule(984840,'GET','before','phase:1,',',t:none'),D2,
 rule(984831,'get','next'),rule(984832,'GET','raw'),rule(984833,'get','lower','phase:2,'),
 rule(984841,'GET','after','phase:1,',',t:none')])
put('explicit2_late_default',[rule(984831,'get','next','phase:2,'),D2])
put('reset_explicit1',[D1,rule(984842,'GET','reset','phase:1,',',t:none')])
put('chain_phase1',[
 rule(984850,'GET','before','phase:1,',',chain'),D2,
 'SecRule REQUEST_METHOD "@streq GET" "setvar:TX.chain=guava"',
 rule(984851,'GET','neighbor')])
put('chain_phase2',[
 rule(984850,'get','before','phase:2,',',chain'),D2,
 'SecRule REQUEST_METHOD "@streq get" "setvar:TX.chain=guava"',
 rule(984851,'GET','neighbor')])
(root/'inputs.tsv').write_text('sequence\tmethod\turi\tversion\n1\tGET\t/fruit\t1.1\n2\tHEAD\t/fruit\t1.1\n3\tGET\t/fruit\t1.1\n')
