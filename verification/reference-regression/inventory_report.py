#!/usr/bin/env python3
"""Manifest-led report over existing regression batch outputs.

This bounded adapter reports source-identity coverage and delegates actual
paired stage comparisons to stage_projection; it never launches either engine.
"""
import argparse
import json
import hashlib
from dataclasses import asdict
from pathlib import Path

from stage_projection import (adapt_native_batch, adapt_rust_batch,
                              adapt_rust_batch_strict, project_pair)
from lifecycle_coverage import adapt_rust_batch_records, adapt_declaration_envelope
from receipt_admission import admit as admit_receipts


def assemble_summary(declaration_summary, paired_comparisons, native, rust,
                    native_orphans, rust_orphans, matches):
    """Purely summarize projected rows; counts measured fields, never admissions."""
    result = dict(declaration_summary)
    result.update({
        "receipt_admission_count": result.get("receipt_admission_count", 0),
        "receipt_admitted_count": result.get("receipt_admitted_count", 0),
        "actual_comparison_count": sum(
            any(field.get("disposition") in ("equal", "different")
                for field in row.get("actual_fields", []))
            for row in paired_comparisons),
        "measured_actual_field_count": sum(
            field.get("disposition") in ("equal", "different")
            for row in paired_comparisons for field in row.get("actual_fields", [])),
        "paired_declaration_count": len(paired_comparisons),
        "native_assertion_count": sum(bool(row.get("http_assertion"))
                                       for rows in native.values() for _, row in rows),
        "rust_assertion_count": sum(len(row.get("assertions", []))
                                     for rows in rust.values() for _, row in rows),
        "native_orphan_count": len(native_orphans),
        "rust_orphan_count": len(rust_orphans),
        "manifest_missing_or_duplicate_count": sum(m["disposition"] != "unique_pair"
                                                     for m in matches),
        "assertion_counts_are_not_comparison_counts": True,
    })
    return result


def report(inventory, native_rows, rust_rows, declarations, *, strict_rust_source_binding=False):
    """Join rows by full source identity; preserve missing, duplicate and orphan rows."""
    # Explicit separate closed consumer schema; never impersonate batch producers.
    if inventory.get("schema") == "ordinary-fixed-fruit/v1":
        from fixed_fruit_report import report_fixed
        return report_fixed(inventory, native_rows, rust_rows, declarations,
                            strict=strict_rust_source_binding)
    files = inventory.get("files", [])
    # Keep manifest rows (including repeated identities) rather than collapsing
    # them into a set: duplicate declarations are positional ambiguity.
    identities = []
    for file in files:
        if not isinstance(file, dict):
            continue
        for test in file.get("tests", []):
            identity = test.get("identity") if isinstance(test, dict) else None
            if isinstance(identity, dict):
                identities.append((identity.get("path"), identity.get("sha256"), identity.get("ordinal")))
    receipt_admissions = admit_receipts(inventory, native_rows, rust_rows, declarations)
    admitted_by_identity = {(a.receipt.identity.path, a.receipt.identity.digest,
                             a.receipt.identity.ordinal) for a in receipt_admissions if a.paired}
    result = {"mode": "reporting_only", "inventory_entries": files,
              "receipt_admissions": [asdict(a) for a in receipt_admissions],
              "native_orphans": [], "rust_orphans": [], "matches": [], "declarations": declarations,
              # Passive, per-producer lifecycle inventory. Keep this separate
              # from declaration matching and paired verdicts.
              "lifecycle_coverage": adapt_rust_batch_records(rust_rows)}
    result["declaration_lifecycle"] = adapt_declaration_envelope(inventory, native_rows, rust_rows)
    # Denominators come from the retained source declarations, never from rows
    # which happened to be emitted by either runner. Keep every position (even
    # repeated identities) so ambiguity cannot silently shrink the total.
    case_positions = []
    stage_positions = []
    expectation_positions = []
    for file_pos, file in enumerate(files):
        if not isinstance(file, dict):
            continue
        for case_pos, test in enumerate(file.get("tests", [])):
            if not isinstance(test, dict):
                continue
            identity = test.get("identity")
            case_positions.append({"file_position": file_pos, "case_position": case_pos,
                                   "identity": identity})
            # A declared expected-key object has one position per key, rather
            # than one per case. Missing schema is reported, not inferred.
            raw = test.get("raw_case")
            expected = raw.get("expected") if isinstance(raw, dict) else test.get("expected")
            if isinstance(expected, dict):
                for key in expected:
                    expectation_positions.append({"file_position": file_pos,
                        "case_position": case_pos, "key": key, "known": True})
            else:
                expectation_positions.append({"file_position": file_pos,
                    "case_position": case_pos, "known": False,
                    "status": "not_declared_or_unresolved"})
    pair_declarations = declarations.get("pairs", {}) if isinstance(declarations, dict) else {}
    if isinstance(pair_declarations, dict):
        for identity, binding in pair_declarations.items():
            if isinstance(binding, dict):
                for side in ("native_manifest", "rust_manifest"):
                    manifest = binding.get(side)
                    for pos, stage in enumerate(manifest.get("stage_bindings", []) if isinstance(manifest, dict) else []):
                        stage_positions.append({"identity": identity, "side": side,
                                                "position": pos, "declaration": stage})
    result["declaration_summary"] = {
        "case_positions": case_positions, "case_position_count": len(case_positions),
        "stage_positions": stage_positions, "stage_position_count": len(stage_positions),
        "expectation_positions": expectation_positions,
        "expectation_count": len(expectation_positions),
        "expectation_known_count": sum(p.get("known", False) for p in expectation_positions),
        "expectation_unresolved_count": sum(not p.get("known", False) for p in expectation_positions),
        "observations_are_not_declarations": True,
        "receipt_admission_count": len(receipt_admissions),
        "receipt_admitted_count": sum(a.paired for a in receipt_admissions),
    }
    def index(rows, side):
        found = {}
        for pos, row in enumerate(rows):
            if not isinstance(row, dict):
                result[side + "_orphans"].append({"index": pos, "raw": row, "reason": "malformed"})
                continue
            if side == "native":
                key = (row.get("relative_path"), row.get("source_sha256"), row.get("ordinal"))
            else:
                key = (row.get("path"), row.get("source_file_sha256"), row.get("ordinal"))
            found.setdefault(key, []).append((pos, row))
        return found
    native, rust = index(native_rows, "native"), index(rust_rows, "rust")
    identity_counts = {}
    for key in identities:
        identity_counts[key] = identity_counts.get(key, 0) + 1
    for key in identities:
        ns, rs = native.get(key, []), rust.get(key, [])
        unique = identity_counts[key] == 1 and len(ns) == len(rs) == 1
        result["matches"].append({"identity": key, "manifest_count": identity_counts[key],
                                  "native_count": len(ns), "rust_count": len(rs),
                                  "native": [row for _, row in ns], "rust": [row for _, row in rs],
                                  "disposition": "unique_pair" if unique else "missing_or_duplicate"})
    for side, mapping in (("native", native), ("rust", rust)):
        for key, rows in mapping.items():
            if key not in identities:
                result[side + "_orphans"].extend({"index": pos, "key": key, "raw": row} for pos, row in rows)
    # Pair only uniquely indexed rows with explicit per-source producer bindings.
    # The declaration binds config/state/order and translates each producer's
    # stage representation; assertions are retained but never used as actuals.
    by_identity = declarations.get("pairs", {}) if isinstance(declarations, dict) else {}
    result["paired_comparisons"] = []
    for match in result["matches"]:
        key = match["identity"]
        path, digest, ordinal = key
        if match["disposition"] != "unique_pair" or key not in admitted_by_identity:
            result["paired_comparisons"].append({"identity": key, "disposition": "positional_ambiguity_or_missing"})
            continue
        binding = by_identity.get("|".join((path, digest, str(ordinal)))) if isinstance(by_identity, dict) else None
        if not isinstance(binding, dict):
            result["paired_comparisons"].append({"identity": key, "disposition": "missing_binding"})
            continue
        try:
            # This reporting slice requires explicit scope attestations. They
            # are retained, not inferred from either producer's verdict.
            scope = ("producer_versions", "configuration", "initial_state",
                     "transaction_order", "phase_order")
            if any(binding.get(name) in (None, "", [], {}) for name in scope):
                raise ValueError("missing_explicit_scope_binding")
            native_manifest, rust_manifest = binding["native_manifest"], binding["rust_manifest"]
            # A declaration is evidence only when both producer envelopes and
            # the identity-bearing producer manifests attest the same scope.
            def attest(row, manifest, side):
                expected = {"relative_path": path, "source_sha256": digest,
                            "ordinal": ordinal, "root": manifest.get("root", manifest.get("source_root"))}
                actual = {"relative_path": row.get("relative_path") if side == "native" else row.get("path"),
                          "source_sha256": row.get("source_sha256") if side == "native" else row.get("source_file_sha256"),
                          "ordinal": row.get("ordinal"),
                          "root": row.get("source_root") if side == "native" else row.get("root")}
                for field, value in expected.items():
                    if value is None or actual[field] != value:
                        raise ValueError(f"{side}_producer_identity_mismatch:{field}")
                if manifest.get("producer_schema") != ("modsec-reference-run-batch/v1" if side == "native" else "modsec-rust-reference-run-batch/v1"):
                    raise ValueError(f"{side}_producer_schema_mismatch")
                context = row.get("producer_scope")
                expected_schemas = {"native-batch-scope-v2", "native-batch-scope-v3"} if side == "native" else {"rust-batch-scope-v2", "rust-batch-scope-v3"}
                if not isinstance(context, dict) or context.get("schema") not in expected_schemas:
                    raise ValueError(f"{side}_producer_scope_unavailable:producer_scope_missing")
                fact_identity = context.get("fixture_identity")
                expected_identity = ({"source_root": path and native_manifest.get("root", native_manifest.get("source_root")),
                                     "relative_path": path, "source_sha256": digest, "ordinal": ordinal}
                                    if side == "native" else
                                    {"root": rust_manifest.get("root", rust_manifest.get("source_root")),
                                     "path": path, "source_file_sha256": digest, "ordinal": ordinal})
                if fact_identity != expected_identity:
                    raise ValueError(f"{side}_producer_scope_unavailable:scope_identity_mismatch")
                # Version and execution envelope come from the output-producing
                # script itself, never from the user declaration. Preserve
                # unmeasured channels as unavailable rather than guessing.
                producer_digest = context.get("producer_sha256")
                if (not isinstance(producer_digest, str) or len(producer_digest) != 64
                        or any(ch not in "0123456789abcdef" for ch in producer_digest)):
                    raise ValueError(f"{side}_producer_scope_unavailable:producer_hash_unverified")
                producer_path = Path(__file__).with_name("run_batch.py" if side == "native" else "run_rust_batch.py")
                if producer_digest != hashlib.sha256(producer_path.read_bytes()).hexdigest():
                    raise ValueError(f"{side}_producer_scope_unavailable:producer_artifact_hash_mismatch")
                runner_digest = context.get("runner_sha256") if side == "native" else None
                if side == "native" and (not isinstance(runner_digest, str) or len(runner_digest) != 64
                        or any(ch not in "0123456789abcdef" for ch in runner_digest)):
                    raise ValueError("native_producer_scope_unavailable:runner_hash_unverified")
                if side == "native":
                    runner_path = Path(__file__).with_name("run_fixture.py")
                    if runner_digest != hashlib.sha256(runner_path.read_bytes()).hexdigest():
                        raise ValueError("native_producer_scope_unavailable:runner_artifact_hash_mismatch")
                if side == "rust":
                    # The batch producer records the exact replay crate manifest
                    # it built. Verify that artifact too: hashing only the Python
                    # producer does not bind the Rust runtime being reported.
                    crate_manifest = context.get("crate_manifest")
                    crate_digest = context.get("crate_manifest_sha256")
                    expected_manifest = Path(__file__).with_name("rust-replay") / "Cargo.toml"
                    if crate_manifest != str(expected_manifest):
                        raise ValueError("rust_producer_scope_unavailable:crate_manifest_unverified")
                    if (not isinstance(crate_digest, str) or len(crate_digest) != 64
                            or any(ch not in "0123456789abcdef" for ch in crate_digest)):
                        raise ValueError("rust_producer_scope_unavailable:crate_manifest_hash_unverified")
                    if crate_digest != hashlib.sha256(expected_manifest.read_bytes()).hexdigest():
                        raise ValueError("rust_producer_scope_unavailable:crate_manifest_hash_mismatch")
                if not context.get("initial_state") or not context.get("phase_order"):
                    raise ValueError(f"{side}_producer_scope_unavailable:incomplete_scope")
                if side == "native" and not context.get("runner_sha256"):
                    raise ValueError("native_producer_scope_unavailable:runner_unidentified")
                runtime = context.get("runtime_identity")
                if not isinstance(runtime, dict):
                    raise ValueError(f"{side}_producer_scope_unavailable:runtime_identity_unavailable")
                if side == "rust":
                    runtime_path, runtime_hash = runtime.get("binary_path"), runtime.get("binary_sha256")
                else:
                    runtime_path, runtime_hash = runtime.get("runner_path"), runtime.get("runner_sha256")
                if (not isinstance(runtime_path, str) or not Path(runtime_path).is_file()
                        or not isinstance(runtime_hash, str) or len(runtime_hash) != 64
                        or hashlib.sha256(Path(runtime_path).read_bytes()).hexdigest() != runtime_hash):
                    raise ValueError(f"{side}_producer_scope_unavailable:runtime_identity_unverified")
                if side == "native":
                    if Path(runtime_path).name == "run_fixture.py":
                        raise ValueError("native_producer_scope_unavailable:harness_not_runtime")
                    library, library_hash = runtime.get("modsecurity_library"), runtime.get("modsecurity_sha256")
                    if (not isinstance(library, str) or not Path(library).is_file()
                            or not isinstance(library_hash, str) or len(library_hash) != 64
                            or hashlib.sha256(Path(library).read_bytes()).hexdigest() != library_hash
                            or runtime.get("modsecurity_pkg_version") != "3.0.17"):
                        raise ValueError("native_producer_scope_unavailable:library_runtime_unverified")
                elif Path(runtime_path).name != "modsec-reference-regression-replay":
                    raise ValueError("rust_producer_scope_unavailable:runtime_binary_unverified")
                declared = {
                    "producer_versions": context.get("producer"),
                    "configuration": context.get("configuration"),
                    "initial_state": context.get("initial_state"),
                    "transaction_order": context.get("transaction_order"),
                    "phase_order": context.get("phase_order"),
                }
                for name, fact in declared.items():
                    supplied = binding.get(name)
                    supplied = supplied.get(side) if isinstance(supplied, dict) else supplied
                    if fact is None or supplied != fact:
                        raise ValueError(f"{side}_producer_scope_unavailable:binding_mismatch:{name}")
            attest(match["native"][0], native_manifest, "native")
            attest(match["rust"][0], rust_manifest, "rust")
            n = adapt_native_batch(match["native"][0], native_manifest)
            if strict_rust_source_binding:
                # Bind measured Rust evidence to the exact source occurrence
                # retained by inventory, never to a row-authored surrogate.
                source_case = None
                for source_file in files:
                    for source_test in source_file.get("tests", []) if isinstance(source_file, dict) else []:
                        source_identity = source_test.get("identity", {}) if isinstance(source_test, dict) else {}
                        if (source_identity.get("path"), source_identity.get("sha256"),
                                source_identity.get("ordinal")) == key:
                            source_case = source_test.get("raw_case")
                            break
                    if source_case is not None:
                        break
                if source_case is None:
                    raise ValueError("inventory_source_case_unavailable")
                r = adapt_rust_batch_strict(match["rust"][0], rust_manifest, source_case)
            else:
                r = adapt_rust_batch(match["rust"][0], rust_manifest)
            comparison = {"identity": key}
            comparison["binding"] = {"producer_versions": binding.get("producer_versions"),
                                     "configuration": binding.get("configuration"),
                                     "initial_state": binding.get("initial_state"),
                                     "transaction_order": binding.get("transaction_order"),
                                     "phase_order": binding.get("phase_order")}
            # Load outcomes are a separate channel from execution reliability
            # and fixture verdicts. Only explicit producer load records count;
            # equality of rejection never implies that execution occurred.
            def load_evidence(row):
                scope_record = row.get("producer_scope")
                if not isinstance(scope_record, dict) or not scope_record.get("load_evidence"):
                    return None
                if scope_record.get("schema") in ("native-batch-scope-v2", "native-batch-scope-v3"):
                    if scope_record.get("load_evidence") == "unavailable":
                        return None
                    if row.get("execution_disposition") == "load_rejected":
                        return "rejection"
                    if row.get("execution") == "child_result_valid" and isinstance(row.get("observation"), dict):
                        return "acceptance"
                if scope_record.get("schema") in ("rust-batch-scope-v2", "rust-batch-scope-v3"):
                    if scope_record.get("load_evidence") == "unavailable":
                        return None
                    actual = row.get("actual")
                    if isinstance(actual, dict) and actual.get("kind") == "load_rejection":
                        return "rejection"
                    if (row.get("disposition") == "all_phases_observed_incomplete" and
                            isinstance(actual, dict) and actual.get("kind") == "acceptance"):
                        return "acceptance"
                return None
            nl, rl = load_evidence(match["native"][0]), load_evidence(match["rust"][0])
            if nl is None or rl is None:
                comparison["load_acceptance"] = {"native": nl, "rust": rl,
                                                  "disposition": "unavailable_evidence"}
            else:
                comparison["load_acceptance"] = {
                    "native": nl, "rust": rl,
                    "disposition": "equal_rejection_not_execution" if nl == rl == "rejection"
                        else "equal_acceptance" if nl == rl == "acceptance" else "different"}
            if nl != "acceptance" or rl != "acceptance":
                # Do not call project_pair: raw producer observations may be
                # useful diagnostics, but a rejected/unknown load cannot be
                # evidence of transaction execution or equivalence.
                comparison["disposition"] = "load_only_no_execution_comparison"
                comparison["execution_disposition"] = "not_executed_or_unverified"
                comparison["raw_execution_evidence"] = {
                    "native": n.get("original"), "rust": r.get("original")}
                comparison["actual_fields"] = [
                    {"field": field, "native": None, "rust": None,
                     "disposition": "not_executed_or_unverified"}
                    for field in binding["fields"]]
            else:
                projected = project_pair(n, r, binding["correspondence"], binding["fields"])
                comparison.update(projected)
                comparison["disposition"] = "compared"
                comparison["execution_disposition"] = "compared"
            result["paired_comparisons"].append(comparison)
        except (KeyError, TypeError, ValueError) as error:
            reason = str(error)
            # Current v1 producers do not attest invocation scope. Keep that
            # distinct from malformed identity/binding: declarations cannot
            # make missing producer provenance trustworthy. Preserve raw rows
            # and assertion evidence, but make no load or execution claim.
            if "_producer_scope_unavailable:" in reason:
                result["paired_comparisons"].append({
                    "identity": key,
                    "disposition": "scope_unavailable",
                    "scope_evidence": {
                        "native": "unattested_by_producer",
                        "rust": "unattested_by_producer",
                        "required": ["producer_versions", "configuration", "initial_state",
                                     "transaction_order", "phase_order"],
                    },
                    "load_acceptance": {"native": None, "rust": None,
                                        "disposition": "unavailable_untrusted_provenance"},
                    "execution_disposition": "not_compared_scope_unavailable",
                    "raw_native": match["native"][0], "raw_rust": match["rust"][0],
                    "reason": reason,
                })
            else:
                result["paired_comparisons"].append({"identity": key, "disposition": "invalid_binding_or_evidence", "reason": reason})
    # Comparison totals mean a real projection was performed; assertions remain
    # separate producer-side evidence and do not promote missing observations.
    result["declaration_summary"] = assemble_summary(result["declaration_summary"], result["paired_comparisons"], native, rust,
        result["native_orphans"], result["rust_orphans"], result["matches"])
    return result
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("inventory", type=Path)
    parser.add_argument("native", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("declarations", type=Path, help="explicit producer/config/transaction bindings")
    parser.add_argument("--strict-rust-source-binding", action="store_true",
                        help="require producer original_record to equal inventory raw_case")
    args = parser.parse_args()
    # JSONL producer outputs retain every source record, including failures.
    load = lambda p: [json.loads(line) for line in p.read_text().splitlines() if line.strip()]
    output = report(json.loads(args.inventory.read_text()), load(args.native), load(args.rust),
                    json.loads(args.declarations.read_text()),
                    strict_rust_source_binding=args.strict_rust_source_binding)
    json.dump(output, __import__("sys").stdout, indent=2)
    print()


if __name__ == "__main__":
    main()
