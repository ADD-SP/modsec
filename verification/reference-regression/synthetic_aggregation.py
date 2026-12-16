"""Data-only aggregation for explicitly supplied normalized synthetic positions.

This module never invokes a producer and deliberately marks its output synthetic.
"""
from dataclasses import dataclass

from stage_projection import project_pair
from inventory_report import assemble_summary


@dataclass(frozen=True)
class SyntheticPosition:
    path: str
    digest: str
    ordinal: int
    stage: str
    transaction: str
    source_index: int
    fields: tuple[tuple[str, object], ...]
    reliable: bool = True


def compare_position(admission, declaration, native, rust, fields):
    """Compare only a paired retained receipt and exactly bound supplied data."""
    if not admission.paired:
        raise ValueError("receipt_not_admitted")
    identity = admission.receipt.identity
    for item in (native, rust):
        if (item.path, item.digest, item.ordinal) != (identity.path, identity.digest, identity.ordinal):
            raise ValueError("synthetic_identity_mismatch")
        if item.source_index < 0:
            raise ValueError("invalid_source_index")
    if (native.stage != rust.stage or native.transaction != rust.transaction
            or native.source_index != rust.source_index):
        raise ValueError("synthetic_stage_binding_mismatch")
    common = {"suite": "synthetic-fruit", "revision": "hand-authored", "root": "synthetic",
              "relative_path": identity.path, "source_sha256": identity.digest,
              "ordinal": identity.ordinal, "base": "synthetic", "stage": native.stage,
              "transaction": native.transaction}
    def record(item, side):
        stage = {"stage": item.stage, "transaction": item.transaction,
                 **dict(item.fields)}
        section = "observation" if side == "native" else "actual"
        return {**common, "reliability": "reliable" if item.reliable else "unreliable",
                section: {"stages": [stage]}, "assertion": None, "assertions": []}
    declaration = {**common, "bindings": {
        "native": {"ordinal": identity.ordinal, "stage": native.stage,
                   "transaction": native.transaction, "source_index": 0},
        "rust": {"ordinal": identity.ordinal, "stage": rust.stage,
                 "transaction": rust.transaction, "source_index": 0}}}
    result = project_pair(record(native, "native"), record(rust, "rust"), declaration, fields)
    result.update({"mode": "synthetic_data_only", "official_compatibility_claim": False,
                   "receipt_is_execution_evidence": False})
    return result


def summarize(positions):
    """Use the real report summary assembler for synthetic projected rows."""
    return assemble_summary({}, positions, {}, {}, [], [], [])
