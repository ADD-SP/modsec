#!/usr/bin/env python3
"""Build/verify source-only provenance for the offline CRS initial profile."""
import argparse
import hashlib
import json
import re
from pathlib import Path
import profile as generated

HARNESS = ("tests/regression/README.md", "tests/regression/conftest.py", "tests/regression/config.ini")
SETTINGS = {"blocking_paranoia_level":"4","crs_validate_utf8_encoding":"1","arg_name_length":"100","arg_length":"400","total_arg_length":"64000","max_num_args":"255","max_file_size":"64100","combined_file_sizes":"65535"}

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def validate_order(observed, expected):
    if list(observed) != list(expected):
        raise ValueError("ordered include profile differs from expected source order")

def validate_profile_text(profile_text, crs, expected):
    """Validate an observed generated-profile document, not merely generator constants."""
    ordered = []
    for line in profile_text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if not line.startswith("Include "):
            raise ValueError(f"unsupported generated profile directive: {line}")
        target = Path(line[len("Include "):])
        try:
            ordered.append(str(target.resolve().relative_to(crs)))
        except ValueError as exc:
            raise ValueError("profile include escapes source root") from exc
    validate_order(ordered, expected)
    return ordered

def read_harness(crs):
    paths = {name: crs / name for name in HARNESS}
    missing = [name for name, path in paths.items() if not path.is_file()]
    if missing:
        raise FileNotFoundError("missing official harness metadata: " + ", ".join(missing))
    readme = paths[HARNESS[0]].read_text()
    match = re.search(r'SecAction\s+"id:900005,(.*?)"', readme, re.S)
    if not match:
        raise ValueError("README lacks documented SecAction 900005")
    body = match.group(1).replace("\\\n", "").replace("\\", "")
    actual = dict(re.findall(r"setvar:tx\.([a-z0-9_]+)=([0-9]+)", body))
    if actual != SETTINGS:
        raise ValueError("documented 900005 settings differ from expected schema")
    conftest = paths[HARNESS[1]].read_text()
    if not re.search(r"config.*default.*modsec2-apache|default.*modsec2-apache", conftest, re.I | re.S):
        raise ValueError("unexpected FTW config default in conftest.py")
    config = paths[HARNESS[2]].read_text()
    section = re.search(r"(?ms)^\[modsec3-nginx\]\s*\n(.*?)(?=^\[|\Z)", config)
    if not section:
        raise ValueError("missing selected modsec3-nginx harness section")
    log = re.search(r"(?m)^\s*log_location_linux\s*=\s*(\S+)\s*$", section.group(1))
    if not log or log.group(1) != "tests/logs/modsec3-nginx/error.log":
        raise ValueError("unexpected or incomplete modsec3-nginx log configuration")
    engine = re.search(r"ctl:ruleEngine=([A-Za-z]+)", body)
    if not engine:
        raise ValueError("README 900005 lacks documented ruleEngine setting")
    if engine.group(1) != "DetectionOnly":
        raise ValueError("unsupported documented ruleEngine setting")
    removed = re.search(r"ctl:ruleRemoveById=([0-9]+)", body)
    if not removed:
        raise ValueError("README 900005 lacks documented ruleRemoveById setting")
    return {**actual, "rule_engine":engine.group(1), "rule_remove_by_id":removed.group(1)}, log.group(1)

def create(crs, output, version="4.31.0", *, observed_order=None):
    if version != "4.31.0":
        raise ValueError(f"expected CRS 4.31.0, got {version}")
    crs = crs.resolve()
    setup = crs / "crs-setup.conf.example"
    if not setup.is_file():
        raise FileNotFoundError(f"missing setup source: {setup}")
    initial_settings, log_path = read_harness(crs)
    p = output.parent / "generated-load-profile.conf"
    generated.write_profile(crs, p)
    expected = ["crs-setup.conf.example", *[f"rules/{n}" for n in generated.RULES]]
    generated_text = p.read_text()
    ordered = validate_profile_text(generated_text, crs, expected)
    # Optional observed_order is retained for callers that already have parsed paths.
    if observed_order is not None:
        validate_order(observed_order, expected)
    harness = {x: sha(crs / x) for x in HARNESS}
    manifest = {
      "schema":"crs-offline-initial-profile-v1", "crs_version":"4.31.0",
      "upstream_commit":"af4996c059bb1bdfc269f685b5c816d33027f242",
      "source_root":str(crs), "profile_generator":"verification/crs_offline/profile.py",
      "generated_profile_sha256":sha(p), "ordered_includes":ordered,
      "sources":{"crs-setup.conf.example":sha(setup), **{f"rules/{n}":sha(crs/"rules"/n) for n in generated.RULES}},
      "official_harness_configuration":{
        "provenance":"README.md documents SecAction 900005; conftest.py defaults to modsec2-apache; this manifest explicitly selects config.ini's modsec3-nginx section.",
        "source_sha256":harness, "selected_profile":"modsec3-nginx (explicitly selected; upstream FTW default is modsec2-apache)",
        "log_location_linux":log_path, "initial_settings":initial_settings, "source_rule_id":"900005",
        "harness_setup_injection":"README documents adding this action to crs-setup.conf; presence/application in installed setup unavailable and not inferred"},
      "generated_load_profile_difference":"Generated profile includes setup example then 27 ordered rule files. Harness documents DetectionOnly and SecAction 900005 tuning, but does not establish these are applied in generated profile.",
      "availability":"Installed engine runtime setup/configuration not independently queried; effective applied settings unavailable. Fail closed for claims of applied state."}
    output.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("crs",type=Path); parser.add_argument("output",type=Path)
    parser.add_argument("--version",default="4.31.0"); args=parser.parse_args()
    create(args.crs,args.output,args.version)

if __name__ == "__main__":
    main()
