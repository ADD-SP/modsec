#!/usr/bin/env python3
"""Compare paired phase-stop captures, retaining lifecycle and semantic observations."""
import copy
import json
import sys


def load(path):
    return [json.loads(line) for line in open(path, encoding="utf-8")]


def audit(tx):
    return json.loads(tx["audit_raw"])["transaction"]


def normalize(tx, reference):
    intervention = tx["intervention"]
    if intervention is None:
        normalized_intervention = None
    elif reference:
        # libmodsecurity reports redirects with a nonzero status too. The
        # URL field, rather than status, distinguishes redirect from deny.
        normalized_intervention = {"kind": "redirect" if intervention.get("url") else "deny",
                                   "status": intervention["status"], "disruptive": intervention["disruptive"]}
    else:
        normalized_intervention = {"kind": intervention["kind"],
                                   "status": intervention.get("status"), "disruptive": True}
    aud = audit(tx)
    return {"phase_ids": tx["phase_ids"], "returns": tx["returns"],
            "probe_phase_ids": tx["probe_phase_ids"], "probes": tx["probes"], "intervention": normalized_intervention,
            "audit_interrupted": aud["is_interrupted"],
            "audit_messages": aud["messages"], "logs": tx["logs"]}


def compare(ref, cand):
    # Raw callback vectors and probe observations stay visible; they are not collapsed
    # into expected-shape assertions or inferred phase events.
    raw = {"reference": {"phase_ids": ref["phase_ids"], "returns": ref["returns"], "probe_phase_ids": ref["probe_phase_ids"], "probes": ref["probes"]},
           "candidate": {"phase_ids": cand["phase_ids"], "returns": cand["returns"], "probe_phase_ids": cand["probe_phase_ids"], "probes": cand["probes"]}}
    left, right = normalize(ref, True), normalize(cand, False)
    differences = sorted(k for k in left if left[k] != right[k])
    return raw, left, right, differences


def main():
    refs, candidates = load(sys.argv[1]), load(sys.argv[2])
    assert len(refs) == len(candidates) == 4
    for index, (r, c) in enumerate(zip(refs, candidates)):
        rt, ct = r["transactions"][0], c["transactions"][0]
        raw, left, right, diffs = compare(rt, ct)
        # Each fixture is an independently compared reference/candidate pair;
        # assertions below are regressions over that result, not a self-check
        # of one script's output or a production-engine compatibility claim.
        assert not diffs, f"case {index} paired observation mismatch: {diffs}"
        if index == 2:
            # The checked-in reference observation has an empty URL (deny).
            # Give it the actual redirect shape from case 3, preserving its
            # status, and ensure normalization still distinguishes the kinds.
            denial = copy.deepcopy(rt)
            redirect = copy.deepcopy(rt)
            redirect["intervention"]["url"] = "/blocked"
            assert denial["intervention"]["status"] == redirect["intervention"]["status"]
            assert normalize(denial, True)["intervention"] != normalize(redirect, True)["intervention"]
        print(json.dumps({"case": index, "raw_lifecycle": raw,
                          "reference_normalized": left, "candidate_normalized": right,
                          "different_fields": diffs}, sort_keys=True))
        if index == 0:
            # Probe snapshots are sampled after only callbacks that execute. The
            # reference and candidate now agree on both snapshot count and phase IDs.
            assert "probes" not in diffs and "probe_phase_ids" not in diffs, diffs
            assert rt["probe_phase_ids"] == ct["probe_phase_ids"]
            assert len(rt["probes"]) == len(rt["probe_phase_ids"])
            # Regression: only flip the candidate's audit interruption bit. Its
            # other semantic and raw observations are unchanged, yet this is unequal.
            flipped = copy.deepcopy(ct)
            parsed = json.loads(flipped["audit_raw"])
            parsed["transaction"]["is_interrupted"] = not parsed["transaction"]["is_interrupted"]
            flipped["audit_raw"] = json.dumps(parsed, separators=(",", ":"))
            _, _, _, negative_diffs = compare(rt, flipped)
            assert "audit_interrupted" in negative_diffs, negative_diffs
            # Isolate the requested one-bit mutation with all other normalized
            # observations equal, to prove it alone prevents equivalence.
            baseline = normalize(rt, True)
            mutated = copy.deepcopy(baseline)
            mutated["audit_interrupted"] = not mutated["audit_interrupted"]
            assert sorted(k for k in baseline if baseline[k] != mutated[k]) == ["audit_interrupted"]
        else:
            # With fixture73 this disruptive case also agrees. The test corpus
            # records observations; it must not require a discrepancy to exist.
            assert not diffs, f"case {index} regression: {diffs}"
    print("paired raw/normalized phase-stop comparison and flipped-audit negative test passed")


if __name__ == "__main__":
    main()
