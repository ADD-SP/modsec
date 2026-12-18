#!/usr/bin/env python3
"""Strictly convert native runner and Rust stage transcripts to paired rows.

The caller supplies source identity obtained from inventory discovery; transcript
framing is validated here and never treated as proof of source authenticity.
"""
from __future__ import annotations

from typing import Any


def _framed(raw: str) -> list[str]:
    if not isinstance(raw, str) or not raw.endswith("\n") or "\r" in raw:
        raise ValueError("transcript must use complete LF-terminated records")
    return raw[:-1].split("\n") if raw else []


def _identity(value: dict[str, Any], stage: int, producer: str) -> dict[str, Any]:
    if (not isinstance(value.get("path"), str) or not value["path"] or
            not isinstance(value.get("sha256"), str) or len(value["sha256"]) != 64 or
            any(c not in "0123456789abcdef" for c in value["sha256"]) or
            type(value.get("ordinal")) is not int or value["ordinal"] < 0):
        raise ValueError("invalid inventory-bound source identity")
    return {**value, "stage_ordinal": stage, "producer": producer}


def bind_load_observations(rows: list[dict[str, Any]], observations: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Attach caller-measured load/startup facts by explicit source stage position.

    This is a binding operation, not a producer attestation.  In particular a
    Rust LOAD/STAGE transcript does not measure startup state or registration.
    """
    if not isinstance(observations, list):
        raise ValueError("load observations must be an explicit list")
    by_position: dict[tuple[Any, ...], dict[str, Any]] = {}
    for item in observations:
        if not isinstance(item, dict):
            raise ValueError("malformed load observation")
        key = tuple(item.get(k) for k in ("path", "sha256", "ordinal", "stage_ordinal", "producer"))
        if key in by_position or not isinstance(key[0], str) or not key[0] or not isinstance(key[1], str) or len(key[1]) != 64 or any(c not in "0123456789abcdef" for c in key[1]) or type(key[2]) is not int or key[2] < 0 or type(key[3]) is not int or key[3] < 0 or key[4] not in {"native", "rust"}:
            raise ValueError("duplicate or invalid load observation position")
        if not isinstance(item.get("load_instance"), str) or not item["load_instance"] or not isinstance(item.get("profile_identity"), dict) or not isinstance(item.get("startup_observations"), list) or not item["startup_observations"]:
            raise ValueError("load observation lacks explicit identity or startup facts")
        if item["producer"] == "native" and not isinstance(item.get("registration_observation"), list):
            raise ValueError("native registration observation is required")
        by_position[key] = item
    output = []
    seen = set()
    for row in rows:
        key = tuple(row.get(k) for k in ("path", "sha256", "ordinal", "stage_ordinal", "producer"))
        item = by_position.get(key)
        if item is None or key in seen:
            raise ValueError("missing or duplicated externally bound load observation")
        if row.get("startup_observations") is not None and row["startup_observations"] != item["startup_observations"]:
            raise ValueError("supplied startup observation conflicts with transcript observation")
        seen.add(key)
        output.append({**row, "startup_observations": item["startup_observations"],
                       "transaction_association": {"load_instance": item["load_instance"],
                           "profile_identity": item["profile_identity"],
                           "startup_observations": item["startup_observations"]},
                       **({"registration_observation": item["registration_observation"]} if item["producer"] == "native" else {})})
    if seen != set(by_position):
        raise ValueError("unmatched externally bound load observation")
    return output


def bind_rust_receipt_bundle(rows: list[dict[str, Any]], bundle: dict[str, Any]) -> list[dict[str, Any]]:
    """Bind an explicitly versioned, caller-supplied Rust receipt bundle.

    The bundle is retained data, not authenticated producer output. Missing
    fields are never inferred from the stage transcript.
    """
    if not isinstance(bundle, dict) or bundle.get("format") != "modsec-rust-load-receipts-v1":
        raise ValueError("unsupported Rust receipt bundle version")
    inputs, loads, transactions = (bundle.get("load_inputs"), bundle.get("load_instances"),
                                   bundle.get("transactions"))
    source = bundle.get("source_identity")
    if (not isinstance(source, dict) or not isinstance(source.get("path"), str) or
            not source["path"] or not isinstance(source.get("sha256"), str) or
            len(source["sha256"]) != 64 or
            any(c not in "0123456789abcdef" for c in source["sha256"]) or
            type(source.get("ordinal")) is not int or source["ordinal"] < 0):
        raise ValueError("receipt bundle requires exact source identity")
    if not isinstance(rows, list) or not rows or any(
            not isinstance(row, dict) or row.get("producer") != "rust" or
            any(row.get(key) != source[key] for key in ("path", "sha256", "ordinal"))
            for row in rows):
        raise ValueError("receipt bundle source identity does not match Rust rows")
    if not all(isinstance(value, list) for value in (inputs, loads, transactions)):
        raise ValueError("Rust receipt bundle requires explicit receipt lists")
    if len(inputs) != 1 or len(loads) != 1:
        raise ValueError("receipt bundle requires exactly one load input and successful load instance")
    inp, load = inputs[0], loads[0]
    if (not isinstance(inp, dict) or type(inp.get("ordinal")) is not int or inp["ordinal"] != 0 or
            not isinstance(inp.get("input_hex"), str) or
            len(inp["input_hex"]) % 2 or any(c not in "0123456789abcdef" for c in inp["input_hex"]) or
            not isinstance(load, dict) or type(load.get("ordinal")) is not int or load["ordinal"] != 0 or
            load.get("result") != "success" or not isinstance(load.get("instance_id"), str) or
            not load["instance_id"]):
        raise ValueError("invalid Rust load input or successful load-instance receipt")
    profile = load.get("profile_identity")
    startup = load.get("startup_observations")
    has_startup_receipt = profile is not None or startup is not None
    if has_startup_receipt and (not isinstance(profile, dict) or profile != {"kind": "inline_rules", "input_hex": inp["input_hex"]} or
            not isinstance(startup, list) or len(startup) != 2 or
            startup[0] not in {"rule_engine_mode_setting=Explicit(On)", "rule_engine_mode_setting=Explicit(Off)", "rule_engine_mode_setting=Inherited"} or
            startup[1] not in {"rule_engine_mode=On", "rule_engine_mode=Off", "rule_engine_mode=DetectionOnly"}):
        raise ValueError("Rust receipt lacks measured profile identity or startup observations")
    by_ordinal = {}
    for tx in transactions:
        if (not isinstance(tx, dict) or type(tx.get("stage_ordinal")) is not int or
                tx["stage_ordinal"] < 0 or tx["stage_ordinal"] in by_ordinal or
                tx.get("load_instance_id") != load["instance_id"] or
                not isinstance(tx.get("transaction_id"), str) or not tx["transaction_id"]):
            raise ValueError("invalid or detached Rust transaction receipt")
        by_ordinal[tx["stage_ordinal"]] = tx
    if set(by_ordinal) != {row.get("stage_ordinal") for row in rows}:
        raise ValueError("missing or unmatched Rust transaction receipt")
    output = []
    for row in rows:
        tx = by_ordinal[row["stage_ordinal"]]
        bound_row = {**row, "rust_receipt": {"format": bundle["format"],
            "load_input_hex": inp["input_hex"], "load_instance_id": load["instance_id"],
            "transaction_id": tx["transaction_id"]}}
        if has_startup_receipt:
            bound_row.update(startup_observations=startup,
                transaction_association={"load_instance": load["instance_id"],
                    "profile_identity": profile, "startup_observations": startup})
        output.append(bound_row)
    return output


def bind_measured_rust_receipts(rows: list[dict[str, Any]], bundle: dict[str, Any],
                                load_bytes: bytes) -> list[dict[str, Any]]:
    """Strict opt-in binding when the caller independently knows exact LOAD bytes.

    Unlike the legacy supplied-data binder, this requires retained-v1 observer
    IDs and reconciles each receipt to that measured ID. It is not authentication.
    """
    if not isinstance(load_bytes, bytes):
        raise ValueError("independently supplied load bytes must be bytes")
    bound = bind_rust_receipt_bundle(rows, bundle)
    expected = bytes.fromhex(bundle["load_inputs"][0]["input_hex"])
    if expected != load_bytes:
        raise ValueError("measured load bytes do not match load receipt")
    observed = [row.get("producer_transaction_id") for row in rows]
    receipts = [row["rust_receipt"]["transaction_id"] for row in bound]
    if (any(not isinstance(tx, str) or not tx for tx in observed) or
            len(set(observed)) != len(observed) or receipts != observed):
        raise ValueError("transaction receipts do not match observed stage identities")
    return [{**row, "rust_receipt": {**row["rust_receipt"],
             "association": "measured-observer-and-load-bytes"}} for row in bound]


def discover_source(inventory: dict[str, Any], path: str, ordinal: int) -> dict[str, Any]:
    """Resolve a producer's caller-known path/ordinal to inventory's exact digest."""
    matches = []
    for file in inventory.get("files", []):
        if not isinstance(file, dict) or file.get("path") != path:
            continue
        digest = file.get("sha256")
        for test in file.get("tests", []):
            identity = test.get("identity") if isinstance(test, dict) else None
            if isinstance(identity, dict) and identity.get("ordinal") == ordinal:
                matches.append({"path": path, "sha256": digest, "ordinal": ordinal})
    if len(matches) != 1:
        raise ValueError("source path and ordinal do not resolve uniquely in inventory")
    # Reuse strict validation without binding a producer stage.
    _identity(matches[0], 0, "source")
    return matches[0]


def convert_native(raw: str, source: dict[str, Any]) -> list[dict[str, Any]]:
    """Convert native_runner transcripts, validating current lifecycle receipts.

    The older request/rule/stage projection remains accepted as an explicit
    legacy format. Current PHASE/TX output is not reduced to that projection.
    """
    lines = _framed(raw)
    # The fixed public-API retained-message producer has its own strict wire
    # shape, but shares this public conversion entry point and downstream rows.
    if lines and (lines[0].startswith("VERSION\tModSecurity v3.0.17") or lines[0].startswith("LOAD_INPUT\t")):
        return convert_native_retained_fixture(raw, source)
    if not lines or lines[0] != "log_callback\tregistered" or len(lines) < 2:
        raise ValueError("missing native callback registration framing")
    load = lines[1].split("\t")
    if len(load) != 2 or load[0] != "load":
        raise ValueError("native ruleset load did not succeed")
    try:
        if int(load[1]) < 0:
            raise ValueError("native ruleset load did not succeed")
    except ValueError as exc:
        raise ValueError("malformed native load record") from exc
    current = any(line.startswith(("PHASE\t", "TX\t", "ENGINE_STATE\t", "BIND\t", "BOUND\t", "RETAIN\t", "logging\t", "log\t")) for line in lines)
    if current:
        return _convert_native_current(lines, source)
    groups: list[list[int]] = [[]]
    ended = 0
    transaction_state = "request"
    final_result: int | None = None
    for line in lines[2:]:
        fields = line.split("\t")
        if fields[0] == "request":
            if transaction_state != "request" or len(fields) != 4 or not fields[2].startswith("intervention=") or not fields[3].startswith("status="):
                raise ValueError("malformed or misplaced native request outcome")
            try:
                request_result = int(fields[1])
                disrupted = int(fields[2][len("intervention="):])
                status = int(fields[3][7:])
            except ValueError as exc:
                raise ValueError("malformed native request outcome") from exc
            if request_result < 0 or disrupted not in (0, 1) or status < 0 or (not disrupted and status != 0):
                raise ValueError("invalid native request outcome")
            final_result = request_result
            transaction_state = "after_request"
        elif fields[0] == "response":
            if transaction_state != "after_request" or len(fields) != 4 or not fields[2].startswith("intervention=") or not fields[3].startswith("status="):
                raise ValueError("malformed or misplaced native response outcome")
            try:
                response_result = int(fields[1])
                disrupted = int(fields[2][len("intervention="):])
                status = int(fields[3][7:])
            except ValueError as exc:
                raise ValueError("malformed native response outcome") from exc
            if response_result < 0 or disrupted not in (0, 1) or status < 0 or (not disrupted and status != 0):
                raise ValueError("invalid native response outcome")
            final_result = response_result
            transaction_state = "after_response"
        elif fields[0] == "stage" and len(fields) == 3 and fields[2].startswith("result="):
            if transaction_state not in {"after_request", "after_response", "logging"}:
                raise ValueError("native stage boundary without a completed transaction")
            try:
                index, result = int(fields[1]), int(fields[2][7:])
            except ValueError as exc:
                raise ValueError("malformed native stage boundary") from exc
            if index != ended + 1 or result < 0 or result != final_result:
                raise ValueError("invalid native stage boundary/order")
            ended += 1
            if len(groups) < ended + 1:
                groups.append([])
            transaction_state = "request"
            final_result = None
        elif fields[0] == "rule" and len(fields) == 3 and fields[2].startswith("phase="):
            if transaction_state not in {"after_request", "after_response", "logging"}:
                raise ValueError("native stored rule outside transaction")
            transaction_state = "logging"
            try:
                rule_id, phase = int(fields[1]), int(fields[2][6:])
            except ValueError as exc:
                raise ValueError("malformed native stored rule record") from exc
            if rule_id < 0 or phase < 0:
                raise ValueError("invalid native stored rule record")
            groups[-1].append(rule_id)
        else:
            raise ValueError("unexpected native transcript record")
    if ended == 0 or len(groups) != ended + 1 or groups[-1] or transaction_state != "request":
        raise ValueError("native transcript has incomplete stage framing")
    return [{**_identity(source, i, "native"), "logging_completed": True,
             "native_stage_boundary": True, "stored_channel_observed": True,
             "actual_ordered_ids": ids, "status": "complete"}
            for i, ids in enumerate(groups[:-1])]


def convert_native_retained_fixture(raw: str, source: dict[str, Any]) -> list[dict[str, Any]]:
    """Strictly project the checked-in public-API fruit client's native transcript.

    This narrow adapter validates the actual MESSAGE/SNAPSHOT record shapes; it
    does not treat stderr or synthesized values as native observations.
    """
    lines = _framed(raw)
    if len(lines) < 4 or not lines[0].startswith("LOAD_INPUT\t0\t") or not lines[1].startswith("VERSION\tModSecurity v3.0.17"):
        raise ValueError("missing native version receipt")
    input_fields = lines[0].split("\t")
    if len(input_fields) != 3 or not input_fields[2] or len(input_fields[2]) % 2 or any(c not in "0123456789abcdef" for c in input_fields[2]):
        raise ValueError("invalid native load input")
    load = lines[2].split("\t")
    if len(load) != 3 or load[0] != "LOAD" or int(load[1]) < 0:
        raise ValueError("invalid native load receipt")
    if bytes.fromhex(input_fields[2]).decode("utf-8") == "" or len(lines[3].split("\t")) != 3 or lines[3].split("\t")[0] != "LOAD_INSTANCE":
        raise ValueError("missing native load instance")
    instance = lines[3].split("\t")
    if instance[1] != "0" or instance[2] != "return=" + load[1]:
        raise ValueError("native load instance disagrees with load result")
    load_instance_id = instance[1]
    stages: dict[int, dict[str, Any]] = {}
    transactions: dict[int, str] = {}
    transaction_load_instances: dict[int, str] = {}
    returns: dict[int, dict[str, int]] = {}
    for line in lines[4:]:
        f = line.split("\t")
        try:
            if f[0] == "TX" and len(f) == 7:
                n = int(f[1]); txid = f[3]
                if n != len(transactions) or n in transactions or f[2] != "0" or not txid or len(txid) % 2 or any(c not in "0123456789abcdef" for c in txid): raise ValueError()
                for value in (f[4], f[5], f[6]):
                    if len(value) % 2 or any(c not in "0123456789abcdef" for c in value): raise ValueError()
                transactions[n] = txid
                transaction_load_instances[n] = load_instance_id if f[2] == "0" else ""
                stages[n] = {"messages": [], "snapshots": {}, "logging": False}
                returns[n] = {}
            elif f[0] == "ENGINE_STATE" and len(f) == 3:
                n, state = int(f[1]), int(f[2])
                if n not in stages or state not in {0, 1, 2} or stages[n].get("engine_state") is not None: raise ValueError()
                stages[n]["engine_state"] = state
            elif f[0] == "RETURN" and len(f) == 4:
                n, result = int(f[1]), int(f[3]); phase = f[2]
                if n not in stages or phase not in {"URI", "HEADERS", "LOGGING"} or result < 0 or phase in returns[n]: raise ValueError()
                returns[n][phase] = result
            elif f[0] == "SNAPSHOT" and len(f) == 5:
                n = int(f[1]); phase = f[2]; txid = f[3]; count = int(f[4])
                if n not in stages or txid != transactions[n] or phase not in {"HEADERS", "LOGGING"} or count < 0: raise ValueError()
                if phase in stages[n]["snapshots"]: raise ValueError()
                stages[n]["snapshots"][phase] = count
                if phase == "LOGGING":
                    if stages[n]["logging"]: raise ValueError()
                    stages[n]["logging"] = True
            elif f[0] == "MESSAGE" and len(f) >= 10:
                n = int(f[1]); phase = f[2]; pos = int(f[3]); txid = f[4]; rid = int(f[5]); rule_phase = int(f[6]); msg = f[7]; data = f[8]; count = int(f[9]); tags = f[10:]
                if n not in stages or txid != transactions[n] or phase not in {"HEADERS", "LOGGING"} or pos < 0 or rid < 0 or rule_phase < 0 or count != len(tags): raise ValueError()
                for value in [txid, msg, data, *tags]:
                    if len(value) % 2 or any(c not in "0123456789abcdef" for c in value): raise ValueError()
                stages[n]["messages"].append({"position":pos,"rule_id":rid,"phase":rule_phase,"message_hex":msg,"data_hex":data,"tags_hex":tags,"transaction_id_hex":txid,"message_phase":phase})
            elif f[0] in {"ENGINE_STATE", "RETURN"}:
                continue
            else: raise ValueError()
        except (ValueError, IndexError) as exc:
            raise ValueError("malformed native retained fixture record") from exc
    if (not stages or set(stages) != set(range(len(stages))) or
            any(not stage["logging"] or stage.get("engine_state") not in {0, 1, 2} or
                set(stage["snapshots"]) != {"HEADERS", "LOGGING"} or
                set(returns[n]) != {"URI", "HEADERS", "LOGGING"} or
                any(stage["snapshots"][phase] != sum(m["message_phase"] == phase for m in stage["messages"])
                    for phase in ("HEADERS", "LOGGING"))
                for n, stage in stages.items())):
        raise ValueError("native retained fixture lacks logging snapshots")
    output=[]
    for n, stage in stages.items():
        messages=[m for m in stage["messages"] if m["message_phase"] == "LOGGING"]
        if [m["position"] for m in messages] != list(range(len(messages))): raise ValueError("native retained message positions are incomplete")
        stored_messages = [{"rule_id": m["rule_id"], "transaction_id": transactions[n],
                            "phase": m["phase"], "message_hex": m["message_hex"],
                            "data_hex": m["data_hex"], "tags_hex": m["tags_hex"]}
                           for m in messages]
        association = {"load_instance": transaction_load_instances[n],
                       "profile_identity": {"kind": "inline_rules", "input_hex": input_fields[2]},
                       "startup_observations": [["ENGINE_STATE", str(stage["engine_state"])]]}
        output.append({**_identity(source,n,"native"),"logging_completed":True,"native_stage_boundary":True,"stored_channel_observed":True,"actual_ordered_ids":[m["rule_id"] for m in messages],"stored_messages":stored_messages,"status":"complete",
                       "observed_return_codes": returns[n], "engine_state": stages[n]["engine_state"],
                       "producer_transaction_id": transactions[n],
                       "producer_load_instance": transaction_load_instances[n],
                       # Preserve the exact bytes consumed by this producer's
                       # load; this is evidence, not an inventory identity.
                       "producer_load_input_hex": input_fields[2],
                       "producer_load_return": load[1], "transaction_association": association})
    return output


def _convert_native_current(lines: list[str], source: dict[str, Any]) -> list[dict[str, Any]]:
    phases = ("CONNECTION", "URI", "REQUEST_HEADERS", "REQUEST_BODY",
              "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING")
    calls: dict[int, list[tuple[str, str, str]]] = {}
    txids: dict[int, str] = {}
    ids: dict[int, list[int]] = {}
    boundaries: dict[int, tuple[str, int]] = {}
    request_results: dict[int, int] = {}
    engine_states: dict[int, tuple[str, str]] = {}
    bound_states: dict[int, tuple[str, int, str]] = {}
    phase_results: dict[int, dict[str, int | None]] = {}
    callback_logs: list[dict[str, Any]] = []
    retained: dict[int, list[dict[str, Any]]] = {}
    seen_logging: set[int] = set()
    logging_results: dict[int,int] = {}
    stage_ends: list[tuple[int, int]] = []
    for line in lines[2:]:
        f = line.split("\t")
        try:
            if f[0] == "TX" and len(f) == 5:
                n = int(f[1]); ident = f[3]
                if n != len(stage_ends) + 1 or n in txids or n in calls or f[2] != "native.m_id" or not ident or not f[4] or len(f[4]) % 2 or any(c not in "0123456789abcdef" for c in f[4]): raise ValueError()
                txids[n] = ident
            elif f[0] == "ENGINE_STATE" and len(f) == 6:
                n=int(f[1]); state=int(f[4]); names={0:"Disabled",1:"Enabled",2:"DetectionOnly"}
                if n != len(stage_ends) + 1 or n not in txids or n in engine_states or n in calls or f[2:4] != ["initial", "native.getRuleEngineState"] or state not in names or f[5] != names[state]: raise ValueError()
                engine_states[n]=(f[2], f[5])
            elif f[0] == "BIND" and len(f) == 7:
                n=int(f[1]); state=int(f[5])
                if (n != len(stage_ends) + 1 or n not in engine_states or n in bound_states or n in calls or f[2:4] != ["initial", "native.getRuleEngineState"] or
                        not f[4] or state not in (0,1,2) or f[6] != {0:"Disabled",1:"Enabled",2:"DetectionOnly"}[state]): raise ValueError()
                bound_states[n]=(f[4],state,f[6])
            elif f[0] == "PHASE" and len(f) == 6:
                n=int(f[1]); phase=f[4]; value=f[5]
                if f[2] != "native.m_id" or phase not in phases or not value: raise ValueError()
                seq=calls.setdefault(n, [])
                # Preserve the producer's actual phase chronology at parse time;
                # validating a sorted projection later would accept time-shifted
                # observations and records emitted after a stage had ended.
                phase_order = {name: i for i, name in enumerate(phases)}
                if n != len(stage_ends) + 1 or (seq and phase_order[phase] <= phase_order[seq[-1][0]]):
                    raise ValueError()
                if any(item[0] == phase for item in seq): raise ValueError()
                seq.append((phase, f[3], value))
                phase_results.setdefault(n,{})[phase]=None if value == "unavailable" else int(value)
            elif f[0] == "BOUND" and len(f) in (6,8):
                n=int(f[1]); phase=f[2]
                if phase not in {"HEADERS", "LOGGING"} or f[3] != "native.m_id" or not f[4]: raise ValueError()
                result=int(f[5]); extras=f[6:]
                if phase == "HEADERS":
                    if n != len(stage_ends) + 1 or "LOGGING" not in phase_results.get(n, {}): raise ValueError()
                    if len(extras)!=2 or not extras[0].startswith("intervention=") or not extras[1].startswith("status="): raise ValueError()
                    disrupted=int(extras[0][13:]); status=int(extras[1][7:])
                    if disrupted not in (0,1) or status < 0 or (not disrupted and status): raise ValueError()
                    if n in boundaries: raise ValueError()
                    boundaries[n]=(f[4],result)
                else:
                    if extras: raise ValueError()
                    if n in seen_logging: raise ValueError()
                    if n not in phase_results or phase_results[n].get("LOGGING") is None: raise ValueError()
                    if n in seen_logging: raise ValueError()
                    seen_logging.add(n); logging_results[n]=result
            elif f[0] == "RETAIN" and len(f)==8:
                n=int(f[1]); rid=int(f[5]); phase=int(f[6])
                if n != len(stage_ends) + 1 or n not in seen_logging:
                    raise ValueError()
                if f[2:5] != ["LOGGING", "native.RuleMessage.m_transaction.m_id", f[4]] or rid < 0 or phase < 0: raise ValueError()
                if len(f[7])%2 or any(c not in "0123456789abcdef" for c in f[7]): raise ValueError()
                retained.setdefault(n, []).append({"rule_id": rid, "transaction_id": f[4],
                    "phase": phase, "message_hex": f[7]})
            elif f[0] == "logging" and len(f)==4:
                n=int(f[1]); result=int(f[2])
                if n != len(stage_ends) + 1 or n in ids or n not in seen_logging or f[3] != "stored_channel=observed" or result < 0: raise ValueError()
                ids[n]=[]
            elif f[0] == "rule" and len(f)==3 and f[2].startswith("phase="):
                rid=int(f[1]); phase=int(f[2][6:]);
                if rid<0 or phase<0: raise ValueError()
                active = len(stage_ends) + 1
                ids.setdefault(active, []).append(rid)
            elif f[0] in {"request", "response"} and len(f)==4:
                n=len(stage_ends)+1
                result=int(f[1]); disrupted=int(f[2][13:]); status=int(f[3][7:])
                if disrupted not in (0,1) or status<0 or (not disrupted and status): raise ValueError()
                if result < 0: raise ValueError()
                if f[0]=="request":
                    if n in request_results: raise ValueError()
                    request_results[n]=result
            elif f[0] == "stage" and len(f)==3 and f[2].startswith("result="):
                n=int(f[1]); result=int(f[2][7:])
                if (n != len(stage_ends)+1 or result < 0 or n not in ids or
                        n not in boundaries or n not in seen_logging): raise ValueError()
                stage_ends.append((n,result))
            elif f[0] == "log" and len(f)>=2:
                # Callback messages are a distinct, semantically preserved channel;
                # they are validated, never mistaken for retained messages.
                if f[1] != "null":
                    if len(f)!=5 or not f[2].startswith("phase=") or not f[3].startswith("tx=") or not f[4].startswith("bytes="): raise ValueError()
                    rid=int(f[1]); phase=int(f[2][6:]); txid=f[3][3:]; raw=f[4][6:]
                    if rid < 0 or phase < 0 or not txid or len(raw)%2 or any(c not in "0123456789abcdef" for c in raw): raise ValueError()
                    callback_logs.append({"rule_id":rid,"phase":phase,"transaction_id":txid,"message_hex":raw})
            else: raise ValueError()
        except (ValueError, IndexError) as exc:
            raise ValueError("malformed native current transcript record") from exc
    count=len(stage_ends)
    if count==0 or set(txids)!=set(range(1,count+1)) or set(engine_states)!=set(txids) or set(bound_states)!=set(txids) or set(boundaries)!=set(txids) or set(request_results)!=set(txids) or set(ids)!=set(txids) or set(calls)!=set(txids) or set(seen_logging)!=set(txids):
        raise ValueError("native current transcript has incomplete stage receipts")
    output=[]
    for n in range(1,count+1):
        ident=txids[n]; sequence=calls[n]
        if (any(x[1]!=ident for x in sequence) or boundaries[n][0]!=ident or
                bound_states[n][0]!=ident or engine_states[n][1] != bound_states[n][2]): raise ValueError("native stage receipts have mixed transaction IDs")
        if any(v is None for p,v in phase_results.get(n,{}).items() if p in {"CONNECTION","URI","REQUEST_HEADERS","LOGGING"}): raise ValueError("mandatory native phase was not called")
        if phase_results[n].get("LOGGING") is None or logging_results.get(n) != phase_results[n]["LOGGING"]: raise ValueError("native logging receipts disagree")
        if request_results.get(n) != boundaries[n][1]: raise ValueError("native request and bound results disagree")
        callbacks = [x for x in callback_logs if x["transaction_id"] == ident]
        if any(x["transaction_id"] not in txids.values() for x in callback_logs): raise ValueError("native callback has unknown transaction ID")
        actual=[]
        for phase, _id, value in sequence:
            if value != "unavailable":
                result=int(value)
                if result<0: raise ValueError("negative native phase result")
                actual.append(phase)
        expected=("CONNECTION","URI","REQUEST_HEADERS","REQUEST_BODY","RESPONSE_HEADERS","RESPONSE_BODY","LOGGING")
        if (not all(p in actual for p in ("CONNECTION","URI","REQUEST_HEADERS","LOGGING")) or
                any(expected.index(a) >= expected.index(b) for a,b in zip(actual,actual[1:]))):
            raise ValueError("native lifecycle phase receipts incomplete or out of order")
        if stage_ends[n-1][1] != 0 or boundaries[n][1] < 0: raise ValueError("invalid native stage outcome")
        # Current format uses RETAIN as the authoritative per-transaction channel;
        # legacy rule rows are only accepted by the legacy parser above.
        if [x["rule_id"] for x in retained.get(n, [])] != ids[n]: raise ValueError("native retained and stored channels disagree")
        if any(x["transaction_id"] != ident for x in retained.get(n, [])): raise ValueError("native retained message has a mixed transaction ID")
        output.append({**_identity(source,n-1,"native"), "logging_completed": True,
                       "native_stage_boundary": True,"stored_channel_observed":True,
                       "actual_ordered_ids":ids[n],"phase_results":phase_results[n],
                       # Retain observed startup facts as their own channel; a
                       # later supplied load receipt must agree with these.
                       "startup_observations": [["ENGINE_STATE", engine_states[n][1]],
                                                ["BOUND_ENGINE_STATE", bound_states[n][2]]],
                       "callback_logs":callbacks,"stored_messages":retained.get(n, []),"status":"complete"})
    return output


def convert_rust(raw: str, source: dict[str, Any],
                 retained_messages: list[dict[str, Any]] | None = None) -> list[dict[str, Any]]:
    """Convert engine-stage's measured STAGE LOGGING field after full transcript validation."""
    lines = _framed(raw)
    load_count = 0
    calls: dict[int, list[str]] = {}
    ids: dict[int, list[int]] = {}
    audits: dict[int, str | None] = {}
    retained_v1: dict[int, list[dict[str, Any]]] = {}
    observed_txids: dict[int, str] = {}
    retained_mode = False
    last_stage = -1
    for row_number, line in enumerate(lines):
        f = line.split("\t")
        if f[0] == "LOAD":
            load_count += 1
            if row_number != (1 if retained_mode else 0) or load_count != 1 or f != ["LOAD", "ok", "1"]:
                raise ValueError("Rust ruleset load is malformed or misplaced")
        elif f[0] == "STAGE":
            if len(f) not in (5, 6):
                raise ValueError("Rust stage record has invalid field count")
            try:
                index = int(f[1])
            except ValueError as exc:
                raise ValueError("invalid Rust stage ordinal") from exc
            if (index < 0 or f[3] == "error" or not
                    (f[3] == "Continue" or f[3].startswith(("Deny {", "RequestBodyRejected {", "ResponseBodyRejected {")))):
                raise ValueError("invalid Rust stage completion record")
            # Rows are emitted synchronously by stage, not as a bag.  Reopening
            # an earlier transaction would sever receipts from their invocation.
            if index < last_stage or index > last_stage + 1:
                raise ValueError("Rust stage records are not chronological")
            if retained_mode and index not in observed_txids:
                raise ValueError("retained-v1 stage lacks prior transaction identity")
            last_stage = index
            calls.setdefault(index, []).append(f[2])
            if f[2] == "LOGGING":
                try:
                    if len(f) == 5:  # explicitly supported legacy transcript
                        audit, id_field = None, f[4]
                    else:
                        if not f[4].startswith("audit="):
                            raise ValueError("missing audit channel")
                        audit = f[4][6:]
                        if audit not in {"true", "false", "unavailable"}:
                            raise ValueError("invalid audit channel")
                        id_field = f[5]
                    parsed = [] if id_field == "" else [int(v) for v in id_field.split(",")]
                    if any(v < 0 for v in parsed):
                        raise ValueError("negative stored ID")
                    ids[index] = parsed
                    audits[index] = audit
                except ValueError as exc:
                    raise ValueError("malformed Rust stored rule ID channel") from exc
            elif len(f) != 5:
                raise ValueError("unexpected channel on non-logging Rust stage")
        elif f[0] == "FRAME" and len(f) > 1 and f[1] == "error":
            raise ValueError("Rust bridge framing error")
        elif f[0] == "RETAINV1":
            # Versioned actual-byte observations emitted by the opt-in Rust producer.
            if not retained_mode:
                raise ValueError("RETAINV1 record lacks opt-in mode marker")
            if len(f) != 9:
                raise ValueError("malformed RETAINV1 record")
            try:
                stage, position, transaction_id, rule_id, phase = int(f[1]), int(f[2]), f[3], int(f[4]), int(f[5])
                valid_hex = lambda value: len(value) % 2 == 0 and all(c in "0123456789abcdef" for c in value)
                optional = lambda value: None if value == "-" else bytes.fromhex(value)
                if (stage not in calls or stage != last_stage or position < 0 or not transaction_id or
                        observed_txids.get(stage, transaction_id) != transaction_id or
                        rule_id < 0 or phase < 0 or (f[6] != "-" and not valid_hex(f[6])) or
                        (f[7] != "-" and not valid_hex(f[7])) or (f[8] not in ("-", "~") and
                        any(not valid_hex(tag) for tag in f[8].split(",")))):
                    raise ValueError()
                tags = (None if f[8] == "-" else [] if f[8] == "~" else
                        [bytes.fromhex(tag).hex() for tag in f[8].split(",")])
                retained_v1.setdefault(stage, []).append({"position": position, "transaction_id": transaction_id,
                    "rule_id": rule_id, "phase": phase,
                    "message_hex": optional(f[6]).hex() if optional(f[6]) is not None else None,
                    "logdata_hex": optional(f[7]).hex() if optional(f[7]) is not None else None,
                    "tags_hex": tags})
            except (ValueError, IndexError) as exc:
                raise ValueError("malformed RETAINV1 observation") from exc
        elif f[0] == "TX" and len(f) == 5 and f[2] == "rust.observer_transaction_id":
            try:
                stage = int(f[1])
                if stage < 0 or not f[3] or stage in observed_txids:
                    raise ValueError()
                observed_txids[stage] = f[3]
            except ValueError as exc:
                raise ValueError("malformed Rust transaction identity") from exc
        elif f == ["MODE", "retained-v1"]:
            if retained_mode or row_number != 0:
                raise ValueError("duplicate or misplaced retained-v1 mode marker")
            retained_mode = True
        elif f[0] in {"BIND", "BOUND", "ENGINE_STATE", "RETAIN"}:
            # Additional measured channels are not the stage result channel.
            continue
        else:
            raise ValueError("unexpected Rust transcript record")
    if load_count != 1 or not calls:
        raise ValueError("missing load or stage records")
    if retained_mode and set(observed_txids) != set(calls):
        raise ValueError("retained-v1 transaction identities do not match stages")
    allowed_phases = {"HEADERS", "BODY", "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"}
    phase_order = {name: order for order, name in enumerate(
        ("HEADERS", "BODY", "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"))}
    output = []
    for index in range(max(calls) + 1):
        phases = calls.get(index, [])
        if (not phases or phases[0] != "HEADERS" or phases[-1] != "LOGGING" or
                len(phases) != len(set(phases)) or any(p not in allowed_phases for p in phases) or index not in ids):
            raise ValueError("Rust stage transcript incomplete or out of order")
        if any(phase_order[left] >= phase_order[right] for left, right in zip(phases, phases[1:])):
            raise ValueError("Rust stage phases are not in lifecycle order")
        row = {**_identity(source, index, "rust"), "logging_completed": True,
                       "native_stage_boundary": True, "stored_channel_observed": True,
                       "actual_ordered_ids": ids[index], "audit_decision": audits[index],
                       "status": "complete"}
        if retained_mode:
            row["producer_transaction_id"] = observed_txids[index]
            # The stage producer emits one successful LOAD receipt per process;
            # this is its local ordinal, not a cross-process identity.
            row["producer_load_instance"] = 0
            observations = sorted(retained_v1.get(index, []), key=lambda item: item["position"])
            if ([x["position"] for x in observations] != list(range(len(ids[index]))) or
                    [x["rule_id"] for x in observations] != ids[index]):
                raise ValueError("RETAINV1 observations conflict with stored IDs or positions")
            if any(x["transaction_id"] != observed_txids[index] for x in observations):
                raise ValueError("RETAINV1 transaction identity mismatch")
            row["retained_v1_observations"] = observations
            row["retained_v1_observations_available"] = True
        output.append(row)
    # Optional caller-supplied observation, kept distinct from the transcript's
    # ID-only stored channel. This is data, not producer attestation.
    if retained_messages is not None:
        if not isinstance(retained_messages, list):
            raise ValueError("retained message observations must be a list")
        by_stage: dict[int, list[dict[str, Any]]] = {i: [] for i in range(len(output))}
        positions: set[tuple[int, int]] = set()
        for item in retained_messages:
            if not isinstance(item, dict):
                raise ValueError("malformed retained message observation")
            stage, position, rule_id = item.get("stage_ordinal"), item.get("position"), item.get("rule_id")
            label = item.get("label")
            if (type(stage) is not int or stage not in by_stage or type(position) is not int or position < 0 or
                    type(rule_id) is not int or rule_id < 0 or position >= len(ids[stage]) or
                    ids[stage][position] != rule_id or (stage, position) in positions or
                    item.get("phase") != "LOGGING" or not isinstance(label, str) or not label):
                raise ValueError("invalid or mismatched retained message observation")
            positions.add((stage, position))
            by_stage[stage].append({"position": position, "rule_id": rule_id,
                                    "phase": "LOGGING", "label": label})
        for stage, messages in by_stage.items():
            messages.sort(key=lambda message: message["position"])
            if [m["position"] for m in messages] != list(range(len(ids[stage]))):
                raise ValueError("retained message observation count mismatch")
            output[stage]["retained_message_observations"] = messages
            output[stage]["retained_message_observations_available"] = True
    return output
