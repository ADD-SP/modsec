from pathlib import Path
p=Path(__file__).parent
cases={
'baseline':('', '', '', ''),
'update_after':('', '', '', 't:lowercase'),
'update_before':('', 't:lowercase', '', ''),
'original_upper_update_lower':('', '', 't:uppercase', 't:lowercase'),
'default_upper_update_lower':('t:uppercase', '', '', 't:lowercase'),
'default_lower_original_upper_update_lower':('t:lowercase', '', 't:uppercase', 't:lowercase'),
'original_upper_update_reset_lower':('', '', 't:uppercase', 't:none,t:lowercase'),
'default_upper_update_reset_lower':('t:uppercase', '', '', 't:none,t:lowercase'),
'original_upper_update_lower_reset':('', '', 't:uppercase', 't:lowercase,t:none'),
'default_lower_original_reset_upper_update_lower':('t:lowercase', '', 't:none,t:uppercase', 't:lowercase'),
'update_twice_lower_upper':('', '', '', ['t:lowercase','t:uppercase']),
'update_twice_upper_lower':('', '', '', ['t:uppercase','t:lowercase']),
'update_twice_lower_reset':('', '', '', ['t:lowercase','t:none']),
'update_twice_reset_lower':('', '', 't:uppercase', ['t:none','t:lowercase']),
'default_upper_update_reset':('t:uppercase', '', '', 't:none'),
'original_upper_update_twice_lower_reset':('', '', 't:uppercase', ['t:lowercase','t:none']),
'original_lower_update_reset':('', '', 't:lowercase', 't:none'),
'missing_id':('', '', '', 'missing'),
'unknown_after':('', '', '', 't:fruitUnknown'),
'unknown_before':('', 't:fruitUnknown', '', ''),
}
for name,(default,before,original,after) in cases.items():
 for target in ['apple','APPLE','Apple']:
  lines=['SecRuleEngine On','SecDefaultAction "phase:1,pass,log'+(','+default if default else '')+'"']
  if before: lines += [f'SecRuleUpdateActionById 96401 "{before}"']
  actions="id:96401,phase:1,pass,log,msg:'fruit=%{MATCHED_VAR}',logdata:'value=%{MATCHED_VAR}',setvar:'tx.fruit_label=ripe'"+(','+original if original else '')
  lines += [f'SecRule REQUEST_HEADERS:X-Fruit "@streq {target}" "{actions}"']
  if after:
   for update in (after if isinstance(after,list) else [after]):
    lines += [f'SecRuleUpdateActionById {96499 if update=="missing" else 96401} "{update if update!="missing" else "t:lowercase"}"']
  lines += ['SecRule TX:fruit_label "@streq ripe" "id:96402,phase:1,pass,log,t:none,msg:\'downstream=%{TX.fruit_label}\',logdata:\'label=%{TX.fruit_label}\'"']
  (p/f'{name}__{target}.conf').write_text('\n'.join(lines)+'\n')
