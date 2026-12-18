"""Configured Serial/Concurrent check with private, inert transactions only."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from compare import normalized, controls

controls()
output = Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, TZ=":UTC", LC_ALL="C")
for kind in ["Serial", "Concurrent"]:
    for parts in ["default", "ABIJDEFHZ", "ABFZ"]:
        observations = []
        for side, binary in zip(["native", "rust"], sys.argv[2:4]):
            with tempfile.TemporaryDirectory(prefix="json-audit-garden-") as tmp:
                root = Path(tmp)
                config = (f"SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType {kind}\n"
                          "SecAuditLogFormat JSON\nSecRequestBodyAccess On\n"
                          "SecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n"
                          f"SecAuditLog {root / 'audit.log'}\n"
                          f"SecAuditLogStorageDir {root / 'records'}\n")
                if parts != "default":
                    config += f"SecAuditLogParts {parts}\n"
                conf = root / "garden.conf"
                conf.write_text(config)
                result = subprocess.run([binary, str(conf), str(root)], capture_output=True, env=env)
                prefix = output / f"{kind}-{parts}-{side}"
                prefix.with_suffix(".receipt").write_bytes(result.stdout + result.stderr)
                prefix.with_suffix(".conf").write_text(config)
                assert result.returncode == 0 and not result.stderr, result
                for phase in ["headers", "request_body", "response_headers", "response_body", "logging"]:
                    expected = "1" if side == "native" else "Continue"
                    assert len(re.findall(rf"\b{phase}={expected}\b", result.stdout.decode())) == 2
                records = []
                if kind == "Serial":
                    records = (root / "audit.log").read_bytes().splitlines()
                else:
                    for row in (root / "audit.log").read_text().splitlines():
                        path, zero, size, digest = row.split()[-4:]
                        assert zero == "0"
                        record = Path(path).read_bytes()
                        assert len(record) == int(size.removesuffix(".000000"))
                        assert digest == "md5:" + hashlib.md5(record).hexdigest()
                        records.append(record)
                assert len(records) == 2
                assert [json.loads(r)["transaction"]["unique_id"] for r in records] == ["apple", "pear"]
                assert len({json.loads(r)["transaction"]["server_id"] for r in records}) == 1
                raw = b"\n".join(records) + b"\n"
                prefix.with_suffix(".records").write_bytes(
                    re.sub(rb'"server_id":"[^"]*"', b'"server_id":"REDACTED_DEPLOYMENT"', raw))
                observations.append([normalized(r) for r in records])
        assert observations[0] == observations[1], (kind, parts)
print("PASS 6 configured pairs, transaction/phase association and Concurrent index lengths/digests")
