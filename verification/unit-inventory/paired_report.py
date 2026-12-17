#!/usr/bin/env python3
"""Pair independently attested native and Rust unit outcome streams."""
import argparse
import copy
import json
from pathlib import Path

import project_outcomes


PRODUCERS = {"native": "modsecurity-unit-test-v1", "rust": "modsec-unit-replay-v1"}


def _by_identity(rows):
    result = {}
    for row in rows:
        ident = row.get("identity")
        if ident:
            key = (ident["category"], ident["path"], ident["ordinal"])
            result.setdefault(key, []).append(row)
    return result


def registration_membership(discovery, attestation):
    """Passively bind complete upstream registration receipts to declared positions.

    Receipt schema is deliberately explicit; incomplete or mismatched evidence is
    reported as unavailable and cannot classify a position as unregistered.
    """
    declared = project_outcomes.declaration_view(discovery)["rows"]
    positions = [row for row in declared if row.get("identity") is not None]
    # Duplicate declared identities are inherently ambiguous: never allow one
    # receipt entry to assign membership to multiple source positions.
    identity_rows = {}
    for row in positions:
        key = tuple(row["identity"][k] for k in ("category", "path", "ordinal"))
        identity_rows.setdefault(key, []).append(row)
    result = {key: "unknown" for key in identity_rows}
    reasons = []
    ambiguous = {key for key, rows in identity_rows.items() if len(rows) != 1}
    if ambiguous:
        reasons.append("duplicate_declared_identity")
    if not isinstance(attestation, dict):
        reasons.append("receipt_missing_or_not_object")
    else:
        revision = discovery.get("source_revision") if isinstance(discovery, dict) else None
        revision_digest = (revision.split(":", 1)[1] if isinstance(revision, str)
                           and revision.startswith("v3.0.17-archive-sha256:") else None)
        expected_archive = (discovery.get("archive_sha256") if isinstance(discovery, dict) else None) or revision_digest
        expected = {
            "schema_version": 1, "complete": True,
            "archive_sha256": expected_archive,
            "harness": "modsecurity-unit-test-v1", "binary": "modsecurity-unit-tests",
            "feature_flags": [], "invocation": ["unit-tests"],
            "discovery_status": "complete",
        }
        for key, value in expected.items():
            if value is None or attestation.get(key) != value:
                reasons.append(key + "_mismatch")
        memberships = attestation.get("memberships")
        if not isinstance(memberships, list):
            reasons.append("memberships_missing")
            memberships = []
        seen = set()
        for member in memberships:
            if not isinstance(member, dict):
                reasons.append("invalid_membership")
                continue
            key = (member.get("category"), member.get("path"), member.get("ordinal"))
            digest = member.get("source_sha256")
            candidates = identity_rows.get(key, [])
            match = candidates[0] if len(candidates) == 1 else None
            if key in seen:
                reasons.append("duplicate_membership")
            seen.add(key)
            source = (match or {}).get("source") or {}
            if match is None:
                reasons.append("orphan_membership")
            elif key in ambiguous:
                reasons.append("ambiguous_declared_identity")
            elif not isinstance(digest, str) or digest != source.get("sha256"):
                reasons.append("source_digest_mismatch")
            elif type(member.get("registered")) is not bool:
                reasons.append("registration_value_invalid")
            else:
                result[key] = "registered" if member["registered"] else "unregistered"
        expected_keys = {tuple(row["identity"][k] for k in ("category", "path", "ordinal")) for row in positions}
        if seen != expected_keys:
            reasons.append("membership_incomplete")
        if type(attestation.get("registered_count")) is not int or attestation["registered_count"] != sum(
                member.get("registered") is True for member in memberships if isinstance(member, dict)):
            reasons.append("aggregate_count_inconsistent")
    valid = not reasons
    return {"status": "available" if valid else "unavailable",
            "reasons": reasons,
            "positions": [{"identity": {"category": key[0], "path": key[1], "ordinal": key[2]},
                           "status": value if valid else "unknown"} for key, value in result.items()]}


def report(discovery, native, rust, *, registration=None):
    """Validate each producer stream separately, then compare like identities.

    Each stream is an object containing side, producer, source_sha256 and rows.
    The source digest attests to discovery's named source file, not the other
    stream. Original assertions are retained alongside the actual-value delta.
    """
    streams = {"native": native, "rust": rust}
    registration_view = registration_membership(discovery, registration)
    projected = {}
    attestations = {}
    for side, stream in streams.items():
        reasons = []
        if not isinstance(stream, dict):
            reasons.append("stream_not_object")
        else:
            if stream.get("side") != side: reasons.append("side_mismatch")
            if stream.get("producer") != PRODUCERS[side]: reasons.append("producer_mismatch")
            if not isinstance(stream.get("source_sha256"), str): reasons.append("source_sha256_missing_or_invalid")
            if not isinstance(stream.get("rows"), list): reasons.append("rows_not_list")
        attestations[side] = {"status": "available" if not reasons else "unavailable", "reasons": reasons}
        if reasons:
            # Project the independent discovery inventory even when the
            # producer supplied no usable stream: every declared case remains
            # in the denominator as a missing observation.
            projected[side] = project_outcomes.declaration_view(discovery)["rows"]
            continue
        rows = []
        malformed_rows = []
        for index, row in enumerate(stream["rows"]):
            if isinstance(row, dict):
                # Stream-level source attestation is independently copied onto
                # rows before strict existing validation.
                rows.append({**row, "source_sha256": row.get("source_sha256", stream["source_sha256"])})
            else:
                # Preserve malformed producer records instead of making them
                # indistinguishable from a missing sibling.
                malformed_rows.append({"row_index": index, "value": row, "status": "invalid_non_object_row"})
        projected[side] = project_outcomes.declaration_view(discovery, rows)["rows"]
        projected[side].extend({"identity": None, "source": None, "outcomes": [], **row} for row in malformed_rows)
        if malformed_rows:
            attestations[side]["malformed_rows"] = malformed_rows
    left, right = _by_identity(projected["native"]), _by_identity(projected["rust"])
    keys = sorted(set(left) | set(right))
    comparisons = []
    for key in keys:
        lrows, rrows = left.get(key, []), right.get(key, [])
        if attestations["native"]["status"] != "available" or attestations["rust"]["status"] != "available":
            comparisons.append({"identity": key, "status": "unavailable", "native": lrows, "rust": rrows,
                                "unavailable_sides": {side: attestations[side] for side in streams if attestations[side]["status"] != "available"}})
            continue
        duplicate = any(row.get("status") in ("duplicate", "duplicate_source") for row in lrows + rrows)
        if len(lrows) != 1 or len(rrows) != 1 or duplicate:
            comparisons.append({"identity": key, "status": "ambiguous" if duplicate or len(lrows) > 1 or len(rrows) > 1 else "missing_sibling", "native": lrows, "rust": rrows})
            continue
        l, r = lrows[0], rrows[0]
        valid = l.get("status") == "comparable" and r.get("status") == "comparable"
        # Comparison value is the operator observation or transformation bytes;
        # assertion verdicts are deliberately not substituted for actuals.
        def actual(row):
            if key[0] == "operators":
                return row.get("operator_comparison", {}).get("observation")
            outcomes = row.get("outcomes")
            return outcomes[0].get("actual_output_hex") if isinstance(outcomes, list) and outcomes and isinstance(outcomes[0], dict) else None
        lv, rv = actual(l), actual(r)
        comparisons.append({"identity": key, "status": "compared" if valid else "unavailable", "native": l, "rust": r,
                            "actuals_equal": lv == rv if valid else None,
                            "native_actual": lv if valid else None, "rust_actual": rv if valid else None})
    inventory = project_outcomes.declaration_view(discovery)["rows"]
    declared = [row for row in inventory if row.get("identity") is not None]
    def identity_key(identity):
        """Return identity values in schema order (dict iteration yields keys)."""
        return (identity["category"], identity["path"], identity["ordinal"])

    declared_keys = [identity_key(row["identity"]) for row in declared]
    unique_declared = set(declared_keys)
    # Keep a one-for-one declaration ledger, including repeated identities and
    # each declaration's own digest. Pair comparisons intentionally group by
    # identity; they are not a substitute for this case-level denominator.
    comparison_by_key = {tuple(item["identity"]): item for item in comparisons}
    declared_case_ledger = []
    for row in declared:
        key = identity_key(row["identity"])
        pair = comparison_by_key.get(key)
        source = row.get("source") if isinstance(row.get("source"), dict) else {}
        discovery_case = source.get("discovery_case") if isinstance(source.get("discovery_case"), dict) else {}
        discovered = discovery_case.get("status")
        case = source.get("case") if isinstance(source.get("case"), dict) else {}
        expectation = ("assertable" if type(case.get("ret")) is int and case.get("ret") in (0, 1)
                       else "invalid" if key[0] == "operators" else
                       "assertable" if "output" in case and isinstance(case.get("output"), str)
                       else "missing" if "output" not in case else "invalid")
        # The discovery ledger is the denominator. Attach the observations
        # that were (or were not) available for this exact declared identity;
        # never infer pairing success from a complete discovery inventory.
        declared_case_ledger.append({
            "identity": {**row["identity"], "sha256": row.get("source", {}).get("sha256")
                         if isinstance(row.get("source"), dict) else None},
            "discovery_disposition": discovered or row.get("status"),
            "registration_disposition": next((item["status"] for item in registration_view["positions"]
                                              if (item["identity"]["category"], item["identity"]["path"],
                                                  item["identity"]["ordinal"]) == key), "unknown"),
            "disposition": (row.get("status") if row.get("status") not in ("missing", "comparable") else
                            "compared" if (len(left.get(key, [])) == 1 and len(right.get(key, [])) == 1
                                           and left[key][0].get("outcomes") and right[key][0].get("outcomes")) else
                            "missing_sibling"),
            "pair_disposition": pair.get("status") if pair else "unavailable",
            "expectation_availability": expectation,
            "native_observations": left.get(key, []),
            "rust_observations": right.get(key, []),
            "actuals_equal": pair.get("actuals_equal") if pair else None,
        })
    result = {"accounting": {"declared_cases": len(declared),
            "unique_declared_identities": len(unique_declared),
            "duplicate_declared_case_rows": len(declared) - len(unique_declared),
            "discovered_case_dispositions": {
                status: sum(row.get("status") == status for row in declared)
                for status in sorted({row.get("status") for row in declared})},
            "declared_case_ledger": declared_case_ledger,
            "paired_cases": sum(item["status"] == "compared" for item in comparisons),
            "unavailable_cases": sum(item["status"] == "unavailable" for item in comparisons),
            "ambiguous_cases": sum(item["status"] == "ambiguous" for item in comparisons),
            "missing_sibling_cases": sum(item["status"] == "missing_sibling" for item in comparisons),
            # This counter describes producer rows only.  The projection also
            # carries unresolved discovery declarations (for example, an
            # empty source file); counting those as unmatched producer output
            # incorrectly reports records when both producers emitted none.
            "unmatched_records": sum(
                1 for side, stream in streams.items()
                if isinstance(stream, dict) and isinstance(stream.get("rows"), list)
                for row in stream["rows"]
                if not isinstance(row, dict) or project_outcomes.identity(row) is None
            )},
            "registration": registration_view,
            "streams": {side: {**attestations[side], "rows": projected[side]} for side in streams},
            "malformed_rows": {side: rows for side in streams if (rows := attestations[side].get("malformed_rows"))},
            "comparisons": comparisons}
    # Nested metadata is intentionally retained for auditability. Return an
    # owned snapshot rather than exposing aliases into discovery, receipt, or
    # producer records (including malformed inert rows).
    return copy.deepcopy(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("discovery", type=Path)
    parser.add_argument("native", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("--registration", type=Path,
                        help="Optional passive upstream registration receipt JSON")
    parser.add_argument("-o", "--output", type=Path)
    args = parser.parse_args()
    discovery, native, rust = (json.loads(p.read_text(encoding="utf-8"))
                               for p in (args.discovery, args.native, args.rust))
    receipt = json.loads(args.registration.read_text(encoding="utf-8")) if args.registration else None
    result = report(discovery, native, rust, registration=receipt)
    rendered = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")


if __name__ == "__main__":
    main()
