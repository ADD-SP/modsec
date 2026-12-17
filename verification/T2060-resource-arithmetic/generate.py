from pathlib import Path
cases = [
("simple", "5", "+2", "-1", []),
("decimal_prefix", "5pears", "+2plums", "-1pear", []),
("nonnumeric", "plum", "+2", "-1", []),
("empty", "%{TX.missing}", "+2", "-1", []),
("absent", None, "+2", "-1", []),
("tx_operand", "5", "+%{TX.step}", "-%{TX.step}", ["setvar:tx.step=2"]),
("expanded_plain_plus", "5", "%{TX.signed}", "%{TX.signed}", ["setvar:tx.signed=%{TX.missing}+2"]),
("negative_result", "1", "-2", "+1", []),
("empty_operand", "5", "+", "-", []),
]
for name, seed, plus, minus, setup in cases:
    lines = ["SecRuleEngine On"]
    def rule(target, op, rid, acts):
        lines.append(f'SecRule {target} "{op}" "id:{rid},phase:1,pass,log,{acts}"')
    rule("REQUEST_METHOD", "!@streq HEAD", 206001, "initcol:resource=apple,msg:'bind apple'")
    rule("REQUEST_METHOD", "@streq HEAD", 206002, "initcol:resource=pear,msg:'bind pear'")
    for i, action in enumerate(setup):
        lines.append(f'SecAction "id:{206010+i},phase:1,pass,nolog,{action}"')
    if seed is not None:
        rule("REQUEST_METHOD", "@streq POST", 206020, f"setvar:resource.fruit={seed},msg:'seed',logdata:'assignment=%{{RESOURCE:fruit}}'")
    rule("REQUEST_METHOD", "@streq PUT", 206021, f"setvar:resource.fruit={plus},msg:'plus',logdata:'assignment=%{{RESOURCE:fruit}}'")
    rule("REQUEST_METHOD", "@streq PATCH", 206022, f"setvar:resource.fruit={minus},msg:'minus',logdata:'assignment=%{{RESOURCE:fruit}}'")
    lines.append('SecAction "id:206030,phase:1,pass,log,msg:\'later\',logdata:\'value=%{RESOURCE:fruit};missing=%{RESOURCE:missing}\'"')
    values = ["", "0", "1", "2", "3", "4", "5", "6", "7", "-1", "+2", "plum", "5pears", "+2plums", "-1pear", "-2", "+1", "+", "-"]
    for i, value in enumerate(values):
        operand = value if value else "''"
        rule("RESOURCE:fruit", "@streq "+operand, 206100+i, f"msg:'string {value}',logdata:'value=%{{RESOURCE:fruit}}'")
    for i, value in enumerate(["-1","0","1","2","3","4","5","6","7"]):
        rule("RESOURCE:fruit", "@eq "+value, 206200+i, f"msg:'numeric {value}',logdata:'value=%{{RESOURCE:fruit}}'")
    Path("cases",name+".conf").write_text("\n".join(lines)+"\n")

# Additional normal phase and action-order controls from the exact simple rules.
base = Path("cases/simple.conf").read_text()
Path("cases/phase2.conf").write_text(base.replace('id:206021,phase:1', 'id:206021,phase:2').replace('id:206022,phase:1', 'id:206022,phase:2') + 'SecAction "id:206300,phase:2,pass,log,msg:\'phase2 later\',logdata:\'value=%{RESOURCE:fruit}\'"' + "\n")
Path("cases/later_assignment.conf").write_text(base + 'SecRule REQUEST_METHOD "@streq PUT" "id:206301,phase:1,pass,log,setvar:resource.fruit=9,msg:\'overwrite\',logdata:\'value=%{RESOURCE:fruit}\'"\n' + 'SecAction "id:206302,phase:1,pass,log,msg:\'final\',logdata:\'value=%{RESOURCE:fruit}\'"\n')
Path("cases/same_action_bind.conf").write_text(base.replace('initcol:resource=apple,msg:', 'initcol:resource=apple,setvar:resource.plum=4,msg:') + 'SecAction "id:206303,phase:1,pass,log,msg:\'same action control\',logdata:\'plum=%{RESOURCE:plum}\'"\n')
