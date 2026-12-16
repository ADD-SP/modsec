"""Narrow admission for five immutable v3.0.17 string-operator unit files."""
import hashlib
import json
import tarfile
from pathlib import Path

from fruit_operator_batch import measure

ROOT = Path("/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/operators")
ARCHIVE_SHA256 = "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50"
NAMES = ("beginsWith", "streq", "strmatch", "within", "unconditionalMatch")
SAFE = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ")


def admit_and_measure():
    """Admit all and only the named complete files; never partially measure."""
    snapshots = {}
    manifest = {}
    try:
        archive = Path("/opt/modsecurity-v3.0.17.tar.gz").read_bytes()
        if hashlib.sha256(archive).hexdigest() != ARCHIVE_SHA256:
            raise ValueError("official release archive digest mismatch")
        import io
        with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tar:
            release_members = {}
            for name in NAMES:
                member = tar.extractfile(f"modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/{name}.json")
                if member is None:
                    raise ValueError(f"release member absent: {name}")
                release_members[name] = member.read()
        for name in NAMES:
            path = ROOT / f"{name}.json"
            raw = path.read_bytes()
            if raw != release_members[name]:
                raise ValueError(f"installed source differs from release member: {name}")
            cases = json.loads(raw)
            if not isinstance(cases, list) or not cases:
                raise ValueError(f"{name}: expected nonempty complete array")
            for pos, case in enumerate(cases):
                if (not isinstance(case, dict) or set(case) != {"input", "param", "name", "type", "ret"}
                    or case["name"] != name or case["type"] != "op"
                    or type(case["ret"]) is not int or case["ret"] not in (0, 1)
                    or any(not isinstance(case[k], str) or not set(case[k]) <= SAFE for k in ("input", "param"))):
                    raise ValueError(f"{name}#{pos}: ineligible source position")
            rel = f"operators/{name}.json"
            snapshots[rel] = raw
            manifest[rel] = {"sha256": hashlib.sha256(raw).hexdigest(), "count": len(cases)}
        if sum(x["count"] for x in manifest.values()) != 28:
            raise ValueError("unexpected complete-file position count")
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        return {"status": "not_admitted", "reason": str(exc), "results": None}
    scoped_paths = {f"operators/{name}.json" for name in NAMES}
    results = measure(snapshots, source_root=ROOT.parent, source_revision=ARCHIVE_SHA256,
                      include_paths=scoped_paths)
    results.pop("_temporary_directory", None).cleanup()
    return {"status": "admitted", "release_archive_sha256": ARCHIVE_SHA256,
            "files": manifest, "results": results}
