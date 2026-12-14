#!/usr/bin/env python3
"""Generate an explicit, ordered ModSecurity include profile for local CRS tests."""
import argparse
from pathlib import Path

RULES = [
    "REQUEST-901-INITIALIZATION.conf", "REQUEST-905-COMMON-EXCEPTIONS.conf",
    "REQUEST-911-METHOD-ENFORCEMENT.conf", "REQUEST-913-SCANNER-DETECTION.conf",
    "REQUEST-920-PROTOCOL-ENFORCEMENT.conf", "REQUEST-921-PROTOCOL-ATTACK.conf",
    "REQUEST-922-MULTIPART-ATTACK.conf", "REQUEST-930-APPLICATION-ATTACK-LFI.conf",
    "REQUEST-931-APPLICATION-ATTACK-RFI.conf", "REQUEST-932-APPLICATION-ATTACK-RCE.conf",
    "REQUEST-933-APPLICATION-ATTACK-PHP.conf", "REQUEST-934-APPLICATION-ATTACK-GENERIC.conf",
    "REQUEST-941-APPLICATION-ATTACK-XSS.conf", "REQUEST-942-APPLICATION-ATTACK-SQLI.conf",
    "REQUEST-943-APPLICATION-ATTACK-SESSION-FIXATION.conf", "REQUEST-944-APPLICATION-ATTACK-JAVA.conf",
    "REQUEST-949-BLOCKING-EVALUATION.conf", "REQUEST-999-COMMON-EXCEPTIONS-AFTER.conf",
    "RESPONSE-950-DATA-LEAKAGES.conf", "RESPONSE-951-DATA-LEAKAGES-SQL.conf",
    "RESPONSE-952-DATA-LEAKAGES-JAVA.conf", "RESPONSE-953-DATA-LEAKAGES-PHP.conf",
    "RESPONSE-954-DATA-LEAKAGES-IIS.conf", "RESPONSE-955-WEB-SHELLS.conf",
    "RESPONSE-956-DATA-LEAKAGES-RUBY.conf", "RESPONSE-959-BLOCKING-EVALUATION.conf",
    "RESPONSE-980-CORRELATION.conf",
]
def write_profile(crs, output):
    setup=crs/'crs-setup.conf.example'; rules=crs/'rules'
    missing=[str(x) for x in [setup,*[rules/n for n in RULES]] if not x.is_file()]
    if missing: raise FileNotFoundError('missing profile inputs: '+', '.join(missing))
    output.write_text('\n'.join([f'Include {setup}',*[f'Include {rules/n}' for n in RULES]])+'\n')
    print(f'profile={output} setup={setup} rules={len(RULES)}')
def main():
    p=argparse.ArgumentParser(); p.add_argument('crs',type=Path); p.add_argument('output',type=Path); a=p.parse_args()
    write_profile(a.crs,a.output)
if __name__=='__main__': main()
