from pathlib import Path
import subprocess,sys,json,re
src,run=map(Path,sys.argv[1:])
template=(src/'rules.template').read_text()
# Exactly one physical configuration is reused by both clients, not rewritten between them.
for case in ('ordinary','labels','zero'):
    fixture=template
    if case=='labels':
        fixture=fixture.replace('pass,nolog','pass,log,msg:\'apple retained\',logdata:\'fruit data\'',1)
        fixture=fixture.replace('pass,nolog','pass,log,msg:\'pear retained\',logdata:\'method data\'',1)
    if case=='zero': fixture=fixture.replace('SecDebugLogLevel 4','SecDebugLogLevel 0')
    debug=run/'private-debug.log'
    config=run/(case+'.conf')
    config.write_text(fixture.replace('@DEBUG_PATH@',str(debug)))
    (src/(case+'.template')).write_text(fixture)
    for client in ('native','rust'):
        debug.unlink(missing_ok=True)
        debug.touch(mode=0o600)
        command=[str(run/client),str(config)]
        if client=='native': command.append(str(debug))
        result=subprocess.run(command,capture_output=True,text=True)
        if result.returncode: raise RuntimeError((command,result.returncode,result.stderr))
        (src/f'{case}.{client}.stdout').write_text(result.stdout)
        raw=debug.read_text().splitlines()
        selected=[]
        for line in raw:
            if client=='native':
                # Preserve exact native ordinary payload only. Strip time, engine prefix and URI; retain fixture tx mapping.
                if any(s in line for s in ('Executing operator','Rule returned','Starting phase')):
                    m=re.search(r'\[(fruit-tx[123])\]',line)
                    # Transaction association appears as [unique_id ...] in some builds; handled below after inspection.
                    tx=m.group(1) if m else 'unmapped'
                    payload=line.split('[4] ',1)[-1]
                    selected.append(f'{tx} {payload}')
            else:
                if any(s in line for s in ('rule_evaluated:','phase_started:','phase_finished:','message_retained:')):
                    selected.append(line)
        (src/f'{case}.{client}.diagnostics').write_text('\n'.join(selected)+'\n')
        (src/f'{case}.{client}.counts.json').write_text(json.dumps({'all_debug_lines':len(raw),'selected_lines':len(selected)},indent=2)+'\n')
        # Keep unfiltered logs only in isolated scratch; never include them in shareable bundle.
        (run/'out'/f'{case}.{client}.private-debug.log').write_text('\n'.join(raw)+'\n')
