"""Fail-closed admission for the three fixed original noMatch positions."""
import hashlib
import io
import json
import tarfile
from pathlib import Path

from fruit_operator_batch import measure

ROOT = Path("/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/operators")
ARCHIVE_SHA256 = "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50"
SOURCE_SHA256 = "c5fba076e49a88c732a89be948a065cb2ad0da1cbd5998679ec24bf8608c6245"
MEMBER = "modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/noMatch.json"
SAFE = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ")


def _pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def _preflight(raw):
    """Validate a complete literal-only source payload; raises on any violation."""
    if b"\\" in raw:
        raise ValueError("raw escapes are not eligible")
    cases = json.loads(raw, object_pairs_hook=_pairs)
    if not isinstance(cases, list) or len(cases) != 3:
        raise ValueError("expected entire three-position file")
    for ordinal, case in enumerate(cases):
        if (not isinstance(case, dict) or set(case) != {"input", "param", "name", "type", "ret"}
                or case["name"] != "noMatch" or case["type"] != "op"
                or type(case["ret"]) is not int or case["ret"] not in (0, 1)
                or any(not isinstance(case[k], str) or not set(case[k]) <= SAFE
                       for k in ("input", "param"))):
            raise ValueError(f"noMatch#{ordinal}: ineligible source position")
    return cases


def admit_and_measure():
    """Preflight the entire immutable file before dispatching either producer."""
    try:
        archive = Path("/opt/modsecurity-v3.0.17.tar.gz").read_bytes()
        if hashlib.sha256(archive).hexdigest() != ARCHIVE_SHA256:
            raise ValueError("official release archive digest mismatch")
        with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tar:
            member = tar.extractfile(MEMBER)
            if member is None:
                raise ValueError("release member absent")
            released = member.read()
        path = ROOT / "noMatch.json"
        raw = path.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if digest != SOURCE_SHA256 or raw != released:
            raise ValueError("installed noMatch source differs from required release member")
        cases = _preflight(raw)
    except (OSError, ValueError, json.JSONDecodeError, tarfile.TarError) as exc:
        return {"status": "not_admitted", "reason": str(exc), "results": None}
    rel = "operators/noMatch.json"
    try:
        results = measure({rel: raw}, source_root=ROOT.parent, source_revision=ARCHIVE_SHA256,
                          include_paths={rel})
        expected_ids = {("operators", rel, ordinal) for ordinal in range(3)}
        for side in ("native", "rust"):
            rows = results[side]["rows"]
            identities = [(row.get("category"), row.get("source"), row.get("ordinal"))
                          for row in rows]
            if len(identities) != len(set(identities)) or set(identities) != expected_ids:
                raise ValueError(f"{side} producer identities are duplicate or incomplete")
        ledger = results["report"]["accounting"]["declared_case_ledger"]
        ledger_ids = [(row["identity"]["category"], row["identity"]["path"],
                       row["identity"]["ordinal"]) for row in ledger]
        if len(ledger_ids) != len(set(ledger_ids)) or set(ledger_ids) != expected_ids:
            raise ValueError("paired ledger identities are duplicate or incomplete")
    except Exception as exc:
        return {"status": "measurement_failed", "reason": str(exc), "results": None}
    temporary = results.pop("_temporary_directory", None)
    if temporary is not None:
        temporary.cleanup()
    return {"status": "admitted", "release_archive_sha256": ARCHIVE_SHA256,
            "files": {rel: {"sha256": digest, "count": len(cases)}}, "results": results}
