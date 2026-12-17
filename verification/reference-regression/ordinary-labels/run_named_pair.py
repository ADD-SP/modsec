#!/usr/bin/env python3
"""Run one explicitly named benign KAT through both ordinary-label clients."""
import hashlib
import pathlib
import subprocess
import sys
import re
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parent
# Independent constant: never derive the expected input from the mutable fixture.
EXPECTED = b"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6501,phase:1,pass,log,msg:'fruit method',logdata:'method-data',tag:'fruit:synthetic',tag:'fruit:ordered'\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6502,phase:1,deny,status:418,log,msg:'fruit intervention',tag:'fruit:synthetic'\"\n"
EXPECTED_SHA256 = hashlib.sha256(EXPECTED).hexdigest()

@dataclass(frozen=True)
class Binding:
    name: str
    byte_length: int
    sha256: str

@dataclass(frozen=True)
class KatObservation:
    method: str
    outcome: object
    expected_state_assertion: object
    messages: int
    rule_id: int
    message: str
    data: str
    tags: tuple
    phase_return: object
    rust_result: object
    host_effect: str
    status: object = None
    # Complete ordered records supplied by a measuring caller; the legacy
    # three-line protocol emits only one selected message, never this channel.
    retained_messages: object = None

@dataclass(frozen=True)
class NonmatchObservation:
    method: str
    outcome: object
    expected_state_assertion: object
    messages: int
    phase_return: object
    rust_result: object
    host_effect: str
    status: object = None
    # Complete ordered records supplied by a measuring caller; the legacy
    # three-line protocol emits only one selected message, never this channel.
    retained_messages: object = None

@dataclass(frozen=True)
class ClientObservation:
    client: str
    returncode: int
    stdout: bytes
    stderr: bytes
    binding: Binding
    kat: KatObservation
    nonmatch: NonmatchObservation
    calls: tuple = ()

    def stage_record(self, side, identity):
        """Map the two emitted transactions to explicit logical KAT stages.

        Stage labels describe protocol records, not an engine phase claim. The
        clients do not emit their internal phase number, so it remains absent.
        """
        stages = [
            {"stage": "named_post_kat", "transaction": "post", "message_count": self.kat.messages,
             "outcome": self.kat.outcome, "outcome_availability": "available" if self.kat.outcome is not None else "unavailable",
             "expected_state_assertion": self.kat.expected_state_assertion, "native_phase_return": self.kat.phase_return,
             "native_phase_return_availability": "available" if self.kat.phase_return is not None else "unavailable",
             "rust_result": self.kat.rust_result,
             "rust_result_availability": "available" if self.kat.rust_result is not None else "unavailable",
             "host_effect": self.kat.host_effect, "status": self.kat.status,
             "message": self.kat.message, "logdata": self.kat.data, "tags": list(self.kat.tags)},
            {"stage": "fresh_get_nonmatch", "transaction": "fresh_get",
             "message_count": self.nonmatch.messages, "outcome": self.nonmatch.outcome,
             "outcome_availability": "available" if self.nonmatch.outcome is not None else "unavailable",
             "expected_state_assertion": self.nonmatch.expected_state_assertion,
             "native_phase_return": self.nonmatch.phase_return,
             "native_phase_return_availability": "available" if self.nonmatch.phase_return is not None else "unavailable",
             "rust_result": self.nonmatch.rust_result,
             "rust_result_availability": "available" if self.nonmatch.rust_result is not None else "unavailable",
             "host_effect": self.nonmatch.host_effect, "status": self.nonmatch.status},
        ]
        for stage, observation in zip(stages, (self.kat, self.nonmatch)):
            stage["messages"] = observation.retained_messages
            stage["messages_availability"] = (
                "unavailable" if observation.retained_messages is None else "available")
        # id=0 is also the protocol's no-selected-message sentinel. A nonzero
        # observed ID plus a positive count binds the selected flat labels;
        # it does not attest the entire message list or infer expected identity.
        if self.kat.messages > 0 and self.kat.rule_id > 0:
            stages[0]["rule_id"] = self.kat.rule_id
        else:
            for field in ("message", "logdata", "tags"):
                stages[0].pop(field)
        return {**identity, "reliability": "reliable", "raw_reference": f"{side}:stdout",
                "original": {"stdout": self.stdout, "stderr": self.stderr,
                             "returncode": self.returncode, "binding": self.binding},
                "assertion": None,
                ("observation" if side == "native" else "actual"): {"stages": stages,
                    "api_calls": list(self.calls),
                    "api_calls_availability": "available" if self.calls else "unavailable"}}

def parse_client(name, stdout, stderr, returncode, digest, size, *, require_calls=False):
    # Keep exact streams at the boundary; decode only for validating the protocol.
    try:
        output = stdout.decode("utf-8")
    except UnicodeDecodeError as error:
        raise SystemExit(f"UNAVAILABLE {name} output is not UTF-8: {error}")
    lines = output.splitlines()
    calls = []
    for output_position, line in enumerate(lines):
        parsed_call = False
        match = re.fullmatch(r"CALL transaction=(post|fresh_get) stage=(connection|uri|header|request_headers) state=called return_code=(-?\d+)", line)
        if match:
            calls.append({"source_index": output_position, "transaction": match.group(1), "stage": match.group(2),
                          "state": "called", "result": {"type": "native_integer", "value": int(match.group(3))},
                          "result_availability": "available"})
            parsed_call = True
            continue
        match = re.fullmatch(r"CALL transaction=(post|fresh_get) stage=request_headers state=called result=(.+)", line)
        if match:
            calls.append({"source_index": output_position, "transaction": match.group(1), "stage": "request_headers",
                          "state": "called", "result": {"type": "rust_result_debug", "value": match.group(2)},
                          "result_availability": "available"})
            parsed_call = True
        if line.startswith("CALL ") and not parsed_call:
            raise SystemExit(f"UNAVAILABLE {name} malformed API call record: {line!r}")
    if require_calls and not calls:
        raise SystemExit(f"UNAVAILABLE {name} producer omitted actual API call records")
    lines = [line for line in lines if not line.startswith("CALL ")]
    if len(lines) != 3 or (calls and len(calls) != (7 if name == "native" else 2)):
        raise SystemExit(f"UNAVAILABLE {name} output line count: {output!r}")
    if calls and [(c["transaction"], c["stage"]) for c in calls] != ([
            ("post", "connection"), ("post", "uri"), ("post", "header"),
            ("post", "request_headers"), ("fresh_get", "connection"),
            ("fresh_get", "uri"), ("fresh_get", "request_headers")] if name == "native" else [
            ("post", "request_headers"), ("fresh_get", "request_headers")]):
        raise SystemExit(f"UNAVAILABLE {name} API call order is malformed")
    binding = f"READ binding=ordinary-labels/explicit-named-kat bytes={size} bytes_hex={EXPECTED.hex()}"
    if lines[0] != binding:
        raise SystemExit(f"UNAVAILABLE {name} read binding/identity mismatch: {lines[0]!r}")
    # Public Rust outcomes are structured Debug values (for example
    # `Deny { status: 418, rule_id: 6502 }`); capture through the next named
    # protocol field rather than treating whitespace as a field boundary.
    kat = re.fullmatch(r"KAT method=(\S+) (?:outcome|expected_outcome)=(.+?)(?= phase_return=| rust_result=| host_effect=)(?: phase_return=(-?\d+))?(?: rust_result=(.+?))? host_effect=(\S+)(?: status=(\d+))? messages=(\d+) id=(\d+) msg=(.*?) data=(.*?) tags=(\S+),(\S+)", lines[1])
    if not kat:
        raise SystemExit(f"UNAVAILABLE {name} typed KAT output mismatch: {lines[1]!r}")
    method, outcome, phase_return, rust_result, host_effect, status, count, rule_id, message, data, tag1, tag2 = kat.groups()
    if method != "POST" or (phase_return is None) == (rust_result is None):
        raise SystemExit(f"UNAVAILABLE {name} KAT identity/framing differs: {lines[1]!r}")
    nonmatch = re.fullmatch(r"NONMATCH method=(\S+) (?:outcome|expected_outcome)=(.+?)(?= phase_return=| rust_result=| host_effect=)(?: phase_return=(-?\d+))?(?: rust_result=(.+?))? host_effect=(\S+)(?: status=(\d+))? messages=(\d+)", lines[2])
    if not nonmatch or nonmatch.group(1) != "GET" or ((nonmatch.group(3) is None) == (nonmatch.group(4) is None)):
        raise SystemExit(f"UNAVAILABLE {name} typed nonmatch output mismatch: {lines[2]!r}")
    return ClientObservation(name, returncode, stdout, stderr,
                             Binding("ordinary-labels/explicit-named-kat", size, digest),
                             KatObservation(method, outcome if name == "rust" else None, outcome if name == "native" else None,
                                            int(count), int(rule_id), message, data, (tag1, tag2), phase_return, rust_result, host_effect, int(status) if status else None),
                             NonmatchObservation("GET", nonmatch.group(2) if name == "rust" else None,
                                                 nonmatch.group(2) if name == "native" else None, int(nonmatch.group(7)), nonmatch.group(3), nonmatch.group(4), nonmatch.group(5), int(nonmatch.group(6)) if nonmatch.group(6) else None), tuple(calls))

def project_pair(native, rust, fixture):
    """Use the existing report projector with per-client measured output."""
    sys.path.insert(0, str(ROOT.parent))
    from stage_projection import IDENTITY, project_pair as report_pair
    digest = hashlib.sha256(fixture).hexdigest()
    common = dict(zip(IDENTITY, ("ordinary-labels", "local-kat-v1", str(ROOT),
                  "fixtures.rules", digest, 0, "native-rust", "named_post_kat", "post")))
    base = {key: common[key] for key in IDENTITY if key not in ("stage", "transaction")}
    n = native.stage_record("native", base)
    r = rust.stage_record("rust", base)
    reports = []
    for stage, transaction in (("named_post_kat", "post"),
                               ("fresh_get_nonmatch", "fresh_get")):
        declaration = {**common, "stage": stage, "transaction": transaction,
                       "bindings": {
                           "native": {"ordinal": 0, "source_index": 0 if stage == "named_post_kat" else 1, "stage": stage, "transaction": transaction},
                           "rust": {"ordinal": 0, "source_index": 0 if stage == "named_post_kat" else 1, "stage": stage, "transaction": transaction}}}
        report = report_pair(n, r, declaration, ["message_count", "outcome", "host_effect", "status",
                             "native_phase_return", "rust_result", "rule_id", "message", "logdata", "tags", "messages"])
        reports.append({"stage": stage, "transaction": transaction, "report": report})
    return {"stages": reports,
            "limitations": ["engine phase identity is not emitted by either KAT client"]}

def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: run_named_pair.py NATIVE_BINARY RUST_BINARY")
    fixture = ROOT / "paired-intervention.rules"
    before = fixture.read_bytes()
    digest = hashlib.sha256(before).hexdigest()
    if before != EXPECTED or digest != EXPECTED_SHA256:
        raise SystemExit("UNAVAILABLE changed fixture bytes")
    identity = (len(EXPECTED), EXPECTED_SHA256)
    results = []
    for name, command in (("native", [sys.argv[1], "--named-pair-kat", str(fixture)]),
                          ("rust", [sys.argv[2], "--named-pair-kat", str(fixture)])):
        try:
            run = subprocess.run(command, check=False, capture_output=True)
        except OSError as error:
            raise SystemExit(f"UNAVAILABLE {name} client error: {error}")
        if run.returncode or not run.stdout.strip():
            raise SystemExit(f"UNAVAILABLE {name} client result={run.returncode} stderr={run.stderr!r}")
        parsed = parse_client(name, run.stdout, run.stderr, run.returncode, identity[1], identity[0], require_calls=True)
        results.append(parsed)
    after = fixture.read_bytes()
    if after != before or hashlib.sha256(after).hexdigest() != digest:
        raise SystemExit("UNAVAILABLE fixture changed during execution")
    for observation in results:
        print(f"{observation.client}_observation="
              f"returncode={observation.returncode} stdout={observation.stdout!r} "
              f"stderr={observation.stderr!r} binding={observation.binding!r} "
              f"kat={observation.kat!r} nonmatch={observation.nonmatch!r}")
    print(f"stage_projection={project_pair(results[0], results[1], before)!r}")
    print(f"binding=ordinary-labels/explicit-named-kat fixture={fixture.name} bytes={len(before)} sha256={digest}")

if __name__ == "__main__":
    main()
