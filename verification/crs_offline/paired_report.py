#!/usr/bin/env python3
"""Pair independently supplied native/Rust stored log-channel observations.

Reporting only: no fixture parsing, runner invocation, or result inference from
callbacks, status, transport, or expected predicates.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Any


def native_observations(replay: dict[str, Any]) -> list[dict[str, Any]]:
    """Adapt actual replay producer output; missing boundaries stay unavailable."""
    stages = replay.get("stage_observations")
    if not isinstance(stages, list):
        stages = []
    # The replay's prepared input is the source of the expected stage slots;
    # native output is only evidence.  Do not let a truncated/malformed native
    # transcript erase the corresponding ledger positions.
    prepared = replay.get("prepared_stages")
    if isinstance(prepared, list):
        by_stage = {s.get("stage"): s for s in stages if isinstance(s, dict)}
        stages = [by_stage.get(i + 1, {"stage": i + 1}) for i in range(len(prepared))]
    output = []
    for stage in stages:
        if not isinstance(stage, dict):
            continue
        ids = stage.get("observed_log_ids")
        output.append({"path": replay.get("fixture"), "sha256": replay.get("fixture_sha256"),
                       "ordinal": replay.get("ordinal"), "stage_ordinal": stage.get("stage", 0) - 1,
                       "producer": "native", "logging_completed": stage.get("logging_completed") is True,
                       "logging_marker_status": stage.get("logging_marker_status"),
                       "logging_outcome": stage.get("logging_outcome"),
                       "native_stage_boundary": stage.get("stage_boundary") is True,
                       "stored_channel_observed": stage.get("stored_channel_observed") is True,
                       "callback_observation": replay.get("callback_observation"),
                       "transaction_association": stage.get("transaction_association", replay.get("transaction_association")),
                       "startup_observations": (stage.get("startup_observations") or
                           (stage.get("transaction_association") or {}).get("startup_observations")),
                       "host_status": stage.get("native_result"), "actual_ordered_ids": ids,
                       "raw_output": replay.get("native_output"), "raw_stderr": replay.get("native_stderr"),
                       "process_returncode": replay.get("native_returncode"),
                       "status": "complete" if stage.get("stage_boundary") is True else "unavailable"})
    return output


def rust_observations(identity: dict[str, Any], assessment: dict[str, Any],
                      producer_stderr: bytes | str | None = None) -> list[dict[str, Any]]:
    """Bind stage outcomes only to an actual producer's validated stderr receipt."""
    result = []
    receipt = None
    if producer_stderr is not None:
        import json
        text = (producer_stderr.decode("utf-8") if isinstance(producer_stderr, bytes)
                else producer_stderr)
        rows = [line.split("\t", 1)[1] for line in text.splitlines()
                if line.startswith("RUST_RECEIPTS_V1\t")]
        if len(rows) == 1:
            try:
                candidate = json.loads(rows[0])
                reads = candidate.get("reads")
                transactions = candidate.get("transactions")
                if (candidate.get("format") == "modsec-rust-load-receipts-v1" and
                        candidate.get("load_kind") == "file" and
                        isinstance(reads, list) and reads and
                        isinstance(transactions, list) and
                        all(isinstance(x, dict) for x in transactions)):
                    profile = {"kind": "file_reads", "reads": reads}
                    by_stage = {x.get("stage_ordinal"): x for x in transactions}
                    receipt = (candidate.get("load_instance_id"), profile,
                               candidate.get("startup_observations"), by_stage)
            except (ValueError, TypeError, AttributeError):
                receipt = None
    records = assessment.get("stage_records", [])
    if not isinstance(records, list):
        return result
    for ordinal, record in enumerate(records):
        if not isinstance(record, dict):
            continue
        association = None
        if receipt is not None:
            load_id, profile, startup, transactions = receipt
            tx = transactions.get(ordinal)
            if tx and tx.get("load_instance_id") == load_id and tx.get("stage_ordinal") == ordinal:
                association = {"load_instance": load_id, "profile_identity": profile,
                               "startup_observations": startup,
                               "transaction_id": tx.get("transaction_id")}
        result.append({**identity, "stage_ordinal": ordinal, "producer": "rust",
                       "logging_completed": record.get("logging_completed") is True,
                       "native_stage_boundary": record.get("stage_boundary") is True,
                       "stored_channel_observed": record.get("stored_channel_observed") is True,
                       "actual_ordered_ids": record.get("actual_ordered_ids"),
                       "transaction_association": association,
                       "startup_observations": association.get("startup_observations") if association else None,
                       "raw_output": assessment.get("raw_output")})
    return result


def _nat(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def _key(row: object) -> tuple[object, ...] | None:
    if not isinstance(row, dict):
        return None
    path, digest = row.get("path"), row.get("sha256")
    ordinal, stage = row.get("ordinal"), row.get("stage_ordinal")
    producer = row.get("producer")
    if (not isinstance(path, str) or not isinstance(digest, str) or
            not _nat(ordinal) or not _nat(stage) or not isinstance(producer, str) or not producer):
        return None
    return path, digest, ordinal, stage, producer


def _assertions(expectation: object, actual: object) -> list[dict[str, Any]]:
    if not isinstance(expectation, dict):
        return [{"predicate": "$expectation", "disposition": "malformed", "reason": "expectation_not_mapping"}]
    log = expectation.get("log")
    result: list[dict[str, Any]] = []
    # Only these original log predicates are evaluated by this reporter. Record
    # every other expectation family explicitly; never let a supported `log`
    # predicate hide an unevaluated condition.
    for name in expectation:
        if name != "log":
            result.append({"predicate": str(name), "disposition": "not_evaluated",
                           "reason": "unsupported_expectation_family"})
    if "log" in expectation and not isinstance(log, dict):
        result.append({"predicate": "log", "disposition": "malformed", "reason": "log_expectation_not_mapping"})
    if isinstance(log, dict):
      recognized = {"expect_id", "expect_ids", "no_expect_id", "no_expect_ids"}
      for name in log:
        if name not in recognized:
            result.append({"predicate": str(name), "disposition": "not_evaluated",
                           "reason": "unsupported_log_predicate"})
      for name in ("expect_id", "expect_ids", "no_expect_id", "no_expect_ids"):
        if name not in log:
            continue
        raw = log[name]
        values = raw if isinstance(raw, list) else [raw]
        if name.endswith("_ids") and values:
            valid_values = all(_nat(value) for value in values)
            if not valid_values:
                disposition = "malformed"
            elif not isinstance(actual, list):
                disposition = "held"
            else:
                present = [value in actual for value in values]
                passed = all(present) if name == "expect_ids" else not any(present)
                disposition = "passed" if passed else "failed"
            result.append({"predicate": name, "disposition": disposition,
                           "reason": "go-ftw 2.3.0 all/none list semantics" if disposition in {"passed", "failed"} else None,
                           "expected": values})
            continue
        for index, expected in enumerate(values):
            valid = _nat(expected)
            present = expected in actual if valid and isinstance(actual, list) else False
            passed = (present if name.startswith("expect") else not present)
            result.append({"predicate": name, "index": index, "expected": expected,
                           "disposition": ("passed" if passed else "failed") if valid else "malformed"})
      if not result:
        result.append({"predicate": "$expectation", "disposition": "not_evaluated",
                       "reason": "no_supported_assertions"})
    elif not expectation:
        result.append({"predicate": "$expectation", "disposition": "not_evaluated",
                       "reason": "empty_expectation"})
    return result


def _load_binding_status(stage: dict[str, Any], record: dict[str, Any],
                         declarations: dict[str, Any] | None = None,
                         declarations_supplied: bool = False) -> str:
    """Validate optional producer load receipt against the inventory declaration.

    Every comparable observation requires an explicit inventory identity and
    producer association receipt. Missing evidence is unavailable, not legacy
    permission to compare an unbound transaction.
    """
    association = record.get("transaction_association")
    if not isinstance(association, dict):
        return "unavailable"
    # New callers supply load declarations as a separate, independently
    # maintained input. The embedded field remains a legacy input only.
    # Explicit declaration mode is authoritative: a missing/ambiguous match
    # must not silently fall back to the embedded legacy inventory field.
    identity = (declarations if declarations_supplied else
                stage.get("load_identity"))
    profile = association.get("profile_identity")
    if not isinstance(identity, dict) or not isinstance(profile, dict):
        return "unavailable"
    producer = record.get("producer")
    expected = identity.get(producer)
    startup = association.get("startup_observations")
    observed_startup = record.get("startup_observations")
    actual = {"load_instance": association.get("load_instance"),
              "profile_identity": profile}
    if not isinstance(expected, dict):
        return "unavailable"
    if (actual != expected or not isinstance(startup, list) or not startup or
            not isinstance(observed_startup, list) or startup != observed_startup):
        return "mismatch"
    return "valid"


def _declaration_for(declarations: dict[str, Any], identity: object,
                    stage: dict[str, Any]) -> dict[str, Any] | None:
    """Select exactly one separately supplied declaration by full source position."""
    if not isinstance(identity, dict):
        return None
    key = (identity.get("path"), identity.get("sha256"), identity.get("ordinal"),
           stage.get("ordinal"))
    entries = declarations.get("entries")
    if not isinstance(entries, list):
        return None
    matches = [entry for entry in entries if isinstance(entry, dict) and
               (entry.get("path"), entry.get("sha256"), entry.get("ordinal"),
                entry.get("stage_ordinal")) == key]
    if len(matches) != 1:
        return None
    producers = matches[0].get("producers")
    return producers if isinstance(producers, dict) else None


def _declaration_match(declarations: dict[str, Any], identity: object,
                       stage: dict[str, Any]) -> tuple[str, dict[str, Any] | None]:
    """Return declaration provenance without resolving duplicate claims by order."""
    if not isinstance(identity, dict):
        return "missing", None
    path, digest = identity.get("path"), identity.get("sha256")
    ordinal, stage_ordinal = identity.get("ordinal"), stage.get("ordinal")
    # Python tuple equality aliases bool with int (False == 0); declarations
    # must use the same typed, nonnegative numeric identity as producer rows.
    if (not isinstance(path, str) or not isinstance(digest, str) or
            type(ordinal) is not int or ordinal < 0 or
            type(stage_ordinal) is not int or stage_ordinal < 0):
        return "malformed", None
    key = (path, digest, ordinal, stage_ordinal)
    entries = declarations.get("entries")
    if not isinstance(entries, list):
        return "missing", None
    matches = []
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        entry_key = (entry.get("path"), entry.get("sha256"),
                     entry.get("ordinal"), entry.get("stage_ordinal"))
        if (isinstance(entry_key[0], str) and isinstance(entry_key[1], str) and
                _nat(entry_key[2]) and _nat(entry_key[3]) and entry_key == key):
            matches.append(entry)
    if not matches:
        return "missing", None
    if len(matches) != 1:
        return "ambiguous", None
    producers = matches[0].get("producers")
    return ("valid", producers) if isinstance(producers, dict) else ("malformed", None)


def paired_report(inventory: dict[str, Any], native: list[Any], rust: list[Any],
                  load_declarations: dict[str, Any] | None = None) -> dict[str, Any]:
    """Join each producer independently to inventory; never cross-assign rows."""
    sources = {"native": native, "rust": rust}
    indexed: dict[str, dict[tuple[object, ...], list[dict[str, Any]]]] = {}
    malformed: dict[str, list[dict[str, Any]]] = {}
    for name, records in sources.items():
        groups: dict[tuple[object, ...], list[tuple[int, dict[str, Any]]]] = defaultdict(list)
        bad = []
        for i, record in enumerate(records):
            key = _key(record)
            if key is None:
                bad.append({"index": i, "raw": record})
            else:
                groups[key].append((i, record))
        indexed[name], malformed[name] = groups, bad

    rows = []
    consumed: dict[str, set[int]] = {"native": set(), "rust": set()}
    for file in inventory.get("files", []):
        if not isinstance(file, dict):
            continue
        for test in file.get("tests", []):
            if not isinstance(test, dict):
                continue
            identity = test.get("identity", {})
            for stage in test.get("stages", []):
                if not isinstance(stage, dict):
                    continue
                stage_id = stage.get("identity", {})
                common = (identity.get("path"), identity.get("sha256"), identity.get("ordinal"), stage.get("ordinal")) if isinstance(identity, dict) else ()
                paired = {}
                for producer in ("native", "rust"):
                    key = (*common, producer)
                    found = indexed[producer].get(key, [])
                    observations = []
                    for index, record in found:
                        consumed[producer].add(index)
                        # Negative assertions are meaningful only after explicit
                        # completion and a stored-channel observation at logging.
                        marker_status = record.get("logging_marker_status")
                        marker_valid = marker_status in (None, "valid")
                        declaration_status, declaration = (
                            _declaration_match(load_declarations, identity, stage)
                            if load_declarations is not None else ("legacy", None))
                        binding = ("unavailable" if declaration_status != "valid" else
                                   _load_binding_status(stage, record, declaration,
                                                        declarations_supplied=True)) if load_declarations is not None else \
                                  _load_binding_status(stage, record)
                        ready = (marker_valid and binding == "valid" and record.get("logging_completed") is True and
                                 record.get("native_stage_boundary") is True and
                                 record.get("stored_channel_observed") is True and
                                 isinstance(record.get("actual_ordered_ids"), list) and
                                 all(_nat(v) for v in record["actual_ordered_ids"]))
                        retained_present = "retained_message_observations_available" in record
                        retained = record.get("retained_message_observations")
                        if retained_present:
                            if (record.get("retained_message_observations_available") is not True or
                                    not isinstance(retained, list) or not isinstance(record.get("actual_ordered_ids"), list)):
                                raise ValueError("malformed retained-message observation channel")
                            positions = []
                            for message in retained:
                                if (not isinstance(message, dict) or message.get("phase") != "LOGGING" or
                                        type(message.get("position")) is not int or message["position"] < 0 or
                                        type(message.get("rule_id")) is not int or message["rule_id"] < 0 or
                                        not isinstance(message.get("label"), str) or not message["label"]):
                                    raise ValueError("malformed retained-message observation")
                                positions.append(message["position"])
                            if (positions != list(range(len(record["actual_ordered_ids"]))) or
                                    [m["rule_id"] for m in retained] != record["actual_ordered_ids"]):
                                raise ValueError("retained-message observation mismatch")
                        if not marker_valid:
                            status = "logging_marker_" + str(marker_status)
                        elif binding == "mismatch":
                            status = "load_identity_mismatch"
                        elif declaration_status == "ambiguous":
                            status = "load_declaration_ambiguous"
                        elif declaration_status == "malformed":
                            status = "load_declaration_malformed"
                        elif binding != "valid":
                            status = "load_evidence_unavailable"
                        elif record.get("status") in {"missing", "not_found"}:
                            status = "missing"
                        elif record.get("status") in {"unsupported", "not_supported"}:
                            status = "unsupported"
                        elif ready:
                            status = "complete"
                        elif record.get("logging_completed") is not True:
                            status = "logging_unobserved_or_incomplete"
                        elif record.get("native_stage_boundary") is not True:
                            status = "stage_boundary_missing_or_truncated"
                        elif record.get("stored_channel_observed") is not True:
                            status = "stored_channel_unavailable"
                        else:
                            status = "stored_channel_malformed"
                        observation = {"source_record_index": index, "raw": record, "observation_status": status,
                                       "load_binding_status": binding,
                                       "actual_ordered_ids": record.get("actual_ordered_ids") if ready else None,
                                       "callback_observation": record.get("callback_observation"),
                                       "host_status": record.get("host_status"),
                                       "assertions": _assertions(stage.get("expectation"), record.get("actual_ordered_ids")) if status == "complete" and ready else []}
                        # Preserve native producer receipts as first-class report
                        # evidence. They are observations only: this reporter does
                        # not infer inventory/profile identity from these values.
                        for field in ("producer_load_input_hex", "producer_load_return",
                                      "producer_load_instance", "producer_transaction_id"):
                            if field in record:
                                observation[field] = record[field]
                        # Explicitly supplied versioned Rust receipt data is kept
                        # as evidence, but is not a substitute for the separate
                        # inventory/profile/startup binding above.
                        if record.get("producer") == "rust" and "rust_receipt" in record:
                            observation["rust_receipt"] = record["rust_receipt"]
                        if record.get("producer") == "native" and "transaction_association" in record:
                            observation["transaction_association"] = record["transaction_association"]
                        # Preserve the historical report schema unless this optional
                        # observation channel was explicitly supplied.
                        if retained_present:
                            observation["retained_message_observations_available"] = True
                            observation["retained_message_observations"] = retained
                        observations.append(observation)
                    paired[producer] = observations
                comparable = (len(paired["native"]) == 1 and len(paired["rust"]) == 1 and
                              paired["native"][0]["observation_status"] == "complete" and
                              paired["rust"][0]["observation_status"] == "complete")
                comparison = ("equal" if paired["native"][0]["actual_ordered_ids"] == paired["rust"][0]["actual_ordered_ids"] else "different") if comparable else "unavailable"
                native_assertions = paired["native"][0]["assertions"] if len(paired["native"]) == 1 else []
                rust_assertions = paired["rust"][0]["assertions"] if len(paired["rust"]) == 1 else []
                native_verdict = _verdict(native_assertions, paired["native"])
                rust_verdict = _verdict(rust_assertions, paired["rust"])
                rows.append({"identity": stage_id, "native": paired["native"], "rust": paired["rust"],
                             "actual_ids_comparison": comparison,
                             "native_vs_expected": native_verdict,
                             "rust_vs_expected": rust_verdict,
                             "observed_behavior_agreement": comparison})
    unmatched = {}
    for producer in ("native", "rust"):
        unmatched[producer] = [
            {"index": index, "key": list(key), "raw": record,
             "reason": "valid_identity_key_not_present_in_inventory"}
            for key, records in indexed[producer].items()
            for index, record in records if index not in consumed[producer]
        ]
    # Every supplied source entry must be attributable to an inventory slot.
    # Keep malformed and valid-but-unmatched entries separately traceable above,
    # but never let otherwise successful pairs hide either class.
    unaccounted = bool(malformed["native"] or malformed["rust"] or
                       unmatched["native"] or unmatched["rust"])
    complete = bool(rows) and not unaccounted and all(row["native_vs_expected"] in {"pass", "fail"} and
                                  row["rust_vs_expected"] in {"pass", "fail"} and
                                  row["observed_behavior_agreement"] != "unavailable" for row in rows)
    passed = complete and all(row["native_vs_expected"] == "pass" and row["rust_vs_expected"] == "pass"
                              and row["observed_behavior_agreement"] == "equal" for row in rows)
    return {"mode": "reporting_only", "run_status": "pass" if passed else ("incomplete" if not complete else "fail"),
            "predicate_evaluation": "stored_log_ids_only_after_completed_logging_and_stage_boundary",
            "actual_ordered_ids_include_duplicates": True, "rows": rows, "malformed": malformed,
            "unmatched": unmatched}


def _verdict(assertions: list[dict[str, Any]], observations: list[dict[str, Any]]) -> str:
    if len(observations) != 1 or observations[0]["observation_status"] != "complete" or not assertions:
        return "unavailable"
    dispositions = [item["disposition"] for item in assertions]
    if "malformed" in dispositions:
        return "malformed"
    if "not_evaluated" in dispositions:
        evaluated = [item for item in dispositions if item in {"passed", "failed"}]
        if not evaluated:
            return "unavailable"
        return "partial_pass" if all(item == "passed" for item in evaluated) else "partial_fail"
    return "pass" if all(item == "passed" for item in dispositions) else "fail"
