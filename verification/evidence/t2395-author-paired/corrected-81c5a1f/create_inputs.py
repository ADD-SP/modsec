from pathlib import Path
import sys,json
r=Path(sys.argv[1]); (r/'inputs/request.txt').write_bytes(b'apple pear'); (r/'inputs/response.txt').write_bytes(b'mango plum'); (r/'inputs/empty.txt').write_bytes(b'')
cases=[('both','ACEZ','On','On','full',False),('empty','ACEZ','On','On','empty',False),('absent','ACEZ','On','On','absent',False),('request','ACZ','On','On','full',False),('response','AEZ','On','On','full',False),('neither','AZ','On','On','full',False),('off','ACEZ','Off','Off','full',False),('reqoff','ACEZ','Off','On','full',False),('rspoff','ACEZ','On','Off','full',False),('partial','ACEZ','On','On','full',True),('canonical','AECZ','On','On','full',False)]
rows=[]
for name,parts,req,rsp,body,partial in cases:
 p=r/'inputs'/f'{name}.conf'
 cfg=f'''SecRuleEngine On
SecAuditEngine On
SecAuditLogType Serial
SecAuditLogFormat Native
SecAuditLog {r}/native-{name}.log
SecAuditLogParts {parts}
SecRequestBodyAccess {req}
SecResponseBodyAccess {rsp}
SecResponseBodyMimeType text/plain
'''
 if partial: cfg+='SecRequestBodyLimit 5\nSecRequestBodyLimitAction ProcessPartial\nSecResponseBodyLimit 5\nSecResponseBodyLimitAction ProcessPartial\n'
 cfg+='SecAction "id:239501,phase:1,pass,log,msg:\'fruit-start\'"\nSecRule REQUEST_BODY "@contains apple" "id:239502,phase:2,pass,log,msg:\'apple-seen\'"\nSecRule RESPONSE_BODY "@contains mango" "id:239504,phase:4,pass,log,msg:\'mango-seen\'"\n'
 p.write_text(cfg); rows.append([name,str(p),body])
(r/'inputs/cases.tsv').write_text(''.join('\t'.join(x)+'\n' for x in rows))
