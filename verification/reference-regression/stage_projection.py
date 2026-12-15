"""Conservative projection for explicitly paired native/Rust stage records."""

import re

IDENTITY = ("suite", "revision", "root", "relative_path", "source_sha256", "ordinal", "base", "stage", "transaction")
# This first projection intentionally supports only a closed synthetic KAT schema.
# Extending the schema requires an explicit field contract and corresponding tests.
ACTUAL_SCHEMA = {"status": frozenset(("apple", "banana", "orange"))}


def _stage(record, section, identity):
    parent = record.get(section)
    if not isinstance(parent, dict):
        return None
    stages = parent.get("stages")
    if not isinstance(stages, list):
        return None
    matches = [item for item in stages if isinstance(item, dict) and
               type(item.get("stage")) is str and item.get("stage") == identity.get("stage") and
               type(item.get("transaction")) is str and item.get("transaction") == identity.get("transaction")]
    return matches[0] if len(matches) == 1 else None


def project_pair(native, rust, declaration, fields):
    """Report one declared correspondence; never infer pairing from assertions."""
    if not all(isinstance(x, dict) for x in (native, rust, declaration)):
        raise ValueError("records_and_declaration_must_be_objects")
    if (not isinstance(fields, list) or not fields or
            any(type(x) is not str or x not in ACTUAL_SCHEMA for x in fields) or len(set(fields)) != len(fields)):
        raise ValueError("fields_must_be_nonempty_unique_supported_schema_list")
    # The manifest is the sole authority for producer-specific ordinal and
    # stage-name translation.  In particular, never normalize a producer's
    # ordinal by guessing whether it started at zero or one.
    identity = {key: declaration.get(key) for key in IDENTITY}
    valid = (all(type(identity[k]) is str and identity[k] for k in
                 ("suite", "revision", "root", "relative_path", "source_sha256", "base", "stage", "transaction"))
              and type(identity["ordinal"]) is int and identity["ordinal"] >= 0
              and bool(re.fullmatch(r"[0-9a-f]{64}", identity["source_sha256"]))
              and not identity["relative_path"].startswith("/")
              and all(part not in ("", ".", "..") for part in identity["relative_path"].split("/")))
    # Each record must independently claim precisely the declared source identity.
    def source(record):
        return {key: record.get(key) for key in IDENTITY if key not in ("stage", "transaction")}
    src_keys = tuple(k for k in IDENTITY if k not in ("stage", "transaction"))
    def strict_source_matches(record):
        # Python considers True == 1; identity correspondence requires exact JSON types.
        return all(type(record.get(key)) is type(identity[key]) and record.get(key) == identity[key]
                   for key in src_keys)

    def binding_matches(record, side):
        binding = declaration.get("bindings", {}).get(side) if isinstance(declaration.get("bindings"), dict) else None
        if not isinstance(binding, dict):
            return False
        ordinal = binding.get("ordinal")
        stage = binding.get("stage")
        if type(ordinal) is not int or ordinal < 0 or type(stage) is not str:
            return False
        return type(record.get("ordinal")) is int and record.get("ordinal") == ordinal and stage == identity["stage"]

    correspondence = (valid and strict_source_matches(native) and strict_source_matches(rust)
                      and binding_matches(native, "native") and binding_matches(rust, "rust"))
    ns, rs = _stage(native, "observation", {**identity, "stage": declaration.get("bindings", {}).get("native", {}).get("stage") if isinstance(declaration.get("bindings"), dict) and isinstance(declaration.get("bindings", {}).get("native"), dict) else None,
                                                  "transaction": declaration.get("bindings", {}).get("native", {}).get("transaction") if isinstance(declaration.get("bindings"), dict) and isinstance(declaration.get("bindings", {}).get("native"), dict) else None}), _stage(rust, "actual", {**identity, "stage": declaration.get("bindings", {}).get("rust", {}).get("stage") if isinstance(declaration.get("bindings"), dict) and isinstance(declaration.get("bindings", {}).get("rust"), dict) else None,
                                                  "transaction": declaration.get("bindings", {}).get("rust", {}).get("transaction") if isinstance(declaration.get("bindings"), dict) and isinstance(declaration.get("bindings", {}).get("rust"), dict) else None})
    correspondence = correspondence and ns is not None and rs is not None
    reliability = ("reliable" if correspondence and native.get("reliability") == "reliable"
                   and rust.get("reliability") == "reliable" else "unavailable_or_unreliable")
    comparisons = []
    for field in fields:
        a = ns.get(field) if ns else None
        b = rs.get(field) if rs else None
        if reliability != "reliable":
            result = "not_comparable"
        elif not ns or not rs or field not in ns or field not in rs:
            result = "invalid_or_missing"
        elif (type(a) is not str or type(b) is not str or
              a not in ACTUAL_SCHEMA[field] or b not in ACTUAL_SCHEMA[field]):
            result = "invalid_or_missing"
        else:
            result = "equal" if a == b else "different"
        comparisons.append({"field": field, "native": a, "rust": b, "disposition": result})
    return {"mapping": {"identity": identity, "one_to_one": bool(correspondence), "reliability": reliability},
            "native": {"raw_reference": native.get("raw_reference"), "original": native.get("original", native), "assertion": native.get("assertion"), "record": native},
            "rust": {"raw_reference": rust.get("raw_reference"), "original": rust.get("original", rust), "assertion": rust.get("assertion"), "record": rust},
            "actual_fields": comparisons}
