"""Conservative projection for explicitly paired native/Rust stage records."""

import re

IDENTITY = ("suite", "revision", "root", "relative_path", "source_sha256", "ordinal", "base", "stage", "transaction")
# This first projection intentionally supports only a closed synthetic KAT schema.
# Extending the schema requires an explicit field contract and corresponding tests.
ACTUAL_SCHEMA = {"status": frozenset(("apple", "banana", "orange")),
                 "intervention": frozenset((True, False)),
                 "message_count": None,
                 "outcome": None, "host_effect": None,
                 "rust_result": None,
                 "native_phase_return": frozenset((1,)),
                 "rule_id": None, "message": None, "logdata": None, "tags": None, "messages": None}
ACTUAL_TYPES = {"status": (str, int), "intervention": (bool,), "message_count": (int,),
                "outcome": (str,), "host_effect": (str,), "rust_result": (str,),
                "native_phase_return": (int,), "message": (str,), "logdata": (str,),
                "tags": (list,), "messages": (list,), "rule_id": (int,)}

NATIVE_BATCH_SCHEMA = "modsec-reference-run-batch/v1"
RUST_BATCH_SCHEMA = "modsec-rust-reference-run-batch/v1"


def adapt_rust_batch(record, manifest):
    """Project a run_rust_batch.py row only under an explicit producer binding."""
    if not isinstance(record, dict) or not isinstance(manifest, dict):
        raise ValueError("record_and_manifest_must_be_objects")
    if manifest.get("producer_schema") != RUST_BATCH_SCHEMA:
        raise ValueError("unsupported_rust_producer_schema")
    required = (("root", "root"), ("path", "relative_path"),
                ("source_file_sha256", "source_sha256"), ("ordinal", "ordinal"))
    if any(type(record.get(src)) is not type(manifest.get(dst)) or record.get(src) != manifest.get(dst)
           for src, dst in required):
        raise ValueError("rust_source_attestation_mismatch")
    stages = record.get("actual", {}).get("stages") if isinstance(record.get("actual"), dict) else None
    if not isinstance(stages, list):
        stages = []
    bindings = manifest.get("stage_bindings")
    if not isinstance(bindings, list):
        raise ValueError("stage_bindings_must_be_list")
    projected = []
    for binding in bindings:
        if (not isinstance(binding, dict) or type(binding.get("source_index")) is not int
                or type(binding.get("source_stage")) is not str or type(binding.get("stage")) is not str
                or type(binding.get("transaction")) is not str):
            raise ValueError("invalid_rust_stage_binding")
        i = binding["source_index"]
        found = stages[i] if 0 <= i < len(stages) else None
        item = {"stage": binding["stage"], "transaction": binding["transaction"]}
        if isinstance(found, dict) and found.get("stage") == binding["source_stage"]:
            # Keep the complete producer result; absence of status stays absent.
            item["original"] = found
            if "status" in found:
                item["status"] = found["status"]
            else:
                # #582's typed replay result carries HTTP codes inside action
                # variants. Continue/no-match is deliberately not a status.
                import re
                result = found.get("result")
                match = re.fullmatch(r"(?:deny|redirect|request_body_rejected|response_body_rejected)\(status=([0-9]{3})(?:;[^()]*)?\)", result) if type(result) is str else None
                if match:
                    item["status"] = int(match.group(1))
            if "intervention" in found:
                item["intervention"] = found["intervention"]
            # These are supplied observations, not inferred equivalents. Keep
            # their exact shape (including absence) for downstream typed
            # projection; never derive messages or tags from assertions.
            for field in ("outcome", "host_effect", "message_count", "message",
                          "logdata", "tags", "messages", "rule_id"):
                if field in found:
                    item[field] = found[field]
                if field + "_availability" in found:
                    item[field + "_availability"] = found[field + "_availability"]
        projected.append(item)
    disposition = record.get("disposition")
    # Only complete, successful transaction runs are usable observations.
    # A parser rejection, partial run, or child/adapter failure is unavailable.
    reliable = disposition == "all_phases_observed_incomplete"
    return {"suite": manifest.get("suite"), "revision": manifest.get("revision"),
            "root": record.get("root"), "relative_path": record.get("path"),
            "source_sha256": record.get("source_file_sha256"), "ordinal": record.get("ordinal"),
            "base": manifest.get("base"), "reliability": "reliable" if reliable else "unreliable",
            "raw_reference": manifest.get("raw_reference"), "original": record,
            "assertion": record.get("assertions"), "observation": {"stages": projected},
            # project_pair consumes measured producer results from `actual`.
            # Keep observation as a compatibility/reporting alias, not as a
            # substitute for the producer's original `actual` retained above.
            "actual": {"stages": projected}}


def adapt_rust_batch_strict(record, manifest, source_case):
    """Strict measured path: bind the row to its supplied source occurrence.

    ``source_case`` must come from the caller's already-read source file, not
    from the producer row. The legacy adapter remains useful for synthetic
    caller-authored records and makes no such provenance claim.
    """
    if not isinstance(source_case, dict):
        raise ValueError("source_case_must_be_object")
    if not isinstance(record, dict) or record.get("original_record") != source_case:
        raise ValueError("rust_source_case_mismatch")
    view = adapt_rust_batch(record, manifest)
    stdout = record.get("stdout")
    disposition = record.get("disposition")
    if disposition == "all_phases_observed_incomplete":
        observation = record.get("observation")
        view["raw_observation_state"] = ("missing" if "observation" not in record else
                                         "malformed" if type(observation) is not str or not observation else "present")
        try:
            from run_rust_batch import parse_observation
            parsed = parse_observation(observation) if type(observation) is str else None
        except (ImportError, ValueError, TypeError):
            parsed = None
        if (type(stdout) is not str or not stdout.startswith("observed\t")
                or stdout.partition("\t")[2] != observation
                or parsed is None or parsed.get("kind") == "diagnostic"
                or parsed != record.get("actual")):
            view["raw_observation_state"] = "malformed" if "observation" in record else "missing"
            view["reliability"] = "unreliable"
            view["actual"] = {"stages": []}
            view["observation"] = {"stages": []}
    elif disposition in ("rust_rejected", "adapter_error"):
        # A diagnostic stdout is retained but cannot become an observed stage.
        view["reliability"] = "unreliable"
        view["raw_observation_state"] = "unavailable"
    view["source_case_binding"] = "exact_supplied_occurrence"
    return view


def adapt_native_batch(record, manifest):
    """Attest and project one run_batch.py record using an explicit v1 binding.

    Producer format has no embedded schema tag: manifest attests source file/hash
    and producer identity. Never manufacture absent stage observations.
    """
    if not isinstance(record, dict) or not isinstance(manifest, dict):
        raise ValueError("record_and_manifest_must_be_objects")
    if manifest.get("producer_schema") != NATIVE_BATCH_SCHEMA:
        raise ValueError("unsupported_native_producer_schema")
    required = ("source_root", "relative_path", "source_sha256", "ordinal")
    if any(type(manifest.get(k)) is not type(record.get(k)) or manifest.get(k) != record.get(k)
           for k in required):
        raise ValueError("native_source_attestation_mismatch")
    ordinal = manifest.get("ordinal")
    if type(ordinal) is not int or ordinal < 0:
        raise ValueError("invalid_native_ordinal")
    source_stages = record.get("observation", {}).get("stages") if isinstance(record.get("observation"), dict) else None
    if not isinstance(source_stages, list):
        source_stages = []
    projected = []
    mapping = manifest.get("stage_bindings")
    if not isinstance(mapping, list):
        raise ValueError("stage_bindings_must_be_list")
    intervention_status_valid = True
    stage_bindings_valid = True
    for binding in mapping:
        if (not isinstance(binding, dict) or type(binding.get("source_index")) is not int
                or type(binding.get("source_stage")) is not str
                or type(binding.get("stage")) is not str
                or type(binding.get("transaction")) is not str):
            raise ValueError("invalid_native_stage_binding")
        index = binding["source_index"]
        # A declared source stage is mandatory: never let a missing phase match
        # an absent source_phase and turn a placeholder into evidence.
        observed = source_stages[index] if 0 <= index < len(source_stages) else None
        if observed is None or not isinstance(observed, dict) or observed.get("stage") != binding["source_stage"]:
            # A well-formed lifecycle ledger does not prove that the requested
            # stage was actually present at this bound index. Keep a placeholder
            # for the requested projection, but never call that row reliable.
            stage_bindings_valid = False
            observed = None
        item = {"stage": binding["stage"], "transaction": binding["transaction"]}
        if observed is not None:
            # Preserve the producer's distinction between omitted status and
            # an explicit null; neither is a measured status value.
            # Native stage `status` is the FFI return code (zero on normal
            # continuation), not an HTTP status. Only intervention status is
            # eligible to compare as an observed HTTP status.
            if observed.get("intervention") is True:
                status = observed.get("status")
                # Match run_fixture.py's HTTP-status contract exactly: bool is
                # an int subclass in Python, but is not a measured status.
                if type(status) is int and 100 <= status <= 999:
                    item["status"] = status
                else:
                    intervention_status_valid = False
            if "intervention" in observed:
                item["intervention"] = observed["intervention"]
            # Optional supplied observations only. Current native batch output
            # does not emit these channels: do not synthesize them from expected
            # labels, message_count, logs or a neighboring transaction.
            for field in ("outcome", "host_effect", "message_count", "message", "logdata", "tags", "messages", "rule_id"):
                if field in observed:
                    item[field] = observed[field]
                if field + "_availability" in observed:
                    item[field + "_availability"] = observed[field + "_availability"]
            item["original"] = observed
        projected.append(item)
    ledger = record.get("observation", {}).get("phase_calls") if isinstance(record.get("observation"), dict) else None
    expected_calls = ("request_headers", "request_body", "response_headers", "response_body", "logging")
    lifecycle = isinstance(ledger, list) and len(ledger) == len(expected_calls)
    if lifecycle:
        for entry, stage in zip(ledger, expected_calls):
            if not isinstance(entry, dict) or entry.get("stage") != stage:
                lifecycle = False
                break
            state, availability = entry.get("state"), entry.get("return_code_availability")
            if stage == "request_body":
                valid_state = (state, availability) in (("omitted", "unavailable"), ("called", "available"))
            elif stage == "logging":
                valid_state = (state, availability) == ("called", "unavailable")
            else:
                valid_state = (state, availability) == ("called", "available")
            code = entry.get("return_code")
            if (not valid_state or (availability == "available") != (code is not None)
                    or (code is not None and (type(code) is not int))):
                lifecycle = False
                break
    return {"suite": manifest.get("suite"), "revision": manifest.get("revision"),
            "root": record.get("source_root"), "relative_path": record.get("relative_path"),
            "source_sha256": record.get("source_sha256"), "ordinal": ordinal,
            "base": manifest.get("base"), "reliability": "reliable" if record.get("execution") == "child_result_valid" and type(record.get("child_exit_code")) is int and record.get("child_exit_code") == 0 and lifecycle and intervention_status_valid and stage_bindings_valid else "unreliable",
            "raw_reference": manifest.get("raw_reference"), "original": record,
            # Native run_batch assertion verdict is independent of raw stage
            # measurements; preserve the producer's complete fields verbatim.
            "assertion": record.get("http_assertion"),
            "expected_assertions": record.get("expected_assertions"),
            "assertions": record.get("assertions"), "observation": {"stages": projected},
            "actual": {"stages": projected}}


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


def _indexed_stage(record, section, identity, binding):
    """Resolve a stage only at its explicitly declared position, if supplied."""
    index = binding.get("source_index") if isinstance(binding, dict) else None
    if index is None:
        return _stage(record, section, identity)
    parent = record.get(section)
    stages = parent.get("stages") if isinstance(parent, dict) else None
    if (type(index) is not int or not isinstance(stages, list) or index >= len(stages)):
        return None
    item = stages[index]
    if not (isinstance(item, dict) and item.get("stage") == identity.get("stage")
            and item.get("transaction") == identity.get("transaction")):
        return None
    # A byte-for-byte duplicate producer row is a competing claim to the same
    # occurrence, unlike distinct positional invocations of the same labels.
    if any(position != index and candidate == item
           for position, candidate in enumerate(stages)):
        return None
    # An explicit source index distinguishes repeated invocations of the same
    # stage in one transaction.  Label-only selection remains fail-closed in
    # _stage; do not collapse distinct positional observations here.
    return item


def project_pair(native, rust, declaration, fields):
    """Report one declared correspondence; never infer pairing from assertions."""
    if not all(isinstance(x, dict) for x in (native, rust, declaration)):
        raise ValueError("records_and_declaration_must_be_objects")
    if (not isinstance(fields, list) or not fields or
            any(type(x) is not str for x in fields) or len(set(fields)) != len(fields)):
        raise ValueError("fields_must_be_nonempty_unique_string_list")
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
        transaction = binding.get("transaction")
        source_index = binding.get("source_index")
        if (type(ordinal) is not int or ordinal < 0 or type(stage) is not str
                or type(transaction) is not str or (source_index is not None and
                (type(source_index) is not int or source_index < 0))):
            return False
        section = "observation" if side == "native" else "actual"
        parent = record.get(section)
        stages = parent.get("stages") if isinstance(parent, dict) else None
        return (type(record.get("ordinal")) is int and record.get("ordinal") == ordinal
                and stage == identity["stage"] and transaction == identity["transaction"]
                and isinstance(stages, list)
                and ((source_index is None and len([x for x in stages if isinstance(x, dict) and x.get("stage") == stage and x.get("transaction") == transaction]) == 1)
                     or (source_index is not None and source_index < len(stages)
                         and isinstance(stages[source_index], dict)
                         and stages[source_index].get("stage") == stage
                         and stages[source_index].get("transaction") == transaction)))

    correspondence = (valid and strict_source_matches(native) and strict_source_matches(rust)
                      and binding_matches(native, "native") and binding_matches(rust, "rust"))
    bindings = declaration.get("bindings", {})
    nb = bindings.get("native", {}) if isinstance(bindings, dict) else {}
    rb = bindings.get("rust", {}) if isinstance(bindings, dict) else {}
    ns = _indexed_stage(native, "observation", {**identity, "stage": nb.get("stage"), "transaction": nb.get("transaction")}, nb)
    rs = _indexed_stage(rust, "actual", {**identity, "stage": rb.get("stage"), "transaction": rb.get("transaction")}, rb)
    correspondence = correspondence and ns is not None and rs is not None
    reliability = ("reliable" if correspondence and native.get("reliability") == "reliable"
                   and rust.get("reliability") == "reliable" else "unavailable_or_unreliable")
    comparisons = []
    for field in fields:
        a = ns.get(field) if ns else None
        b = rs.get(field) if rs else None
        # Missing values are not evidence of non-applicability.  The two
        # independently bound producers must positively mark the field as
        # outside their observation domain; a one-sided marker is merely an
        # unavailable channel.  Unknown fields can never be declared N/A.
        native_na = ns.get("not_applicable_fields") if ns else None
        rust_na = rs.get("not_applicable_fields") if rs else None
        explicitly_not_applicable = (field in ACTUAL_SCHEMA and
            isinstance(native_na, list) and field in native_na and
            isinstance(rust_na, list) and field in rust_na)
        availability = ("unknown_mapping" if field not in ACTUAL_SCHEMA else
                        "untrusted_binding" if not correspondence else
                        "prerequisite_failure" if reliability != "reliable" else
                        "not_applicable" if explicitly_not_applicable else
                        "unavailable" if not ns or not rs or field not in ns or field not in rs else
                        "measured")
        channel_unavailable = any(
            stage is not None and field + "_availability" in stage
            and stage[field + "_availability"] != "available"
            for stage in (ns, rs))
        if availability == "not_applicable":
            result = "not_applicable"
        elif reliability != "reliable":
            result = "not_comparable"
        elif channel_unavailable or not ns or not rs or field not in ns or field not in rs:
            result = "invalid_or_missing"
        elif field not in ACTUAL_SCHEMA:
            result = "invalid_or_missing"
        elif (type(a) is not type(b) or type(a) not in ACTUAL_TYPES[field] or
              (field == "tags" and not all(
                  all(type(tag) is str for tag in side) for side in (a, b))) or
              (field == "messages" and not all(
                  all(isinstance(item, dict) and
                      all(key in ("rule_id", "message", "logdata", "tags") for key in item) and
                      all((key in ("message", "logdata") and type(value) is str) or
                          (key == "rule_id" and type(value) is int and value >= 0) or
                          (key == "tags" and isinstance(value, list) and
                           all(type(tag) is str for tag in value))
                          for key, value in item.items())
                      for item in side)
                  for side in (a, b))) or
              (field == "messages" and not all(
                  all("rule_id" in item for item in side)
                  for side in (a, b) for item in side)) or
              (type(a) is str and ACTUAL_SCHEMA[field] is not None and (a not in ACTUAL_SCHEMA[field] or b not in ACTUAL_SCHEMA[field])) or
              (field == "status" and type(a) is int and (not 100 <= a <= 999 or not 100 <= b <= 999)) or
              (field in ("message_count", "rule_id") and type(a) is int and (a < 0 or b < 0))):
            result = "invalid_or_missing"
        else:
            result = "equal" if a == b else "different"
        # A present null or malformed value is not measured evidence. Preserve
        # the raw values, but never advertise the failed comparison as measured.
        if result == "invalid_or_missing" and availability == "measured":
            availability = "unavailable"
        comparisons.append({"field": field, "native": a, "rust": b, "disposition": result,
                            "availability": availability})
    return {"mapping": {"identity": identity, "one_to_one": bool(correspondence), "reliability": reliability},
            "native": {"raw_reference": native.get("raw_reference"), "original": native.get("original", native), "assertion": native.get("assertion"), "record": native},
            "rust": {"raw_reference": rust.get("raw_reference"), "original": rust.get("original", rust), "assertion": rust.get("assertion"), "record": rust},
            "actual_fields": comparisons,
            "expected_assertions": {"native": native.get("assertion"), "rust": rust.get("assertions"),
                                    "disposition": "retained_independently"}}
