"""Typed, fail-closed admission of inventory positions to paired producer rows.

Receipts establish identity linkage only; they are not evidence that dispatch or
execution occurred. The report's existing producer-scope checks remain required.
"""
from dataclasses import dataclass
import re
from typing import Any


@dataclass(frozen=True)
class FrozenObject:
    """Immutable JSON object snapshot, distinct from an ordered JSON array."""
    items: tuple[tuple[str, Any], ...]


@dataclass(frozen=True)
class FrozenArray:
    """Immutable JSON array snapshot; element order and duplicates are retained."""
    items: tuple[Any, ...]


def _immutable(value: Any) -> Any:
    """Recursively snapshot JSON kinds without conflating containers or scalars."""
    if isinstance(value, dict):
        if any(type(key) is not str for key in value):
            raise TypeError("receipt metadata object keys must be strings")
        return FrozenObject(tuple((k, _immutable(v)) for k, v in value.items()))
    if isinstance(value, list):
        return FrozenArray(tuple(_immutable(v) for v in value))
    if value is None or type(value) in (str, bool, int, float):
        return value
    # Admission is for parsed JSON records; unsupported Python values must not
    # silently masquerade as inert JSON metadata.
    raise TypeError(f"unsupported receipt metadata value: {type(value).__name__}")


@dataclass(frozen=True)
class SourceIdentity:
    path: str | None
    digest: str | None
    ordinal: int | None


@dataclass(frozen=True)
class PositionReceipt:
    file_position: int
    case_position: int
    occurrence: int
    identity: SourceIdentity
    status: str
    fields: tuple[tuple[str, Any], ...]


@dataclass(frozen=True)
class Admission:
    receipt: PositionReceipt
    native_positions: tuple[int, ...]
    rust_positions: tuple[int, ...]
    paired: bool
    reason: str
    inventory_complete: bool


def _digest(value: Any) -> bool:
    return (isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value) is not None)


def _trusted_binding_shape(scope: Any, path: Any, digest: Any, ordinal: Any) -> bool:
    """Require the existing declaration API's complete, identity-bound shape.

    Shape validation is not attestation: inventory_report still validates each
    producer envelope and local provenance before comparing observations.
    """
    if not isinstance(scope, dict):
        return False
    required = ("producer_versions", "configuration", "initial_state",
                "transaction_order", "phase_order")
    if any(scope.get(name) in (None, "", [], {}) for name in required):
        return False
    manifests = (scope.get("native_manifest"), scope.get("rust_manifest"))
    if not all(isinstance(m, dict) for m in manifests):
        return False
    native, rust = manifests
    if (native.get("producer_schema") != "modsec-reference-run-batch/v1"
            or rust.get("producer_schema") != "modsec-rust-reference-run-batch/v1"):
        return False
    if (native.get("relative_path") != path or native.get("source_sha256") != digest
            or native.get("ordinal") != ordinal or rust.get("relative_path") != path
            or rust.get("source_sha256") != digest or rust.get("ordinal") != ordinal):
        return False
    return True


def admit(inventory: dict, native_rows: list, rust_rows: list,
          declarations: dict) -> tuple[Admission, ...]:
    """Return one retained receipt per declaration position; never infer omissions."""
    files = inventory.get("files") if isinstance(inventory, dict) else None
    if not isinstance(files, list):
        return ()
    positions = []
    inventory_complete = True
    per_source = {}
    for fi, file in enumerate(files):
        tests = file.get("tests") if isinstance(file, dict) else None
        if not isinstance(tests, list):
            # Preserve the absent/unknown position explicitly. The sentinel is
            # never paired, and its presence makes the whole inventory unusable.
            inventory_complete = False
            positions.append({"file_position": fi, "case_position": -1,
                "identity": (None, None, None), "valid": False, "occurrence": 0,
                "test": {}, "incomplete": True})
            continue
        for ci, test in enumerate(tests):
            ident = test.get("identity") if isinstance(test, dict) else None
            ident = ident if isinstance(ident, dict) else {}
            path, digest, ordinal = ident.get("path"), ident.get("sha256"), ident.get("ordinal")
            source = (path, digest)
            expected = per_source.get(source, 0)
            per_source[source] = expected + 1
            valid = (isinstance(path, str) and bool(path) and _digest(digest)
                     and type(ordinal) is int and ordinal == expected)
            # Occurrence disambiguates retained positions, never supplies identity.
            occurrence = sum(1 for p in positions if p["identity"] == (path, digest, ordinal))
            positions.append({"file_position": fi, "case_position": ci,
                "identity": (path, digest, ordinal), "valid": valid,
                "occurrence": occurrence, "test": test})
    key_counts = {}
    for p in positions:
        key_counts[p["identity"]] = key_counts.get(p["identity"], 0) + 1

    def row_map(rows, side):
        out = {}
        for i, row in enumerate(rows):
            if not isinstance(row, dict):
                continue
            path = row.get("relative_path") if side == "native" else row.get("path")
            digest = row.get("source_sha256") if side == "native" else row.get("source_file_sha256")
            ordinal = row.get("ordinal")
            if isinstance(path, str) and _digest(digest) and type(ordinal) is int:
                out.setdefault((path, digest, ordinal), []).append(i)
        return out

    native, rust = row_map(native_rows, "native"), row_map(rust_rows, "rust")
    pairs = declarations.get("pairs", {}) if isinstance(declarations, dict) else {}
    result = []
    for p in positions:
        path, digest, ordinal = p["identity"]
        key = (path, digest, ordinal)
        np, rp = tuple(native.get(key, ())), tuple(rust.get(key, ()))
        # Scope binding is looked up by the canonical declaration key, but this
        # receipt alone does not attest its truth or prove producer dispatch.
        binding_key = "|".join((path, digest, str(ordinal))) if isinstance(path, str) and isinstance(digest, str) and type(ordinal) is int else None
        scope = pairs.get(binding_key) if isinstance(pairs, dict) and binding_key else None
        reliable = (inventory_complete and not p.get("incomplete", False)
                    and p["valid"] and key_counts[key] == 1 and len(np) == len(rp) == 1
                    and _trusted_binding_shape(scope, path, digest, ordinal))
        reason = ("admitted_identity_only" if reliable else
                  "incomplete_inventory" if not inventory_complete else
                  "invalid_or_missing_identity" if not p["valid"] else
                  "duplicate_identity" if key_counts[key] != 1 else
                  "incomplete_or_duplicate_rows" if len(np) != 1 or len(rp) != 1 else
                  "missing_trusted_scope_binding")
        raw_test = p["test"] if isinstance(p["test"], dict) else {}
        declared_fields = {name: ("known", _immutable(value))
                           for name, value in raw_test.items()}
        raw_case = raw_test.get("raw_case")
        expected = raw_case.get("expected") if isinstance(raw_case, dict) else raw_test.get("expected")
        if isinstance(expected, dict):
            for name, value in expected.items():
                declared_fields["expected:" + str(name)] = ("known", _immutable(value))
        else:
            declared_fields["expected"] = ("unknown_or_unresolved", None)
        result.append(Admission(PositionReceipt(p["file_position"], p["case_position"],
            p["occurrence"], SourceIdentity(path if isinstance(path, str) else None,
                digest if isinstance(digest, str) else None,
                ordinal if type(ordinal) is int else None),
            "declared" if p["valid"] else "unknown_or_invalid",
            tuple(sorted(declared_fields.items()))),
            np, rp, reliable, reason, inventory_complete))
    return tuple(result)
