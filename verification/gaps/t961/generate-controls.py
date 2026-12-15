import pathlib,subprocess,json,sys
p=pathlib.Path('/tmp/t961-native')
cases=json.loads(sys.argv[1])
for name,old,operand,want,phase,macro in cases:
 text='SecRuleEngine On\n'
 text+=f'SecAction "id:94821,phase:1,setvar:TX.fruit={old},pass,nolog"\n'
 if macro: text+='SecAction "id:94824,phase:1,setvar:TX.step=2,pass,nolog"\n'
 text+=f'SecRule REQUEST_METHOD "@streq PUT" "id:94822,phase:1,pass,nolog,setvar:TX.fruit={operand}"\n'
 text+=f'SecRule TX:fruit "@streq {want}" "id:94823,phase:{phase},deny,status:453,msg:\'decimal-prefix\'"\n'
 (p/(name+'.rules')).write_text(text)
 result=subprocess.run([str(p/'native'),str(p/(name+'.rules'))],text=True,capture_output=True)
 (p/(name+'.out')).write_text(result.stdout+result.stderr)
 print(name,result.returncode,result.stdout,sep='\n')
